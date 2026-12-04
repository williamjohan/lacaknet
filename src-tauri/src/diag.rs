//! "Why can't I reach this site?" — compares the system resolver with a clean resolver
//! (DNS-over-HTTPS) and probes both answers with real TLS validation.

use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use serde::Serialize;

use crate::sys;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const IO_TIMEOUT: Duration = Duration::from_secs(8);

/// Block-page / sinkhole addresses: Fortinet, Internet Positif, Nawala, generic.
const KNOWN_BLOCK_IPS: &[&str] = &[
    "208.91.112.55", "36.86.63.185", "202.3.219.209", "180.131.144.144",
    "180.131.145.145", "103.10.66.66", "0.0.0.0", "127.0.0.1",
];

/// How a target is probed. `Tcp` is for game/login servers that don't speak HTTP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Http,
    Https,
    Tcp,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::Http => "http",
            Kind::Https => "https",
            Kind::Tcp => "tcp",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub kind: Kind,
}

impl Target {
    /// Short form for display/history: host, or host:port when the port isn't implied.
    pub fn label(&self) -> String {
        match (self.kind, self.port) {
            (Kind::Https, 443) | (Kind::Http, 80) => self.host.clone(),
            (Kind::Http, p) => format!("http://{}:{p}", self.host),
            (_, p) => format!("{}:{p}", self.host),
        }
    }
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    /// ok | tls | timeout | refused | reset | error | no-ip
    pub result: String,
    pub http: Option<u16>,
    pub ms: Option<u64>,
    pub detail: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Diagnosis {
    pub host: String,
    pub port: u16,
    pub label: String,
    /// http | https | tcp
    pub kind: String,
    pub system_ip: Option<String>,
    pub clean_ip: Option<String>,
    pub system: Probe,
    pub clean: Probe,
    /// ok | warn | bad
    pub level: String,
    pub verdict: String,
    pub advice: String,
    /// dns | warp
    pub fix: Option<String>,
}

pub fn parse_target(input: &str) -> Result<Target, String> {
    let t = input.trim();
    if t.is_empty() {
        return Err(crate::tr!("Masukkan URL atau domain dulu.", "Enter a URL or domain first."));
    }
    let (scheme, rest) = match t.split_once("://") {
        Some((scheme, rest)) => match scheme.to_ascii_lowercase().as_str() {
            "http" => (Some(Kind::Http), rest),
            "https" => (Some(Kind::Https), rest),
            "tcp" => (Some(Kind::Tcp), rest),
            other => return Err(crate::tr!("Skema '{other}' tidak didukung, pakai http/https.", "Scheme '{other}' is not supported, use http/https.")),
        },
        None => (None, t),
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let authority = authority.rsplit('@').next().unwrap_or(authority); // drop user:pass@
    let explicit_port = match authority.rsplit_once(':') {
        Some((h, p)) if !h.contains(':') => {
            Some((h, p.parse::<u16>().ok().filter(|&p| p > 0).ok_or_else(|| crate::tr!("Port tidak valid: {p}", "Invalid port: {p}"))?))
        }
        _ => None,
    };
    // Without a scheme, a non-web port (e.g. a game login server on :6900) gets a raw TCP test.
    let (host, port, kind) = match (explicit_port, scheme) {
        (Some((h, p)), Some(k)) => (h, p, k),
        (Some((h, 80)), None) => (h, 80, Kind::Http),
        (Some((h, 443)), None) => (h, 443, Kind::Https),
        (Some((h, p)), None) => (h, p, Kind::Tcp),
        (None, Some(Kind::Http)) => (authority, 80, Kind::Http),
        (None, Some(Kind::Tcp)) => return Err(crate::tr!("Untuk tes port, tulis host:port (mis. server.com:6900).", "For a port test, write host:port (e.g. server.com:6900).")),
        (None, _) => (authority, 443, Kind::Https),
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let valid = !host.is_empty()
        && host.len() <= 253
        && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
    if !valid {
        return Err(crate::tr!("Alamat tidak valid: {input}", "Invalid address: {input}"));
    }
    Ok(Target { host, port, kind })
}

// ---------- resolvers ----------

fn resolve_system(host: &str) -> Vec<Ipv4Addr> {
    sys::flush_dns_cache();
    (host, 0)
        .to_socket_addrs()
        .map(|it| {
            it.filter_map(|a| match a.ip() {
                IpAddr::V4(v4) => Some(v4),
                _ => None,
            })
            .collect()
        })
        .unwrap_or_default()
}

fn resolve_clean(host: &str) -> Vec<Ipv4Addr> {
    let doh = [
        ("1.1.1.1", "cloudflare-dns.com", format!("/dns-query?name={host}&type=A")),
        ("8.8.8.8", "dns.google", format!("/resolve?name={host}&type=A")),
    ];
    for (ip, sni, path) in doh {
        let ip: IpAddr = ip.parse().unwrap();
        if let Ok((200, body, _)) = https_fetch(ip, sni, 443, &path, &["accept: application/dns-json"]) {
            if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&body) {
                let ips: Vec<Ipv4Addr> = json["Answer"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|a| a["type"] == 1)
                    .filter_map(|a| a["data"].as_str()?.parse().ok())
                    .collect();
                if !ips.is_empty() {
                    return ips;
                }
            }
        }
    }
    // DoH unreachable: fall back to plain UDP DNS against public resolvers.
    for server in ["1.1.1.1", "8.8.8.8"] {
        if let Some(ips) = udp_query_a(server, host) {
            if !ips.is_empty() {
                return ips;
            }
        }
    }
    Vec::new()
}

pub(crate) fn udp_query_a(server: &str, host: &str) -> Option<Vec<Ipv4Addr>> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let id: u16 = (nanos as u16) ^ (std::process::id() as u16);
    let mut q = Vec::with_capacity(64);
    q.extend_from_slice(&id.to_be_bytes());
    q.extend_from_slice(&[0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0]); // RD, 1 question
    for label in host.split('.') {
        q.push(label.len() as u8);
        q.extend_from_slice(label.as_bytes());
    }
    q.extend_from_slice(&[0, 0, 1, 0, 1]); // root, type A, class IN

    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    sock.send_to(&q, (server, 53)).ok()?;
    let mut buf = [0u8; 1500];
    let n = sock.recv(&mut buf).ok()?;
    let r = &buf[..n];
    if n < 12 || r[0..2] != id.to_be_bytes() {
        return None;
    }
    let answers = u16::from_be_bytes([r[6], r[7]]);
    let mut i = q.len(); // response echoes the question section
    let mut ips = Vec::new();
    for _ in 0..answers {
        // name: either a compression pointer or a label sequence
        while i < n {
            if r[i] & 0xC0 == 0xC0 { i += 2; break; }
            if r[i] == 0 { i += 1; break; }
            i += r[i] as usize + 1;
        }
        if i + 10 > n { break; }
        let typ = u16::from_be_bytes([r[i], r[i + 1]]);
        let len = u16::from_be_bytes([r[i + 8], r[i + 9]]) as usize;
        i += 10;
        if typ == 1 && len == 4 && i + 4 <= n {
            ips.push(Ipv4Addr::new(r[i], r[i + 1], r[i + 2], r[i + 3]));
        }
        i += len;
    }
    Some(ips)
}

// ---------- probes ----------

enum Fail {
    Timeout,
    Refused,
    Reset,
    Tls(String),
    Other(String),
}

impl Fail {
    fn from_io(e: io::Error) -> Fail {
        if let Some(tls) = e.get_ref().and_then(|i| i.downcast_ref::<rustls::Error>()) {
            return Fail::Tls(tls.to_string());
        }
        match e.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Fail::Timeout,
            io::ErrorKind::ConnectionRefused => Fail::Refused,
            io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionAborted | io::ErrorKind::UnexpectedEof => Fail::Reset,
            _ => Fail::Other(e.to_string()),
        }
    }
}

