//! Detecting a VPN that another app (Proton VPN, NordVPN, WireGuard, an office VPN...) has connected.
//! LacakNet never controls these: it only reports them, so scan results can be read correctly.

use serde::Serialize;
use windows_sys::Win32::NetworkManagement::IpHelper::GetBestInterface;
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;

use crate::dns::{for_each_adapter, wide_ptr_to_string};

const IF_TYPE_ETHERNET: u32 = 6;
const IF_TYPE_PPP: u32 = 23; // Windows' built-in VPN client (IKEv2, SSTP, L2TP, PPTP)
const IF_TYPE_LOOPBACK: u32 = 24;
const IF_TYPE_WIFI: u32 = 71;

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Vpn {
    /// Vendor when recognized ("Proton VPN"), otherwise the adapter's own name.
    pub name: String,
    /// The adapter's name as Windows shows it (e.g. a WireGuard tunnel name like "proton-sg").
    pub adapter: String,
    /// True when internet traffic actually goes through it, not just a few company routes.
    pub full: bool,
}

/// Lower-case fragments of adapter descriptions/names, and the vendor to show for them.
/// Order matters: specific vendors before the generic drivers they ship with.
const VENDORS: &[(&str, &str)] = &[
    ("protonvpn", "Proton VPN"),
    ("proton", "Proton VPN"),
    ("nordlynx", "NordVPN"),
    ("nordvpn", "NordVPN"),
    ("mullvad", "Mullvad VPN"),
    ("surfshark", "Surfshark"),
    ("expressvpn", "ExpressVPN"),
    ("windscribe", "Windscribe"),
    ("private internet access", "Private Internet Access"),
    ("cyberghost", "CyberGhost"),
    ("hotspot shield", "Hotspot Shield"),
    ("hide.me", "hide.me"),
    ("forticlient", "FortiClient VPN"),
    ("fortinet", "FortiClient VPN"),
    ("anyconnect", "Cisco AnyConnect"),
    ("cisco", "Cisco VPN"),
    ("pangp", "GlobalProtect"),
    ("globalprotect", "GlobalProtect"),
    ("softether", "SoftEther VPN"),
    ("openvpn", "OpenVPN"),
    ("tap-windows", "OpenVPN"),
    ("wireguard", "WireGuard"),
    ("wintun", "VPN"),
];

/// Virtual adapters that are not VPNs (or are shown elsewhere, like WARP).
const IGNORE: &[&str] = &[
    "cloudflare", "warp", "hyper-v", "vethernet", "virtualbox", "vmware", "loopback", "bluetooth", "wsl",
    "npcap", "teredo", "isatap", "6to4", "zerotier", "tailscale", "hamachi",
];

fn vendor(text: &str) -> Option<&'static str> {
    VENDORS.iter().find(|(k, _)| text.contains(k)).map(|(_, v)| *v)
}

/// Interface index Windows would use to reach the public internet right now.
fn internet_interface() -> Option<u32> {
    let mut index = 0u32;
    // 8.8.8.8 in network byte order; any public address works, nothing is sent.
    let dest = u32::from_ne_bytes([8, 8, 8, 8]);
    // SAFETY: plain out-parameter call.
    (unsafe { GetBestInterface(dest, &mut index) } == 0).then_some(index)
}

/// The connected VPN, if any. Prefers one that carries internet traffic.
pub fn detect() -> Option<Vpn> {
    let route = internet_interface();
    let mut found: Vec<Vpn> = Vec::new();
    // SAFETY: the adapter's string pointers stay valid for the duration of the callback.
    for_each_adapter(|a| unsafe {
        if a.OperStatus != IfOperStatusUp || a.IfType == IF_TYPE_LOOPBACK {
            return;
        }
        let adapter = wide_ptr_to_string(a.FriendlyName);
        let text = format!("{} {}", wide_ptr_to_string(a.Description), adapter).to_lowercase();
        if IGNORE.iter().any(|k| text.contains(k)) {
            return;
        }
        let full = route == Some(a.Anonymous1.Anonymous.IfIndex);
        let physical = a.IfType == IF_TYPE_ETHERNET || a.IfType == IF_TYPE_WIFI;
        let name = match vendor(&text) {
            Some("VPN") => adapter.clone(), // generic driver: the tunnel's own name says more
            Some(v) => v.to_string(),
            None if a.IfType == IF_TYPE_PPP => "Windows VPN".to_string(),
            // An unknown virtual adapter only counts when the internet actually goes through it.
            None if full && !physical => adapter.clone(),
            None => return,
        };
        found.push(Vpn { name, adapter, full });
    });
    found.sort_by_key(|v| !v.full);
    found.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_prefers_specific_names_over_drivers() {
        assert_eq!(vendor("protonvpn tun wintun userspace tunnel"), Some("Proton VPN"));
        assert_eq!(vendor("nordlynx tunnel wireguard"), Some("NordVPN"));
        assert_eq!(vendor("wireguard tunnel my-home"), Some("WireGuard"));
        assert_eq!(vendor("tap-windows adapter v9"), Some("OpenVPN"));
        assert_eq!(vendor("intel(r) ethernet connection"), None);
    }

    #[test]
    fn warp_and_virtual_machines_are_ignored() {
        for d in ["cloudflare warp interface tunnel", "hyper-v virtual ethernet adapter", "vethernet (wsl)"] {
            assert!(IGNORE.iter().any(|k| d.contains(k)), "{d}");
        }
    }

    #[test]
    #[ignore = "reads this PC's adapters"]
    fn detect_runs() {
        println!("{:?}", detect());
    }
}
