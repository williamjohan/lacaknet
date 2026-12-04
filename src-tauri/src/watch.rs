//! "Kabari kalau online": re-checks watched servers in the background (also while the window
//! is hidden in the tray) and raises a Windows notification once one comes back.

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::diag;

const INTERVAL: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Watch {
    /// (target, display name)
    pub list: Mutex<Vec<(String, String)>>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OnlineEvent {
    pub target: String,
    pub name: String,
    pub diagnosis: diag::Diagnosis,
}

pub fn is_active(app: &AppHandle) -> bool {
    app.state::<Watch>().list.lock().map(|l| !l.is_empty()).unwrap_or(false)
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(INTERVAL);
        let list = app.state::<Watch>().list.lock().map(|l| l.clone()).unwrap_or_default();
        for (target, name) in list {
            let Ok(d) = diag::diagnose(&target) else { continue };
            if d.level != "ok" {
                continue;
            }
            if let Ok(mut l) = app.state::<Watch>().list.lock() {
                l.retain(|(t, _)| t != &target);
            }
            let _ = app
                .notification()
                .builder()
                .title(crate::tr!("{name} sudah online", "{name} is online"))
                .body(format!("{target} · {}", d.verdict))
                .show();
            let _ = app.emit("watch-online", OnlineEvent { target, name, diagnosis: d });
        }
    });
}