/// Public web roots only (bundled), so a block page or an intercepting proxy shows up as a
/// TLS failure even when the network installed its own CA on this PC.
fn tls_config() -> Arc<ClientConfig> {
    static CFG: OnceLock<Arc<ClientConfig>> = OnceLock::new();
    CFG.get_or_init(|| {
        let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let cfg = ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .expect("tls versions")
            .with_root_certificates(roots)
            .with_no_client_auth();
        Arc::new(cfg)
    })
    .clone()
}

/// Whatever Windows trusts, including a CA that an office/campus network installed for
/// SSL inspection. Used only to tell "inspected but working" apart from "broken".
fn windows_tls_config() -> Option<Arc<ClientConfig>> {
    static CFG: OnceLock<Option<Arc<ClientConfig>>> = OnceLock::new();
    CFG.get_or_init(|| {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let verifier = rustls_platform_verifier::Verifier::new(provider.clone()).ok()?;
        let cfg = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .ok()?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(verifier))
            .with_no_client_auth();
        Some(Arc::new(cfg))
    })
    .clone()
}

/// TCP connect time to ip:port, for the ping monitor. `None` = timeout/refused.
pub fn tcp_ping(ip: &str, port: u16) -> Result<Option<u64>, String> {
    let ip: IpAddr = ip.parse().map_err(|_| crate::tr!("IP tidak valid: {ip}", "Invalid IP: {ip}"))?;
    let start = Instant::now();
    Ok(TcpStream::connect_timeout(&SocketAddr::new(ip, port), Duration::from_secs(2))
        .ok()
        .map(|_| start.elapsed().as_millis() as u64))
}

