fn main() {
    // The UI is embedded into the exe at compile time. Cargo re-checks a
    // directory recursively, so newly added files (e.g. ui/assets/qris.png)
    // also trigger a rebuild instead of shipping a stale UI.
    println!("cargo:rerun-if-changed=../ui");
    tauri_build::build()
}
