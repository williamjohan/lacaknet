//! Reading and switching the DNS servers of the active network adapters.

use std::ffi::CStr;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::os::windows::process::CommandExt;
use std::process::Command;

use serde::Serialize;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetAdaptersAddresses, GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_MULTICAST,
    IP_ADAPTER_ADDRESSES_LH,
};
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR, SOCKADDR_IN, SOCKADDR_IN6};
use winreg::enums::HKEY_LOCAL_MACHINE;
use winreg::RegKey;

use crate::sys;

#[derive(Serialize, Clone, Copy)]
pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub v4: [&'static str; 2],
    pub v6: [&'static str; 2],
    /// DNS-over-HTTPS template Windows 11 uses to encrypt queries to these servers.
    #[serde(skip)]
    pub doh: &'static str,
}

pub const PROVIDERS: &[Provider] = &[
    Provider { id: "cloudflare", name: "Cloudflare", note: "Tercepat", v4: ["1.1.1.1", "1.0.0.1"], v6: ["2606:4700:4700::1111", "2606:4700:4700::1001"], doh: "https://cloudflare-dns.com/dns-query" },
    Provider { id: "google", name: "Google", note: "Stabil", v4: ["8.8.8.8", "8.8.4.4"], v6: ["2001:4860:4860::8888", "2001:4860:4860::8844"], doh: "https://dns.google/dns-query" },
    Provider { id: "quad9", name: "Quad9", note: "Blokir malware", v4: ["9.9.9.9", "149.112.112.112"], v6: ["2620:fe::fe", "2620:fe::9"], doh: "https://dns.quad9.net/dns-query" },
    Provider { id: "adguard", name: "AdGuard", note: "Blokir iklan", v4: ["94.140.14.14", "94.140.15.15"], v6: ["2a10:50c0::ad1:ff", "2a10:50c0::ad2:ff"], doh: "https://dns.adguard-dns.com/dns-query" },
];

/// Where the elevated helper records which provider it switched to encrypted DNS.
/// HKLM so the non-elevated app can read what the admin helper wrote.
const APP_KEY: &str = r"SOFTWARE\LacakNet";
const DOH_VALUE: &str = "DohProvider";

/// Windows 11 (build 22000+) can encrypt DNS itself; Windows 10 cannot.
pub fn supports_doh() -> bool {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|k| k.get_value::<String, _>("CurrentBuildNumber"))
        .ok()
        .and_then(|b| b.parse::<u32>().ok())
        .is_some_and(|b| b >= 22000)
}

fn doh_provider() -> Option<String> {
    RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(APP_KEY).and_then(|k| k.get_value::<String, _>(DOH_VALUE)).ok()
}

/// Lets Windows 11 upgrade queries to the provider's servers to DNS-over-HTTPS, so an ISP that
/// intercepts plain DNS (port 53) can no longer swap the answers. Falls back to plain DNS only if
/// DoH itself is unreachable, so the connection never breaks. Best effort: returns false on failure.
fn enable_doh(p: &Provider) -> bool {
    let s = |v: &str| v.to_string();
    let mut ok = true;
    for ip in p.v4.iter().chain(p.v6.iter()) {
        let args = |verb: &str| {
            vec![s("dns"), s(verb), s("encryption"), format!("server={ip}"), format!("dohtemplate={}", p.doh),
                s("autoupgrade=yes"), s("udpfallback=yes")]
        };
        // "set" updates Windows' built-in entry; "add" creates it (e.g. AdGuard isn't built in).
        if netsh(&args("set")).is_err() && netsh(&args("add")).is_err() {
            ok &= ip.contains(':'); // an IPv6 entry failing alone doesn't count against it
        }
    }
    ok
}

fn record_doh(provider: Option<&str>) {
    let Ok((key, _)) = RegKey::predef(HKEY_LOCAL_MACHINE).create_subkey(APP_KEY) else { return };
    let _ = match provider {
        Some(id) => key.set_value(DOH_VALUE, &id.to_string()),
        None => key.delete_value(DOH_VALUE),
    };
}

