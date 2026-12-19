fn main() {
    println!("cargo:rerun-if-changed=../../assets/rgb4all.ico");
    println!("cargo:rerun-if-changed=../rgb-daemon/assets/tray_64.rgba");
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("../../assets/rgb4all.ico");
            res.set("ProductName", "rgb4all");
            res.set(
                "FileDescription",
                "rgb4all v0.5.0-dev - Native Multi-Vendor RGB Desktop Controller",
            );
            res.set("CompanyName", "Berkan Ozkan");
            res.set(
                "LegalCopyright",
                "Copyright (C) 2026 Berkan Ozkan (berkanozkan@ymail.com)",
            );
            res.set("OriginalFilename", "rgb4all-ui.exe");
            res.set("ProductVersion", "0.5.0-dev");
            res.set("FileVersion", "0.5.0-dev");
            if let Err(e) = res.compile() {
                println!("cargo:warning=winresource icon embed warning: {e}");
            }
        }
    }
}
