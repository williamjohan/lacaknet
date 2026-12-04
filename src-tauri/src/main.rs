// Hide the console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bench;
mod diag;
mod dns;
mod i18n;
mod log;
mod sys;
mod trace;
mod vpn;
mod warp;
mod watch;

use std::sync::Mutex;

use serde::Serialize;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_updater::UpdaterExt;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NetState {
    dns: dns::DnsState,
    warp: warp::WarpState,
    /// A VPN connected by another app; LacakNet only reports it.
    vpn: Option<vpn::Vpn>,
    elevated: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    version: &'static str,
    author: &'static str,
    providers: &'static [dns::Provider],
}

fn net_state() -> NetState {
    NetState { dns: dns::state(), warp: warp::state(), vpn: vpn::detect(), elevated: sys::is_elevated() }
}

/// Runs blocking work off the main thread so the window stays responsive.
async fn blocking<T, F>(f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    let result = tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?;
    if let Err(e) = &result {
        log::error("app", e);
    }
    result
}

// ---------- crash & error log (local only) ----------

/// Errors caught by the UI (JS exceptions, failed calls).
#[tauri::command]
fn log_error(source: String, message: String) {
    let source: String = source.chars().take(32).collect();
    let message: String = message.chars().take(2000).collect();
    log::error(&format!("ui:{source}"), &message);
}

#[tauri::command]
fn diagnostics() -> String {
    log::diagnostics()
}

/// The crash report from a previous run that the user hasn't seen yet.
#[tauri::command]
fn take_crash() -> Option<String> {
    log::take_new_crash()
}

#[tauri::command]
fn open_logs() -> Result<(), String> {
    let dir = log::dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer").arg(&dir).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo { version: env!("CARGO_PKG_VERSION"), author: "willjon", providers: dns::PROVIDERS }
}

#[tauri::command]
async fn get_state() -> Result<NetState, String> {
    blocking(|| Ok(net_state())).await
}

#[tauri::command]
async fn set_dns(mode: String) -> Result<NetState, String> {
    blocking(move || dns::set(&mode).map(|_| net_state())).await
}

#[tauri::command]
async fn set_warp(on: bool) -> Result<NetState, String> {
    blocking(move || warp::set(on).map(|_| net_state())).await
}

#[tauri::command]
async fn diagnose(target: String) -> Result<diag::Diagnosis, String> {
    blocking(move || diag::diagnose(&target)).await
}

#[tauri::command]
async fn exit_location() -> Result<diag::Exit, String> {
    blocking(diag::exit_location).await
}

#[tauri::command]
async fn bench_dns() -> Result<Vec<bench::BenchItem>, String> {
    blocking(|| Ok(bench::run())).await
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    sys::open_url(&url)
}

#[tauri::command]
async fn tcp_ping(ip: String, port: u16) -> Result<Option<u64>, String> {
    blocking(move || diag::tcp_ping(&ip, port)).await
}

#[tauri::command]
async fn trace_route(ip: String) -> Result<trace::Trace, String> {
    blocking(move || trace::run(&ip)).await
}

/// "id" or "en": language for backend text and the tray menu.
#[tauri::command]
fn set_lang(app: AppHandle, lang: String, tray: State<'_, TrayState>) {
    i18n::set_en(lang == "en");
    refresh_tray(&app, &tray);
}

/// What the tray menu shows; the UI reports it after every state change.
#[derive(Default, Clone, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrayInfo {
    dns_on: bool,
    /// Provider name while Secure DNS is on, e.g. "Cloudflare".
    dns_name: String,
    warp_on: bool,
    warp_installed: bool,
}

#[derive(Default)]
struct TrayState(Mutex<TrayInfo>);