fn connect(ip: IpAddr, port: u16) -> Result<(TcpStream, u64), Fail> {
    let start = Instant::now();
    let s = TcpStream::connect_timeout(&SocketAddr::new(ip, port), CONNECT_TIMEOUT).map_err(Fail::from_io)?;
    let ms = start.elapsed().as_millis() as u64;
    s.set_read_timeout(Some(IO_TIMEOUT)).ok();
    s.set_write_timeout(Some(IO_TIMEOUT)).ok();
    Ok((s, ms))
}

/// HTTP/1.0 request over TLS to `ip`, presenting `sni`. Returns (status, body, connect ms).
fn https_fetch(ip: IpAddr, sni: &str, port: u16, path: &str, headers: &[&str]) -> Result<(u16, Vec<u8>, u64), Fail> {
    https_fetch_with(tls_config(), ip, sni, port, path, headers)
}

fn https_fetch_with(
    cfg: Arc<ClientConfig>,
    ip: IpAddr,
    sni: &str,
    port: u16,
    path: &str,
    headers: &[&str],
) -> Result<(u16, Vec<u8>, u64), Fail> {
    let (tcp, ms) = connect(ip, port)?;
    let name = ServerName::try_from(sni.to_string()).map_err(|e| Fail::Other(e.to_string()))?;
    let conn = ClientConnection::new(cfg, name).map_err(|e| Fail::Tls(e.to_string()))?;
    let mut tls = StreamOwned::new(conn, tcp);
    let mut req = format!("GET {path} HTTP/1.0\r\nHost: {sni}\r\nUser-Agent: LacakNet/1.0\r\n");
    for h in headers {
        req.push_str(h);
        req.push_str("\r\n");
    }
    req.push_str("\r\n");
    tls.write_all(req.as_bytes()).map_err(Fail::from_io)?;
    let mut raw = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match tls.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&chunk[..n]);
                if raw.len() > 256 * 1024 { break; }
            }
            Err(e) if !raw.is_empty() && e.kind() != io::ErrorKind::InvalidData => break, // peer closed without close_notify
            Err(e) => return Err(Fail::from_io(e)),
        }
    }
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n").map(|p| p + 4).unwrap_or(raw.len());
    let status = parse_status(&raw[..split]).ok_or_else(|| Fail::Other(crate::tr!("respons HTTP tidak valid", "invalid HTTP response")))?;
    Ok((status, raw[split..].to_vec(), ms))
}

fn parse_status(head: &[u8]) -> Option<u16> {
    let line = head.split(|&b| b == b'\n').next()?;
    let text = std::str::from_utf8(line).ok()?;
    let mut parts = text.split_whitespace();
    parts.next().filter(|v| v.starts_with("HTTP/"))?;
    parts.next()?.parse().ok()
}