const IF_TYPE_ETHERNET: u32 = 6;
const IF_TYPE_WIFI: u32 = 71;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Adapter {
    pub name: String,
    pub wifi: bool,
    #[serde(skip)]
    pub index: u32,
    #[serde(skip)]
    pub ipv6_index: u32,
    pub dns: Vec<String>,
    pub is_static: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsState {
    /// "auto" (from the network/DHCP), a provider id, "custom", or "offline".
    pub mode: String,
    pub adapters: Vec<Adapter>,
    /// Active adapters still on the network's DNS while another one uses Secure DNS
    /// (e.g. Wi-Fi joined after the toggle). The UI offers to apply it to them too.
    pub pending: Vec<String>,
    /// Windows 11 is encrypting queries to the current provider (DNS-over-HTTPS).
    pub encrypted: bool,
    /// This Windows can encrypt DNS (Windows 11); shown so Windows 10 users know why it isn't.
    pub doh_capable: bool,
}

unsafe fn sockaddr_ip(sa: *const SOCKADDR) -> Option<IpAddr> {
    if sa.is_null() {
        return None;
    }
    match (*sa).sa_family {
        AF_INET => {
            let a = &*(sa as *const SOCKADDR_IN);
            Some(IpAddr::V4(Ipv4Addr::from(a.sin_addr.S_un.S_addr.to_ne_bytes())))
        }
        AF_INET6 => {
            let a = &*(sa as *const SOCKADDR_IN6);
            Some(IpAddr::V6(Ipv6Addr::from(a.sin6_addr.u.Byte)))
        }
        _ => None,
    }
}

pub(crate) unsafe fn wide_ptr_to_string(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut len = 0;
    while *p.add(len) != 0 {
        len += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
}

/// Calls `f` for every network adapter Windows knows (up or down, physical or virtual).
pub(crate) fn for_each_adapter(mut f: impl FnMut(&IP_ADAPTER_ADDRESSES_LH)) {
    let flags = GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST;
    let mut size: u32 = 16 * 1024;
    let mut buf: Vec<u64> = Vec::new();
    let mut ok = false;
    for _ in 0..4 {
        buf = vec![0u64; (size as usize).div_ceil(8)];
        let r = unsafe {
            GetAdaptersAddresses(AF_UNSPEC as u32, flags, std::ptr::null(), buf.as_mut_ptr().cast(), &mut size)
        };
        match r {
            0 => {
                ok = true;
                break;
            }
            111 => continue, // ERROR_BUFFER_OVERFLOW: size was updated
            _ => return,
        }
    }
    if !ok {
        return;
    }
    let mut p = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
    // SAFETY: GetAdaptersAddresses filled `buf` with a linked list that lives as long as `buf`.
    unsafe {
        while !p.is_null() {
            let a = &*p;
            p = a.Next;
            f(a);
        }
    }
}

/// Physical Ethernet/Wi-Fi adapters that are up and have a default gateway.
pub fn active_adapters() -> Vec<Adapter> {
    let mut out = Vec::new();
    // SAFETY: the adapter's pointers stay valid for the duration of the callback.
    for_each_adapter(|a| unsafe {
        {
            let wanted = a.OperStatus == IfOperStatusUp
                && (a.IfType == IF_TYPE_ETHERNET || a.IfType == IF_TYPE_WIFI)
                && !a.FirstGatewayAddress.is_null();
            if !wanted {
                return;
            }
            let mut dns = Vec::new();
            let mut d = a.FirstDnsServerAddress;
            while !d.is_null() {
                if let Some(ip) = sockaddr_ip((*d).Address.lpSockaddr) {
                    // fec0:0:0:ffff::/64 are Windows' placeholder IPv6 resolvers, not real config.
                    let placeholder = matches!(ip, IpAddr::V6(v6) if v6.segments()[0] == 0xfec0);
                    if !placeholder {
                        dns.push(ip.to_string());
                    }
                }
                d = (*d).Next;
            }
            let guid = CStr::from_ptr(a.AdapterName as *const _).to_string_lossy().into_owned();
            out.push(Adapter {
                name: wide_ptr_to_string(a.FriendlyName),
                wifi: a.IfType == IF_TYPE_WIFI,
                index: a.Anonymous1.Anonymous.IfIndex,
                ipv6_index: a.Ipv6IfIndex,
                is_static: has_static_dns(&guid),
                dns,
            });
        }
    });
    out
}

fn has_static_dns(guid: &str) -> bool {
    let path = format!(r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{guid}");
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(path)
        .and_then(|k| k.get_value::<String, _>("NameServer"))
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false)
}

pub fn state() -> DnsState {
    let adapters = active_adapters();
    let first_static = adapters.iter().find(|a| a.is_static);
    let mode = match (adapters.is_empty(), first_static) {
        (true, _) => "offline".to_string(),
        (false, None) => "auto".to_string(),
        (false, Some(a)) => {
            let primary = a.dns.iter().find(|s| !s.contains(':')).cloned().unwrap_or_default();
            PROVIDERS
                .iter()
                .find(|p| p.v4[0] == primary)
                .map(|p| p.id.to_string())
                .unwrap_or_else(|| "custom".to_string())
        }
    };
    let pending = if PROVIDERS.iter().any(|p| p.id == mode) {
        adapters.iter().filter(|a| !a.is_static).map(|a| a.name.clone()).collect()
    } else {
        Vec::new()
    };
    let doh_capable = supports_doh();
    let encrypted = doh_capable && doh_provider().is_some_and(|id| id == mode);
    DnsState { mode, adapters, pending, encrypted, doh_capable }
}

fn netsh(args: &[String]) -> Result<(), String> {
    let out = Command::new("netsh")
        .args(args)
        .creation_flags(sys::CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("netsh: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("netsh {}: {}", args.join(" "), String::from_utf8_lossy(&out.stdout).trim()))
    }
}

/// Applies a provider (or "auto" = back to the network's DNS). Needs administrator rights.
pub fn apply(mode: &str) -> Result<(), String> {
    let provider = PROVIDERS.iter().find(|p| p.id == mode);
    if provider.is_none() && mode != "auto" {
        return Err(crate::tr!("Provider DNS tidak dikenal: {mode}", "Unknown DNS provider: {mode}"));
    }
    let adapters = active_adapters();
    if adapters.is_empty() {
        return Err(crate::tr!("Tidak ada adapter jaringan yang aktif.", "No active network adapter."));
    }
    let s = |v: &str| v.to_string();
    // Turn on encryption first, so the very first query to the new servers already uses DoH.
    match provider {
        Some(p) if supports_doh() => record_doh(enable_doh(p).then_some(p.id)),
        _ => record_doh(None),
    }
    for a in &adapters {
        let families = [("ipv4", a.index), ("ipv6", a.ipv6_index)];
        for (fam, idx) in families {
            if idx == 0 {
                continue; // protocol disabled on this adapter
            }
            let name = format!("name={idx}");
            match provider {
                None => netsh(&[s("interface"), s(fam), s("set"), s("dnsservers"), name, s("source=dhcp")])?,
                Some(p) => {
                    let servers = if fam == "ipv4" { p.v4 } else { p.v6 };
                    netsh(&[s("interface"), s(fam), s("set"), s("dnsservers"), name.clone(), s("source=static"),
                        format!("address={}", servers[0]), s("register=primary"), s("validate=no")])?;
                    netsh(&[s("interface"), s(fam), s("add"), s("dnsservers"), name,
                        format!("address={}", servers[1]), s("index=2"), s("validate=no")])?;
                }
            }
        }
    }
    sys::flush_dns_cache();
    Ok(())
}

/// Called from the UI: applies directly when already elevated, else via a UAC-elevated helper.
pub fn set(mode: &str) -> Result<(), String> {
    if sys::is_elevated() {
        return apply(mode);
    }
    match sys::run_self_elevated(&format!("--apply-dns {mode}"))? {
        0 => Ok(()),
        code => Err(crate::tr!("Gagal mengubah DNS (kode {code}).", "Could not change DNS (code {code}).")),
    }
}
