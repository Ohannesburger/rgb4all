# Third-Party Notices & Brand Attribution

## Brand & Original Work Ownership

**`rgb4all`**, its original Rust source code, architecture, Web UI, documentation, and custom mascot/wordmark artwork (`assets/logo-*.png`, `assets/logo-animated.gif`, `assets/rgb4all.ico`) are created, owned, and branded by:

- **Author & Copyright Holder:** Berkan Özkan (<berkanozkan@ymail.com>)
- **Copyright:** Copyright © 2026 Berkan Özkan. Released under `GPL-2.0-or-later` (source code); `rgb4all` name and custom mascot/logo artwork remain branded identifiers of Berkan Özkan's `rgb4all` project.

---

## Third-Party Open-Source Crates (Statically Compiled via Cargo)

All Rust crate dependencies are used unmodified under their respective permissive open-source licenses:

| Crate | License | Upstream |
| :--- | :--- | :--- |
| `tokio` | MIT | https://github.com/tokio-rs/tokio |
| `axum` | MIT | https://github.com/tokio-rs/axum |
| `windows-sys` | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `tray-icon` | MIT OR Apache-2.0 | https://github.com/tauri-apps/tray-icon |
| `libloading` | ISC | https://github.com/nagisa/rust_libloading |
| `serde` / `serde_json` | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| `toml` | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `reqwest` | MIT OR Apache-2.0 | https://github.com/seanmonstar/reqwest |
| `sha2` | MIT OR Apache-2.0 | https://github.com/RustCrypto/hashes |
| `zip` | MIT | https://github.com/zip-rs/zip2 |
| `tracing` / `tracing-subscriber` | MIT | https://github.com/tokio-rs/tracing |
| `anyhow` | MIT OR Apache-2.0 | https://github.com/dtolnay/anyhow |
| `winresource` *(build-only)* | MIT | https://github.com/mxre/winres |

---

## Third-Party Bundled Frontend Libraries (Offline, MIT License)

All three libraries are bundled locally (zero CDN requests) inside both `crates/rgb-daemon/web/vendor/` (embedded into `rgb4all.exe`) and `site/vendor/` (`rgb4all.com`):

| Library | Version | License | Copyright | Upstream |
| :--- | :--- | :--- | :--- | :--- |
| `ola` (`ola.min.js`) | `1.2.2` | MIT | Copyright © 2019 Francisco Presencia | https://github.com/franciscop/ola |
| `motion` (`motion.min.js`) | `15.0.3` | MIT | Copyright © 2024 Motion B.V. | https://github.com/motiondivision/motion |
| `two.js` (`two.min.js`) | `0.8.26` | MIT | Copyright © 2012–2025 `@jonobr1` | https://github.com/jonobr1/two.js |

Full MIT license notice applies to each unmodified upstream distribution bundle above: permission is granted, free of charge, to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the software subject to inclusion of the above copyright and permission notices, provided **"AS IS"** without warranty.

---

## Dynamically Loaded System & Driver Interfaces (Not Redistributed)

`rgb4all` does **not** bundle or redistribute third-party kernel drivers or proprietary SDK binaries:

1. **PawnIO (`PawnIOLib.dll`, `SmbusI801.bin` [Intel], & `SmbusPIIX4.bin` [AMD])** — Copyright © `namazso`, licensed under **LGPL-2.1-or-later** (https://github.com/namazso/PawnIO / https://github.com/namazso/PawnIO.Modules). Loaded dynamically via `LoadLibrary` only if installed on the host Windows system.
2. **NVIDIA NVAPI (`nvapi64.dll`)** — Resolved dynamically from the host system's installed NVIDIA display driver (`System32`).
3. **Protocol Research Acknowledgement** — Hardware wire-protocol interoperability research acknowledges the open-source [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB) community (`GPL-2.0-or-later`).

---

## Trademarks & Non-Affiliation Disclaimer

All product names, logos, and brands mentioned in `rgb4all` (including but not limited to *Logitech, G HUB, Lightspeed, Logi Bolt, NZXT, Kraken, Colorful, iGame, Corsair, Vengeance, NVIDIA, GeForce, Intel, AMD, Razer, SteelSeries, Philips, Home Assistant,* and *Windows*) are the property of their respective owners and are used solely for hardware identification and compatibility purposes. `rgb4all` is an independent open-source project by Berkan Özkan and is not affiliated with, endorsed by, or sponsored by any of the mentioned manufacturers.