/// Reaches `ip` as if it were `target.host` and reports what happened.
fn probe(target: &Target, ip: Option<Ipv4Addr>) -> Probe {
    let Some(ip) = ip else {
        return Probe { result: "no-ip".into(), http: None, ms: None, detail: None };
    };
    let res = match target.kind {
        Kind::Https => https_fetch(IpAddr::V4(ip), &target.host, target.port, "/", &[]).map(|(c, _, ms)| (Some(c), ms)),
        Kind::Http => http_status(ip, target).map(|(c, ms)| (Some(c), ms)),
        Kind::Tcp => connect(IpAddr::V4(ip), target.port).map(|(_, ms)| (None, ms)),
    };
    match res {
        Ok((code, ms)) => Probe { result: "ok".into(), http: code, ms: Some(ms), detail: None },
        Err(f) => {
            let (result, detail) = match f {
                Fail::Timeout => ("timeout", None),
                Fail::Refused => ("refused", None),
                Fail::Reset => ("reset", None),
                Fail::Tls(d) => ("tls", Some(d)),
                Fail::Other(d) => ("error", Some(d)),
            };
            Probe { result: result.into(), http: None, ms: None, detail }
        }
    }
}

fn http_status(ip: Ipv4Addr, target: &Target) -> Result<(u16, u64), Fail> {
    let (mut s, ms) = connect(IpAddr::V4(ip), target.port)?;
    let req = format!("GET / HTTP/1.0\r\nHost: {}\r\nUser-Agent: LacakNet/1.0\r\n\r\n", target.host);
    s.write_all(req.as_bytes()).map_err(Fail::from_io)?;
    let mut buf = [0u8; 512];
    let n = s.read(&mut buf).map_err(Fail::from_io)?;
    let code = parse_status(&buf[..n]).ok_or_else(|| Fail::Other(crate::tr!("respons HTTP tidak valid", "invalid HTTP response")))?;
    Ok((code, ms))
}

fn is_suspect(ip: &Ipv4Addr) -> bool {
    KNOWN_BLOCK_IPS.contains(&ip.to_string().as_str()) || ip.is_private() || ip.is_loopback() || ip.is_unspecified()
}

/// Where websites see this PC coming from right now (public IP + country), via Cloudflare's trace page.
/// Shows what a VPN or WARP actually changed. Uses 1.0.0.1 if 1.1.1.1 is unreachable.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Exit {
    pub ip: String,
    /// ISO 3166 country code, e.g. "SG".
    pub country: String,
    pub warp: bool,
}

pub fn exit_location() -> Result<Exit, String> {
    let fail = || crate::tr!("Lokasi koneksi tidak bisa dicek", "Couldn't check the connection's location");
    for ip in [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)] {
        let Ok((200, body, _)) = https_fetch(IpAddr::V4(ip), "one.one.one.one", 443, "/cdn-cgi/trace", &[]) else {
            continue;
        };
        return parse_trace(&String::from_utf8_lossy(&body)).ok_or_else(fail);
    }
    Err(fail())
}

fn parse_trace(text: &str) -> Option<Exit> {
    let field = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=')).map(str::trim);
    let country = field("loc")?;
    if country.len() != 2 || !country.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some(Exit {
        ip: field("ip")?.to_string(),
        country: country.to_ascii_uppercase(),
        warp: matches!(field("warp"), Some("on" | "plus")),
    })
}

