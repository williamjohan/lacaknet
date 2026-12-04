//! Local crash and error log, so users can send something useful when LacakNet misbehaves.
//! Nothing leaves the PC on its own: the user copies the diagnostics and decides where to send them.
//!
//! Files live in %LOCALAPPDATA%\LacakNet\logs:
//!   lacaknet.log        recent errors (rotated to lacaknet.old.log at 256 KB)
//!   crash-<time>.txt     one file per crash, renamed to crash-<time>.seen.txt once shown

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG: u64 = 256 * 1024;
const KEEP_CRASHES: usize = 10;

pub fn dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("LacakNet").join("logs")
}

/// UTC "YYYY-MM-DD HH:MM:SS" without pulling in a date crate.
fn now() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (days, rem) = (secs / 86_400, secs % 86_400);
    // Civil-from-days (Howard Hinnant), valid for any date after 1970.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
}

pub fn windows_build() -> String {
    winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|k| k.get_value::<String, _>("CurrentBuildNumber"))
        .unwrap_or_else(|_| "?".into())
}

/// Appends one line to lacaknet.log. Never fails loudly: logging must not cause new errors.
pub fn error(source: &str, message: &str) {
    let dir = dir();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("lacaknet.log");
    if fs::metadata(&path).map(|m| m.len() > MAX_LOG).unwrap_or(false) {
        let _ = fs::rename(&path, dir.join("lacaknet.old.log"));
    }
    let line = message.replace(['\r', '\n'], " ");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{} [{source}] {line}", now());
    }
}

/// Writes a crash file for every panic (then lets the default hook run as before).
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "panic".into());
        let thread = std::thread::current().name().unwrap_or("?").to_string();
        let report = format!(
            "LacakNet {} crash\nTime    : {} UTC\nWindows : build {}\nThread  : {thread}\nAt      : {location}\nMessage : {message}\n\n{}",
            env!("CARGO_PKG_VERSION"),
            now(),
            windows_build(),
            std::backtrace::Backtrace::force_capture()
        );
        let dir = dir();
        if fs::create_dir_all(&dir).is_ok() {
            let stamp = now().replace([' ', ':'], "-");
            let _ = fs::write(dir.join(format!("crash-{stamp}.txt")), &report);
            prune_crashes();
        }
        error("panic", &format!("{message} at {location}"));
        previous(info);
    }));
}

fn crash_files(seen: bool) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.starts_with("crash-") && name.ends_with(".txt") && (seen || !name.ends_with(".seen.txt"))
        })
        .collect();
    files.sort();
    files
}

fn prune_crashes() {
    let files = crash_files(true);
    for old in files.iter().take(files.len().saturating_sub(KEEP_CRASHES)) {
        let _ = fs::remove_file(old);
    }
}

/// The newest crash the user hasn't been told about yet (marks all of them as seen).
pub fn take_new_crash() -> Option<String> {
    let files = crash_files(false);
    let newest = files.last().and_then(|p| fs::read_to_string(p).ok());
    for p in files {
        let seen = p.with_extension("seen.txt");
        let _ = fs::rename(&p, seen);
    }
    newest
}

/// Text the user can paste into a bug report: version, Windows build, last crash, recent errors.
pub fn diagnostics() -> String {
    let mut out = format!("LacakNet {}\nWindows build {}\n", env!("CARGO_PKG_VERSION"), windows_build());
    if let Some(last) = crash_files(true).last().and_then(|p| fs::read_to_string(p).ok()) {
        // The header (version, time, location, message); the full backtrace stays in the file.
        let head: Vec<&str> = last.lines().take_while(|l| !l.trim().is_empty()).collect();
        out.push_str("\n--- last crash ---\n");
        out.push_str(&head.join("\n"));
        out.push('\n');
    }
    let log = fs::read_to_string(dir().join("lacaknet.log")).unwrap_or_default();
    let lines: Vec<&str> = log.lines().collect();
    out.push_str("\n--- recent errors ---\n");
    if lines.is_empty() {
        out.push_str("(none)\n");
    }
    for l in &lines[lines.len().saturating_sub(40)..] {
        out.push_str(l);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn timestamp_looks_like_a_date() {
        let t = super::now();
        assert_eq!(t.len(), 19, "{t}");
        assert!(t.starts_with("20"), "{t}");
        assert_eq!(&t[4..5], "-");
        assert_eq!(&t[13..14], ":");
    }
}
