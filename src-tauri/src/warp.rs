//! Cloudflare WARP control through its bundled `warp-cli`.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use serde::Serialize;

use crate::sys;

#[derive(Serialize)]
pub struct WarpState {
    pub installed: bool,
    pub connected: bool,
}

fn cli() -> PathBuf {
    let base = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
    PathBuf::from(base).join(r"Cloudflare\Cloudflare WARP\warp-cli.exe")
}

fn run(args: &[&str]) -> Result<String, String> {
    let out = Command::new(cli())
        .arg("--accept-tos")
        .args(args)
        .creation_flags(sys::CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("warp-cli: {e}"))?;
    Ok(format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn is_connected() -> bool {
    run(&["status"])
        .map(|o| {
            o.lines()
                .filter_map(|l| l.trim().strip_prefix("Status update:"))
                .any(|v| v.trim() == "Connected")
        })
        .unwrap_or(false)
}

pub fn state() -> WarpState {
    let installed = cli().exists();
    WarpState { installed, connected: installed && is_connected() }
}

fn wait_for(on: bool) -> bool {
    for _ in 0..20 {
        if is_connected() == on {
            return true;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    false
}

fn needs_registration(out: &str) -> bool {
    let o = out.to_lowercase();
    o.contains("registration") || o.contains("register")
}

pub fn set(on: bool) -> Result<(), String> {
    if !cli().exists() {
        return Err(crate::tr!("Cloudflare WARP belum terpasang.", "Cloudflare WARP is not installed."));
    }
    let mut out = run(&[if on { "connect" } else { "disconnect" }])?;
    if on && needs_registration(&out) {
        // First use: create the free WARP registration ourselves instead of sending the user
        // to the WARP app. Newer warp-cli uses `registration new`, older ones `register`.
        let reg = run(&["registration", "new"])?;
        if reg.to_lowercase().contains("unrecognized") || reg.to_lowercase().contains("error: unexpected") {
            run(&["register"])?;
        }
        out = run(&["connect"])?;
    }
    if wait_for(on) {
        return Ok(());
    }
    let hint = if needs_registration(&out) {
        crate::tr!(" Buka aplikasi WARP sekali untuk mendaftar.", " Open the WARP app once to register.")
    } else {
        String::new()
    };
    Err(if on {
        crate::tr!("WARP gagal tersambung.{hint}", "WARP didn't connect.{hint}")
    } else {
        crate::tr!("WARP gagal diputus.", "WARP didn't disconnect.")
    })
}