pub fn diagnose(input: &str) -> Result<Diagnosis, String> {
    let t = parse_target(input)?;

    let (sys_ips, clean_ips) = match t.host.parse::<Ipv4Addr>() {
        Ok(ip) => (vec![ip], vec![ip]),
        Err(_) => {
            let host = t.host.clone();
            let clean = std::thread::spawn(move || resolve_clean(&host));
            let sys_ips = resolve_system(&t.host);
            (sys_ips, clean.join().unwrap_or_default())
        }
    };
    let sys_ip = sys_ips.first().copied();
    let clean_ip = clean_ips.first().copied();

    let mut system = probe(&t, sys_ip);
    // Same IP from both resolvers but the certificate fails against public roots: check whether
    // Windows trusts it. If so the network inspects HTTPS (office/campus proxy) and the site works.
    let mut inspected = false;
    if sys_ip.is_some() && sys_ip == clean_ip && system.result == "tls" && t.kind == Kind::Https {
        if let (Some(cfg), Some(ip)) = (windows_tls_config(), sys_ip) {
            if let Ok((code, _, ms)) = https_fetch_with(cfg, IpAddr::V4(ip), &t.host, t.port, "/", &[]) {
                inspected = true;
                system = Probe { result: "ok".into(), http: Some(code), ms: Some(ms), detail: Some(crate::tr!("SSL inspection: sertifikat dari jaringan, dipercaya Windows", "SSL inspection: certificate from the network, trusted by Windows")) };
            }
        }
    }
    let clean = if clean_ip == sys_ip { system.clone() } else { probe(&t, clean_ip) };

    let sys_ok = system.result == "ok" && !sys_ip.is_some_and(|ip| is_suspect(&ip));
    let clean_ok = clean.result == "ok";

    let (level, verdict, advice, fix) = if sys_ip.is_none() && clean_ip.is_none() {
        ("bad", crate::tr!("Domain tidak ditemukan", "Domain not found"),
         crate::tr!("Domain ini tidak punya alamat IP. Periksa ejaan alamatnya.", "This domain has no IP address. Check the spelling."), None)
    } else if sys_ok && t.kind == Kind::Tcp {
        let ms = system.ms.unwrap_or(0);
        let port = t.port;
        ("ok", crate::tr!("Port terbuka", "Port open"),
         crate::tr!("Port {port} menerima koneksi ({ms} ms). Server bisa dijangkau dari jaringan ini.", "Port {port} accepts connections ({ms} ms). The server is reachable from this network."), None)
    } else if sys_ok && inspected {
        ("ok", crate::tr!("Bisa diakses (HTTPS diperiksa)", "Reachable (HTTPS inspected)"),
         crate::tr!("Situs terbuka normal, tapi jaringan ini memeriksa HTTPS (SSL inspection, umum di kantor/kampus): sertifikatnya dari pengelola jaringan dan dipercaya Windows. Pengelola jaringan bisa melihat lalu lintas HTTPS-mu.",
             "The site opens normally, but this network inspects HTTPS (SSL inspection, common at offices/campuses): the certificate comes from the network admin and is trusted by Windows. The network admin can see your HTTPS traffic."),
         None)
    } else if sys_ok {
        let ms = system.ms.map(|m| format!(", {m} ms")).unwrap_or_default();
        let code = system.http.unwrap_or(0);
        ("ok", crate::tr!("Bisa diakses", "Reachable"),
         crate::tr!("Koneksi normal (HTTP {code}{ms}). Tidak perlu ganti DNS atau VPN.", "Connection is normal (HTTP {code}{ms}). No DNS change or VPN needed."), None)
    } else if sys_ip == clean_ip && t.kind == Kind::Tcp {
        // Same address either way: DNS is fine, the port itself is closed or filtered.
        let port = t.port;
        let how = if system.result == "refused" { crate::tr!("menolak koneksi", "refuses connections") } else { crate::tr!("tidak merespons", "does not respond") };
        ("bad", crate::tr!("Port tidak terjangkau", "Port unreachable"),
         crate::tr!("DNS-nya benar, tapi port {port} {how}. Servernya mungkin sedang mati, port-nya salah, atau diblokir di jaringan ini (coba WARP).",
             "DNS is fine, but port {port} {how}. The server may be down, the port may be wrong, or it is blocked on this network (try WARP)."),
         Some("warp"))
    } else if sys_ip == clean_ip && system.result == "tls" {
        // Same address from both resolvers, so this is not DNS blocking: the certificate itself
        // is bad, or the network intercepts HTTPS (SSL inspection).
        ("warn", crate::tr!("Sertifikat HTTPS bermasalah", "HTTPS certificate problem"),
         crate::tr!("Server bisa dijangkau, tapi sertifikat HTTPS-nya tidak valid (kedaluwarsa/salah nama), atau jaringan ini memeriksa HTTPS. Bukan masalah DNS; WARP bisa membantu jika penyebabnya jaringan.",
             "The server is reachable, but its HTTPS certificate is invalid (expired or wrong name), or this network intercepts HTTPS. Not a DNS problem; WARP can help if the network is the cause."),
         Some("warp"))
    } else if clean_ok {
        ("warn", crate::tr!("Diblokir lewat DNS", "Blocked via DNS"),
         crate::tr!("DNS jaringan memberi alamat palsu atau halaman blokir. Ganti ke Secure DNS untuk membukanya.",
             "The network's DNS returns a fake address or a block page. Switch to Secure DNS to open it."),
         Some("dns"))
    } else {
        let why = clean.result.clone();
        ("bad", crate::tr!("Server tidak terjangkau", "Server unreachable"),
         crate::tr!("Alamat aslinya juga gagal ({why}). Kemungkinan diblokir di tingkat IP, atau servernya sedang mati. Coba WARP.",
             "The real address also fails ({why}). Probably blocked at the IP level or the server is down. Try WARP."),
         Some("warp"))
    };

    Ok(Diagnosis {
        label: t.label(),
        kind: t.kind.as_str().into(),
        host: t.host,
        port: t.port,
        system_ip: sys_ip.map(|i| i.to_string()),
        clean_ip: clean_ip.map(|i| i.to_string()),
        system,
        clean,
        level: level.into(),
        verdict,
        advice,
        fix: fix.map(String::from),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn trace_page_is_parsed() {
        let e = super::parse_trace("fl=1\nip=203.0.113.5\nloc=sg\nwarp=off\n").unwrap();
        assert_eq!((e.ip.as_str(), e.country.as_str(), e.warp), ("203.0.113.5", "SG", false));
        assert!(super::parse_trace("ip=1.2.3.4\nloc=XX1\n").is_none());
        assert!(super::parse_trace("ip=1.2.3.4\n").is_none());
    }

    use super::*;

    #[test]
    fn parses_targets() {
        let t = parse_target("https://ro3.playrotaku.com/patch?x=1").unwrap();
        assert_eq!((t.host.as_str(), t.port, t.kind), ("ro3.playrotaku.com", 443, Kind::Https));
        assert_eq!(t.label(), "ro3.playrotaku.com");
        let t = parse_target("http://Example.com:8080").unwrap();
        assert_eq!((t.host.as_str(), t.port, t.kind), ("example.com", 8080, Kind::Http));
        assert_eq!(t.label(), "http://example.com:8080");
        let t = parse_target("  example.com.  ").unwrap();
        assert_eq!((t.host.as_str(), t.port, t.kind), ("example.com", 443, Kind::Https));
        let t = parse_target("ro3.playrotaku.com:6900").unwrap();
        assert_eq!((t.port, t.kind), (6900, Kind::Tcp));
        assert_eq!(t.label(), "ro3.playrotaku.com:6900");
        assert_eq!(parse_target("example.com:80").unwrap().kind, Kind::Http);
        assert!(parse_target("tcp://example.com").is_err());
        assert!(parse_target("example.com:0").is_err());
        assert!(parse_target("").is_err());
        assert!(parse_target("ftp://x.com").is_err());
        assert!(parse_target("bad host!").is_err());
    }

    /// Network test: a block page answering for the host must fail TLS validation.
    #[test]
    #[ignore]
    fn block_page_is_detected_as_tls_hijack() {
        let t = parse_target("ro3.playrotaku.com").unwrap();
        let p = probe(&t, Some("208.91.112.55".parse().unwrap()));
        assert_eq!(p.result, "tls", "{p:?}");
        let clean = resolve_clean("ro3.playrotaku.com");
        assert!(!clean.is_empty());
        assert!(udp_query_a("1.1.1.1", "ro3.playrotaku.com").is_some_and(|v| !v.is_empty()));
    }

    #[test]
    fn status_line() {
        assert_eq!(parse_status(b"HTTP/1.1 301 Moved\r\n"), Some(301));
        assert_eq!(parse_status(b"garbage"), None);
    }
}