fn tray_menu(app: &AppHandle, info: &TrayInfo) -> tauri::Result<Menu<tauri::Wry>> {
    let dns_label = if info.dns_on {
        format!("Secure DNS · {}", info.dns_name)
    } else {
        "Secure DNS".to_string()
    };
    let dns = CheckMenuItem::with_id(app, "dns", dns_label, true, info.dns_on, None::<&str>)?;
    let warp = CheckMenuItem::with_id(app, "warp", "WARP", info.warp_installed, info.warp_on, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let show = MenuItem::with_id(app, "show", tr!("Buka LacakNet", "Open LacakNet"), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", tr!("Keluar", "Quit"), true, None::<&str>)?;
    Menu::with_items(app, &[&dns, &warp, &sep, &show, &quit])
}

fn tray_tooltip(info: &TrayInfo) -> String {
    let dns = if info.dns_on { info.dns_name.clone() } else { "Auto".to_string() };
    let warp = if info.warp_on { "on" } else { "off" };
    format!("LacakNet · DNS {dns} · WARP {warp}")
}

fn refresh_tray(app: &AppHandle, state: &TrayState) {
    let info = state.0.lock().map(|i| i.clone()).unwrap_or_default();
    if let Some(tray) = app.tray_by_id("main") {
        if let Ok(menu) = tray_menu(app, &info) {
            let _ = tray.set_menu(Some(menu));
        }
        let _ = tray.set_tooltip(Some(tray_tooltip(&info)));
    }
}

/// Called by the UI whenever DNS/WARP state changes, so the tray check marks stay true.
#[tauri::command]
fn set_tray_state(app: AppHandle, info: TrayInfo, tray: State<'_, TrayState>) {
    let changed = tray.0.lock().map(|mut cur| {
        let changed = *cur != info;
        *cur = info;
        changed
    });
    if changed.unwrap_or(false) {
        refresh_tray(&app, &tray);
    }
}

/// Replaces the watch list: `[[target, name], ...]`.
#[tauri::command]
fn set_watch(items: Vec<(String, String)>, watch: State<'_, watch::Watch>) {
    if let Ok(mut l) = watch.list.lock() {
        *l = items;
    }
}

// ---------- auto-update ----------

#[derive(Default)]
struct PendingUpdate(Mutex<Option<tauri_plugin_updater::Update>>);

#[derive(Serialize)]
struct UpdateInfo {
    version: String,
    notes: Option<String>,
}

#[tauri::command]
async fn check_update(app: AppHandle, pending: State<'_, PendingUpdate>) -> Result<Option<UpdateInfo>, String> {
    let update = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    let info = update.as_ref().map(|u| UpdateInfo { version: u.version.clone(), notes: u.body.clone() });
    *pending.0.lock().map_err(|e| e.to_string())? = update;
    Ok(info)
}

#[tauri::command]
async fn install_update(app: AppHandle, pending: State<'_, PendingUpdate>) -> Result<(), String> {
    let update = pending.0.lock().map_err(|e| e.to_string())?.take();
    let update = update.ok_or_else(|| tr!("Tidak ada pembaruan yang tertunda.", "No pending update."))?;
    // The NSIS installer runs in passive mode and closes this app itself.
    update.download_and_install(|_, _| {}, || {}).await.map_err(|e| tr!("Gagal memperbarui: {e}", "Update failed: {e}"))?;
    app.restart();
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Command-line modes. `--apply-dns` is the elevated helper the UI launches through UAC.
fn run_cli() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--apply-dns") => {
            let mode = args.get(1).map(String::as_str).unwrap_or("auto");
            Some(match dns::apply(mode) {
                Ok(()) => 0,
                Err(e) => {
                    let log = std::env::temp_dir().join("lacaknet-helper.log");
                    let _ = std::fs::write(log, e);
                    1
                }
            })
        }
        // Run by the uninstaller (not on updates): put DNS back to the network's own
        // if LacakNet had switched it to one of its providers. Custom setups are left alone.
        Some("--restore-dns") => {
            let mode = dns::state().mode;
            if dns::PROVIDERS.iter().any(|p| p.id == mode) {
                let _ = dns::set("auto");
            }
            Some(0)
        }
        Some("--bench") => {
            println!("{}", serde_json::to_string_pretty(&bench::run()).unwrap());
            Some(0)
        }
        Some("--diagnose") => {
            let target = args.get(1).cloned().unwrap_or_default();
            match diag::diagnose(&target) {
                Ok(d) => println!("{}", serde_json::to_string_pretty(&d).unwrap()),
                Err(e) => eprintln!("{e}"),
            }
            Some(0)
        }
        Some("--trace") => {
            match trace::run(args.get(1).map(String::as_str).unwrap_or("")) {
                Ok(t) => println!("{}", serde_json::to_string_pretty(&t).unwrap()),
                Err(e) => eprintln!("{e}"),
            }
            Some(0)
        }
        Some("--state") => {
            println!("{}", serde_json::to_string_pretty(&net_state()).unwrap());
            Some(0)
        }
        Some("--diagnostics") => {
            println!("{}", log::diagnostics());
            Some(0)
        }
        // Debug builds only: proves the crash log works end to end.
        #[cfg(debug_assertions)]
        Some("--crash-test") => panic!("crash test requested from the command line"),
        Some("--exit") => {
            match diag::exit_location() {
                Ok(e) => println!("{}", serde_json::to_string_pretty(&e).unwrap()),
                Err(e) => eprintln!("{e}"),
            }
            Some(0)
        }
        _ => None,
    }
}

fn main() {
    log::install_panic_hook();
    if let Some(code) = run_cli() {
        std::process::exit(code);
    }
    tauri::Builder::default()
        // Must be first: a second launch just brings the running window (maybe in the tray) forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(watch::Watch::default())
        .manage(PendingUpdate::default())
        .manage(TrayState::default())
        .setup(|app| {
            let menu = tray_menu(app.handle(), &TrayInfo::default())?;
            let mut tray = TrayIconBuilder::with_id("main")
                .tooltip("LacakNet")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "show" => show_main(app),
                    "quit" => app.exit(0),
                    // The UI does the switching (same code path, UAC and errors as its own toggles).
                    id @ ("dns" | "warp") => {
                        let _ = app.emit("tray-toggle", id);
                        // Menus tick the item themselves; put the real state back until the UI reports.
                        refresh_tray(app, &app.state::<TrayState>());
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show_main(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            watch::start(app.handle().clone());
            Ok(())
        })
        .on_window_event(|w, e| {
            // While servers are being watched, closing hides to the tray instead of quitting.
            if let WindowEvent::CloseRequested { api, .. } = e {
                let app = w.app_handle();
                if watch::is_active(app) {
                    api.prevent_close();
                    let _ = w.hide();
                    let _ = app
                        .notification()
                        .builder()
                        .title(tr!("LacakNet tetap memantau", "LacakNet keeps watching"))
                        .body(tr!(
                            "Kamu akan dikabari saat server online. Klik ikon tray untuk membuka, atau Keluar dari menunya.",
                            "You will be notified when the server is online. Click the tray icon to open, or Quit from its menu."
                        ))
                        .show();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            app_info, get_state, set_dns, set_warp, diagnose, bench_dns, open_url, exit_location,
            tcp_ping, trace_route, set_watch, set_lang, set_tray_state, check_update, install_update,
            log_error, diagnostics, take_crash, open_logs
        ])
        .run(tauri::generate_context!())
        .expect("failed to start LacakNet");
}
