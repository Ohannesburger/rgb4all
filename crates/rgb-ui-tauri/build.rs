fn main() {
    println!("cargo:rerun-if-changed=../../ui-web/dist");
    tauri_build::build();
}
