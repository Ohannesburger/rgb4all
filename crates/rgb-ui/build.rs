fn main() {
    println!("cargo:rerun-if-changed=../../assets/rgb4all.ico");
    println!("cargo:rerun-if-changed=../rgb-daemon/assets/tray_64.rgba");
}
