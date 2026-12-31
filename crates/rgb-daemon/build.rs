fn main() {
    println!("cargo:rerun-if-changed=assets/rgb4all.ico");
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/rgb4all.ico");
            res.set("ProductName", "rgb4all");
            res.set("FileDescription", "rgb4all v0.8.5-macos-beta.1 - Unified Multi-Vendor RGB Controller");
            res.set("CompanyName", "Berkan Ozkan");
            res.set("LegalCopyright", "Copyright (C) 2026 Berkan Ozkan (berkanozkan@ymail.com)");
            res.set("OriginalFilename", "rgb4all.exe");
            res.set("ProductVersion", "0.8.5-macos-beta.1");
            res.set("FileVersion", "0.8.5-macos-beta.1");
            res.set_manifest(
                r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*" />
    </dependentAssembly>
  </dependency>
</assembly>"#,
            );
            if let Err(e) = res.compile() {
                println!("cargo:warning=winresource icon embed warning: {e}");
            }
        }
    }
}
