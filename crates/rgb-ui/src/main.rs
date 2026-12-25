#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    rgb_ui::run_from_args(&args)
}
