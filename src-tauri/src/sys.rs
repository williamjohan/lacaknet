//! Thin wrappers over Win32: elevation, opening URLs, DNS cache flush.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::null;

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_CANCELLED, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{
    IsUserAnAdmin, ShellExecuteExW, ShellExecuteW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};

/// `CREATE_NO_WINDOW`: keeps child console tools (netsh, warp-cli) from flashing a window.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[link(name = "dnsapi")]
extern "system" {
    fn DnsFlushResolverCache() -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn is_elevated() -> bool {
    unsafe { IsUserAnAdmin() != 0 }
}

pub fn flush_dns_cache() {
    unsafe {
        DnsFlushResolverCache();
    }
}

pub fn open_url(url: &str) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(crate::tr!("URL tidak diizinkan", "URL not allowed"));
    }
    let (verb, file) = (wide("open"), wide(url));
    let r = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), null(), null(), SW_SHOWNORMAL) };
    if r as isize > 32 { Ok(()) } else { Err(crate::tr!("Gagal membuka browser", "Could not open the browser")) }
}

/// Runs this executable elevated (UAC prompt) with `args`, waits, returns its exit code.
pub fn run_self_elevated(args: &str) -> Result<u32, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (verb, file, params) = (wide("runas"), wide(&exe.to_string_lossy()), wide(args));
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = params.as_ptr();
    info.nShow = SW_HIDE;

    unsafe {
        if ShellExecuteExW(&mut info) == 0 {
            return Err(if GetLastError() == ERROR_CANCELLED {
                crate::tr!("Izin administrator dibatalkan.", "Administrator permission was cancelled.")
            } else {
                crate::tr!("Gagal meminta izin administrator (kode {}).", "Could not request administrator permission (code {}).", GetLastError())
            });
        }
        if info.hProcess.is_null() {
            return Err(crate::tr!("Proses helper tidak berjalan.", "The helper process did not start."));
        }
        let waited = WaitForSingleObject(info.hProcess, 60_000);
        let mut code = 1u32;
        GetExitCodeProcess(info.hProcess, &mut code);
        CloseHandle(info.hProcess);
        if waited != WAIT_OBJECT_0 {
            return Err(crate::tr!("Helper administrator tidak merespons.", "The administrator helper did not respond."));
        }
        Ok(code)
    }
}
