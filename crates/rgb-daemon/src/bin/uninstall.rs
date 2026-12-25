#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    let silent = std::env::args()
        .any(|a| a == "--silent" || a == "/S" || a == "--uninstall-silent");
    let _ = rgb_ui::run_uninstaller_ui(silent);
}
