//! Short traceroute over the Windows ICMP API: shows whether a connection dies on the
//! local network, inside the ISP, or near the server. No admin rights needed.

use std::net::Ipv4Addr;
use std::time::Duration;

use serde::Serialize;
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho, ICMP_ECHO_REPLY, IP_OPTION_INFORMATION, IP_SUCCESS,
    IP_TTL_EXPIRED_TRANSIT,
};

const MAX_HOPS: u8 = 24;
const HOP_TIMEOUT_MS: u32 = 1200;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Hop {
    pub ttl: u8,
    pub ip: Option<String>,
    pub ms: Option<u32>,
    /// local | carrier | public | target
    pub zone: String,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Trace {
    pub target: String,
    pub reached: bool,
    pub hops: Vec<Hop>,
    /// ok | warn | bad
    pub level: String,
    pub summary: String,
}

/// One ICMP echo with the given TTL. Returns the replying router (or the target) and the RTT.
fn echo(dest: Ipv4Addr, ttl: u8) -> Option<(Ipv4Addr, u32, bool)> {
    // SAFETY: plain Win32 calls; the reply buffer is sized for one reply plus payload and
    // the 8-byte ICMP error header, as IcmpSendEcho requires.
    unsafe {
        let h = IcmpCreateFile();
        if h == INVALID_HANDLE_VALUE {
            return None;
        }
        let payload = *b"LacakNet-trace!!";
        let opts = IP_OPTION_INFORMATION { Ttl: ttl, Tos: 0, Flags: 0, OptionsSize: 0, OptionsData: std::ptr::null_mut() };
        let mut buf = vec![0u8; std::mem::size_of::<ICMP_ECHO_REPLY>() + payload.len() + 8 + 64];
        IcmpSendEcho(
            h,
            u32::from_ne_bytes(dest.octets()),
            payload.as_ptr().cast(),
            payload.len() as u16,
            &opts,
            buf.as_mut_ptr().cast(),
            buf.len() as u32,
            HOP_TIMEOUT_MS,
        );
        IcmpCloseHandle(h);
        let reply = std::ptr::read_unaligned(buf.as_ptr().cast::<ICMP_ECHO_REPLY>());
        let from = Ipv4Addr::from(reply.Address.to_ne_bytes());
        if reply.Address == 0 || (reply.Status != IP_SUCCESS && reply.Status != IP_TTL_EXPIRED_TRANSIT) {
            return None;
        }
        Some((from, reply.RoundTripTime, reply.Status == IP_SUCCESS))
    }
}

fn zone(ip: Ipv4Addr) -> &'static str {
    let o = ip.octets();
    if ip.is_private() || ip.is_link_local() {
        "local"
    } else if o[0] == 100 && (64..128).contains(&o[1]) {
        "carrier" // CGNAT: inside the ISP
    } else {
        "public"
    }
}

pub fn run(ip: &str) -> Result<Trace, String> {
    let dest: Ipv4Addr = ip.parse().map_err(|_| crate::tr!("IP tidak valid: {ip}", "Invalid IP: {ip}"))?;

    // Every TTL in parallel: the whole trace takes about one timeout, not 24 of them.
    let handles: Vec<_> = (1..=MAX_HOPS)
        .map(|ttl| {
            std::thread::spawn(move || {
                echo(dest, ttl).or_else(|| {
                    std::thread::sleep(Duration::from_millis(50));
                    echo(dest, ttl) // one retry: routers rate-limit ICMP
                })
            })
        })
        .collect();
    let replies: Vec<_> = handles.into_iter().map(|h| h.join().ok().flatten()).collect();

    let mut hops = Vec::new();
    let mut reached = false;
    for (i, r) in replies.into_iter().enumerate() {
        let ttl = i as u8 + 1;
        match r {
            Some((from, ms, done)) => {
                let is_target = done || from == dest;
                hops.push(Hop {
                    ttl,
                    ip: Some(from.to_string()),
                    ms: Some(ms),
                    zone: if is_target { "target".into() } else { zone(from).into() },
                });
                if is_target {
                    reached = true;
                    break;
                }
            }
            None => hops.push(Hop { ttl, ip: None, ms: None, zone: "unknown".into() }),
        }
    }
    // Trailing silent hops add nothing: keep one so the cut-off point stays visible.
    if !reached {
        while hops.len() > 1 && hops[hops.len() - 1].ip.is_none() && hops[hops.len() - 2].ip.is_none() {
            hops.pop();
        }
    }

    let last = hops.iter().rev().find(|h| h.ip.is_some());
    let (level, summary) = if reached {
        let n = hops.len();
        ("ok", crate::tr!("Rute sampai ke server dalam {n} hop. Jalur jaringan tidak putus.", "The route reaches the server in {n} hops. The path is not broken."))
    } else {
        match last {
            None => ("bad", crate::tr!("Tidak ada router yang menjawab, bahkan router rumah/kantor. Cek kabel/Wi-Fi atau firewall PC.", "No router answered, not even your home/office router. Check the cable/Wi-Fi or the PC firewall.")),
            Some(h) if h.zone == "local" => (
                "bad",
                crate::tr!("Berhenti di jaringan lokal (hop {}, {}). Masalahnya di router/jaringan tempatmu, bukan di server.",
                    "Stops on the local network (hop {}, {}). The problem is your router/network, not the server.",
                    h.ttl, h.ip.as_deref().unwrap_or("")),
            ),
            Some(h) => (
                "warn",
                crate::tr!("Jejak terakhir di hop {} ({}), setelah itu tidak ada jawaban. Banyak server game memblokir ping, jadi ini belum tentu putus. Kalau tes port juga gagal, kemungkinan diblokir di jalur ISP: coba WARP.",
                    "Last trace at hop {} ({}), no answer after that. Many game servers block ping, so this is not necessarily a break. If the port test also fails, it is probably blocked along the ISP path: try WARP.",
                    h.ttl, h.ip.as_deref().unwrap_or("")),
            ),
        }
    };

    Ok(Trace { target: dest.to_string(), reached, hops, level: level.into(), summary })
}
