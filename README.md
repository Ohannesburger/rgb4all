<p align="center"><img src="assets/logo-full.png" width="520" alt="rgb4all brand banner"></p>

<h1 align="center">rgb4all</h1>

<p align="center">
  <b>English</b> ·
  <a href="docs/README.tr.md">Türkçe</a>
</p>

<p align="center"><b>Control multi-vendor PC RGB hardware from one ~5 MB native Rust daemon.</b><br>
Direct USB HID, Logitech HID++ 2.0, NVIDIA NVAPI I2C, signed PawnIO SMBus &amp; native macOS IOKit HID.<br>
Windows 10 &amp; 11 · macOS Beta (Universal) · Zero bloatware · Zero telemetry · No Electron.</p>

<p align="center">
  <a href="https://github.com/Ohannesburger/rgb4all/releases/latest"><b>Download Latest Main</b></a> ·
  <a href="https://github.com/Ohannesburger/rgb4all/releases/tag/v0.8.5-beta.8"><b>Latest Beta (Windows)</b></a> ·
  <a href="https://github.com/Ohannesburger/rgb4all/releases/tag/v0.8.5-macos-beta.1"><b>Beta for macOS (New!)</b></a>
</p>

| Channel | Platform | Version | Download | Notes |
| :--- | :--- | :--- | :--- | :--- |
| **Latest Stable (Main)** | Windows 10/11 (x64) | **`v0.8.5`** | [**Download Installer / Portable**](https://github.com/Ohannesburger/rgb4all/releases/latest) | **Latest · Recommended** — Blue VO!CE & EQ, 24-command Button Tray, Steam-style v3 Report |
| **Windows Beta** | Windows 10/11 (x64) | `v0.8.5-beta.8` | [Archived Beta](https://github.com/Ohannesburger/rgb4all/releases/tag/v0.8.5-beta.8) | *Outdated — `Main v0.8.5` is newer; use Main `v0.8.5` until the next beta cycle opens* |
| **Beta for macOS** | macOS (Apple Silicon & Intel) | `v0.8.5-macos-beta.1` | [**Download Universal `.dmg`**](https://github.com/Ohannesburger/rgb4all/releases/tag/v0.8.5-macos-beta.1) | **Beta Testing Open!** Native zero-crate `IOKit` HID backend (unsigned ad-hoc build) |

> **First-Launch Notes:** On **Windows**, unsigned releases may trigger SmartScreen — click *More info → Run anyway*. On **macOS**, right-click the app → *Open* (or run `xattr -cr /Applications/rgb4all.app`) to bypass Gatekeeper, then enable **System Settings → Privacy & Security → Input Monitoring** for HID device access.  
> See [PRIVACY.md](PRIVACY.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md)

<p align="center">
  <a href="#quick-start"><b>Quick start</b></a> ·
  <a href="#resource-footprint--zero-leak-benchmark"><b>Benchmarks (~5 MB RAM)</b></a> ·
  <a href="#supported-brands--reference-test-system-v050"><b>Supported hardware</b></a> ·
  <a href="#roadmap-v01x--v050"><b>Roadmap</b></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/release-v0.8.5-00b4ff" alt="Release v0.8.5">
  <img src="https://img.shields.io/badge/macOS%20beta-v0.8.5--macos--beta.1-a855f7" alt="macOS Beta v0.8.5-macos-beta.1">
  <img src="https://img.shields.io/badge/Idle%20RAM-~6%20MB%20%C2%B7%200%25%20CPU-22c55e" alt="~6 MB Idle RAM, 0% CPU">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--2.0--or--later-blue" alt="GPL-2.0-or-later"></a>
</p>

<p align="center"><img src="docs/hero-v0.8.5-en.png" width="880" alt="rgb4all v0.8.5 Modern UI live showcase"><br>
<sub><a href="site/assets/rgb4all-v0.8.5-showcase-30s.mp4"><b>Watch 30s Full Feature Showcase (1080p MP4)</b></a> &nbsp;|&nbsp; <a href="docs/v0.8.5-brand-kit.png"><b>v0.8.5 Brand Kit</b></a> &nbsp;|&nbsp; <a href="https://rgb4all.com"><b>rgb4all.com</b></a></sub></p>

---

## Why `rgb4all`? *(A Personal Need Project)*

`rgb4all` started as a **personal engineering project** created and branded by **Berkan Özkan** ([berkanozkan@ymail.com](mailto:berkanozkan@ymail.com)) to solve an everyday desktop problem: lighting up a PC with components from four different brands required installing **Logitech G HUB**, **Corsair iCUE 5**, **NZXT CAM**, and **Colorful iGameCenter** simultaneously — burning **1.5 to 2.5 GB of RAM** and keeping more than a dozen background services alive 24/7 just to hold a static color.

`rgb4all` replaces all of them with **one ~4 MB native Rust executable** (`rgb4all.exe`) that talks directly to hardware buses, idles at **`4.85 MB` Working Set RAM** and **`0.0%` CPU**, sits quietly in the Windows System Tray, and serves an instant bilingual (**EN / TR**) control panel on demand (`0 MB` UI RAM when the browser tab is closed).

---

## Vision: From Desk to Whole Home

My long-term goal with **`rgb4all`** is to keep multi-brand RGB hardware on **desktop and laptop PCs** working in harmony using the **lowest possible system resources** — zero bloatware, zero telemetry.

Beyond the PC itself, the vision extends to the **entire room and home via Home Assistant**: connecting PC peripherals, cases, and smart-home lighting ecosystems such as **Nanoleaf**, **Philips Hue**, **Govee**, and more into one simple, effortless, automated lighting experience.

---

## What you can do (`v0.8.5`)

- **Modular Add-on Plugins (0% overhead until installed):**
  - **Home Assistant (`plugin-ha`):** REST API + `rumqttc` MQTT Auto-Discovery bridge exposing **`PC Online` (LWT)**, **CPU/GPU/Estimated PC Power (W)**, **CPU/GPU Load (%)**, **RAM Usage (%)**, temperatures, RPMs, RGB light/profile select, fan preset/active switch, and wireless battery % sensors. Includes curated **Favorites (vector heart icon)**, **RGB Lights**, **Switches & Fans**, **Scenes**, **+ Add Device** picker, **Philips TV Ambilight 2-stage sync** (`Mode: manual` + 150 ms + `hs_color`), and automatic return to `FOLLOW_VIDEO: STANDARD` when PC sync is disabled.
  - **Power & Battery (`plugin-battery`):** Wireless battery monitoring for **Logitech HID++** (G915 TKL, G903, MX Master 3S, **PRO X Wireless Headset**), **Razer**, and **Sony DualSense / DualSense Edge** (USB & Bluetooth) with Smart Sleep retention, 24h drain sparkline, `%/hr` rate, and tray tooltip summary.
  - **Fans & Cooling (`plugin-fan`):** Thermal curve & mix engine across **NVIDIA NVAPI**, **NZXT Kraken USB HID**, and **PawnIO Super I/O & Intel MSR**, featuring a 2D interactive curve editor, 3-way **FanControl `.json` import**, 4 **Zero-RPM presets**, **Pump Safety Floor (`≥40%`)**, **`% PWM` / `RPM` unit toggle**, **Global & Per-Fan Tester**, **Fan Identifier (Δ RPM spike)**, and BIOS/Auto fail-safe.
- **One-Click `User Hardware Report`:** Generate an anonymized `User Hardware Report.json` (zero PII) straight from **Settings** into the install folder for community hardware support.
- **Always-Live Telemetry (`GPU °C · CPU °C` + Power/Load/RAM):** Polls LibreHardwareMonitor in the background with native **NVAPI / NVML / Win32 / PawnIO** fallback — works even with LHM closed.
- **Modern UI (HeroUI) Default + Classic UI Parity + Web UI (`:7878`):** Frameless Tauri v2 desktop window with integrated titlebar controls, collapsed hamburger sidebar by default, 8 Porsche Iconic Accent palettes, Light/Dark/System themes, and 6 consolidated tabs (**RGB Studio · Hardware · Battery · Fans & Cooling · Home Assistant · Settings**). Switch anytime between **Modern UI (HeroUI)**, **Classic UI**, and **Web UI** in Settings.

- **Unified Single-Exe (`rgb4all.exe`) + Dedicated `uninstall.exe` + Web UI (`:7878`)** — Launching `rgb4all.exe` opens the frameless native Rust Windows UI and auto-starts the background daemon; switch to Web UI in Settings for ultra-low `~5 MB` RAM usage (`Use Windows UI` / `Use Web UI` synced between both UIs). Includes a branded WiX `.msi` installer (`rgb4all-v0.8.2-installer-x64.msi`) and non-freezing self-evacuating `uninstall.exe`.

- **One panel for multiple brands** — Control keyboard, mouse, AIO cooler, motherboard/case ARGB fans, GPU, and DDR4/DDR5 memory simultaneously or individually, with brand filter pills and per-device brightness sliders.
- **Hardware Offload (0% RF / CPU)** — Uploads `Breathing` (`0x02`) and `Rainbow` (`0x03`) directly to supported Logitech HID++ `0x8071` chips (`hardware_offload = true` default) so the daemon sends zero animation frames over RF/CPU.
- **Screen Ambience (DXGI Desktop Duplication)** — Samples screen edges and average color at ~0.5% CPU via `DXGI_OUTDUPL` (with lightweight Win32 GDI 32×18 downscale fallback) and smoothly syncs your RGB setup to what's on screen.
- **Auto Setup & Auto Updater** — Interactive `rgb4all setup` wizard (`--install`, `--uninstall`, `--startup-on`, `--fix-conflicts`, `winget` manifest) plus one-click `rgb4all update --apply` / Web UI **Update Now** (`SHA256SUMS.txt` verified `.bak` swap + clean restart).
- **Offline glassmorphism UI (`ola` + `motion` + `two.js`)** — Live interactive PC rig preview canvas, 60 FPS smoothed RGB/brightness transitions, and fluid UI animations bundled locally with zero CDN calls.
- **Process History (Last 5)** — Compact timestamped activity feed directly below Connected Hardware (bilingual EN/TR).
- **Opt-in Smart Automation (Default: OFF)** — Main-page checkboxes for **Process Auto-Switch** (`DCS.exe`, `FlightSimulator.exe`, `FlightSimulator2024.exe`, `vlc.exe`), **Global Hotkeys** (`Ctrl+Alt+Shift+0..4`), and **Lock/Sleep (`Win+L`) Auto-Blackout**, persisted in `state.json` with zero extra threads/CPU when disabled.
- **Force Refresh, Conflict Detection & Profiles** — One-click hardware re-scan (`POST /api/devices/refresh`), running vendor RGB conflict warning badge (`G HUB`, `iCUE`, `CAM`, `iGameCenter`, etc.), custom scenario creation/deletion, and JSON `Export`/`Import`.
- **Optional LAN / API Token** — Set `lan_enabled = false` for loopback-only binding or `api_token` in `config.toml` to require Bearer/`X-API-Token` auth on `/api/*` and `/ws`.
- **Zero-RAM on-demand UI** — Left-click the custom `rgb4all` tray icon to open `http://127.0.0.1:7878` in your default browser; close the tab and UI memory drops back to zero.
- **Bilingual interface (`EN | TR`)** — Persistent English and Turkish toggle (`/?lang=en`, `/?lang=tr`) with zero page reload.
- **Wireless battery & wake smartness** — Never spams RF packets while wireless peripherals sleep. Passively listens for HID++ `0x1D4B` wake events and restores your static color or hardware-offloaded effect within ~50 ms of touching the keyboard or mouse.
- **Built-in effects, 16 Global Color swatches & 28 presets** — 15 built-in effects (`Static`, `Breathing`, `ColorPulse`, `Rainbow`, `SpectrumCycle`, `Wave`, `Cyberpunk`, `Aurora`, `Sunset`, `Candle`, `Strobe`, `Police`, `ScreenAmbience` *DXGI*, `Off` *Blackout*, and `TempReactive` powered by LibreHardwareMonitor `:8085`), plus 16 one-click Global Default Color swatches and 28 built-in profiles (top 10 Quick Profiles + 18 in Master Control pull-down).
- **Home Assistant & Deskpanel ready** — Full JSON REST API and `/ws` WebSocket push out of the box (includes [ha-integration-example.yaml](ha-integration-example.yaml)).

---

## Resource Footprint & Zero-Leak Benchmark

Measured live on Windows 11 Pro x64 driving all 6 physical RGB controllers simultaneously:

| Metric | 4 Vendor RGB Suites *(Combined)* | `rgb4all v0.8.0` *(Native Rust)* |
| :--- | :--- | :--- |
| **Background Processes / Services** | 15+ processes & kernel services | **1 silent `.exe`** (`windows_subsystem`) |
| **Disk / Binary Size** | ~3.5+ GB installed | **~8 MB** unified binary (`.msi` or portable `.zip`) |
| **Settled Idle RAM (Working Set)** | ~1.5 – 2.5 GB | **`~6 – 8 MB`** *(RGB + Battery + Fan + HA MQTT)* |
| **Warmed Peak RAM (HTTP + WS + HA MQTT)** | ~1.8 – 2.8 GB | **`~18 MB`** Working Set |
| **Native Desktop Window (while open)** | Always resident (hundreds of MB) | **`~55–65 MB`** *only while UI window is open* (**`0 MB`** when closed) |
| **Idle CPU Usage (Static / Off)** | 1.5% – 6.0% continuous | **`0.0%`** (`tokio::Notify` zero-spin sleep) |
| **75-Cycle Stress & Handle Leak Test** | — | **`Δ = 0` handles (zero leak)** |

<sub>*Note: The vendor footprint above reflects 4 RGB suites combined; adding a 5th or 6th vendor app increases RAM usage and background service overhead even further. In `v0.8.2`, the 24/7 background daemon (`rgb4all.exe serve`) idles at ~5–7 MB RAM; opening the unified `eframe`/`glow` native desktop window allocates ~55–60 MB of OpenGL/font-atlas memory while open and releases it (`0 MB`) as soon as the window is closed.*</sub>

---

## Supported Brands & Reference Test System (`v0.8.2`)

> [!IMPORTANT]
> **`v0.8.2` Hardware Scope (Intel + AMD Active Together):** `rgb4all v0.8.2` supports **8 major RGB brands** — **Logitech, NZXT, Colorful (NVIDIA NVAPI + Motherboard ARGB), Corsair, AMD, MSI, Razer, and SteelSeries** (including **Headsets** in Live Hardware Preview). **Both Intel I801 (`SmbusI801.bin`) and AMD AM4/AM5 PIIX4 (`SmbusPIIX4.bin`) SMBus DRAM drivers share the unified `crates/rgb-smbus` crate** via signed `PawnIO` (not Intel-only or AMD-only!). Run `rgb4all.exe` **as Administrator** so `PawnIO.sys` can open Corsair DDR5 / AMD SMBus DRAM.

### Tested Reference Workstation
- **CPU:** Intel Core i9-14900KF
- **Motherboard:** Colorful BATTLE-AX Z790M-PLUS D5
- **GPU:** Colorful iGame GeForce RTX 4080 (16 GB)
- **Memory:** 64 GB (2×32 GB) Corsair Vengeance RGB DDR5-6400 (`CMH64GX5M2Y6400C32`)
- **Liquid Cooler:** NZXT Kraken Elite V2
- **Keyboard & Mouse:** Logitech G915 TKL Lightspeed & Logitech G903 Lightspeed
- **OS:** Windows 11 Pro x64

### `v0.8.2` Supported RGB Controllers

| Brand | Model | Bus / Wire Protocol | Identifier | Capabilities |
| :--- | :--- | :--- | :--- | :--- |
| **Logitech** | **G915 TKL, G903 & HID++ 2.0** *(Lightspeed & Wired)* | USB HID++ 2.0 (`UP=0xFF00 U=0x0002`, 20B) | `046D:*` (`C545`, `C343`, `C539`, `C086`, auto-probe) | Dynamic `0x8100`/`0x8040`/`0x8071` control, **hardware offload** (`0x02` Breathing / `0x03` Rainbow = 0% RF/CPU), passive `0x1D4B` wake restore |
| **NZXT** | **Kraken Elite / Plus / Z / X3 & Smart Device V2** | USB HID (`2024+` 512B Direct `0x26 0x14` + `Hue2` 64B) | `1E71:*` (`3012`, etc.) | Direct GRB/RGB control across pump ring & fan channels |
| **Colorful** | **BATTLE-AX Z790M-PLUS D5 & 2F4C Motherboards** | USB HID (`UP=0xFF01`, `0x88` Windowed + `0xFF` Commit) | `2F4C:1000..1003` | 140-LED direct ARGB streaming with 150 ms MCU watchdog keepalive |
| **Colorful** | **iGame GeForce RTX 4080 & iGame GPUs** | NVIDIA NVAPI I2C (`NvAPI_I2CWriteEx`) | PCI Subsys `*7377`, I2C `0x61` | 11-byte CRC V1 protocol, strictly gated by Colorful PCI Subsys Vendor `0x7377` |
| **Corsair (Intel)** | **Vengeance RGB DDR4 / DDR5** | **Intel I801 SMBus** via signed `PawnIO` (`SmbusI801.bin`) | SMBus `0x18..0x1F` / `0x58..0x5F` | Regs `0x43`/`0x44` verification, CRC-8 32B block write (`0x31`) + `0x90/0xA0` word fallback |
| **AMD (AM4 / AM5)** | **AM4 / AM5 SMBus DDR4 / DDR5 DRAM** *(Active Alongside Intel)* | **AMD PIIX4 SMBus** via signed `PawnIO` (`SmbusPIIX4.bin`) | SMBus `0x58..0x5F` (DDR4) / `0x18..0x1F` (DDR5) | Dynamic module search, CRC-8 32B block write + `0x90/0xA0` fallback (`safe_mode = true` default) |
| **MSI** | **Mystic Light Motherboards** | USB HID (`Report ID 0x52`, 64B / 185B) | `1462:*` | Multi-zone steady/off control without flash writes (`save_data = 0x00`) |
| **Razer** | **Chroma Peripherals** | USB HID (90B / 91B Win Feature Report + XOR CRC) | `1532:*` | Extended Matrix (`0x0F/0x02`) & Standard LED (`0x03/0x03`) without flash writes |
| **SteelSeries** | **Apex / Rival / Aerox / Arctis** | USB HID (64B Output / Feature Report) | `1038:*` | Static/off color control for keyboards, mice, and headsets |

---

## Architecture & Tech Stack

```mermaid
flowchart TD
    subgraph UI["Clients & Automation"]
        WinUI["Native Windows UI (rgb4all.exe · eframe/egui)"]
        Web["Embedded Bilingual Web UI (http://127.0.0.1:7878)"]
        Tray["Windows System Tray (preferred_ui toggle)"]
        HA["Home Assistant / Deskpanel (REST & WebSocket)"]
        LHM["LibreHardwareMonitor JSON (:8085)"]
    end

    subgraph Core["rgb4all v0.8.2 Core (Rust · 16 Crates · MSVC CFG + Static CRT)"]
        Axum["Axum HTTP/WS (CSP · constant_time_eq · Loopback Default)"]
        Engine["RgbEngine (0% Idle · Poison-Safe · HW Offload · DXGI)"]
        Plugins["plugin-battery · plugin-fan · plugin-ha (REST + MQTT)"]
        Sec["Windows DPAPI Secrets · Unified Backup · SHA-256 Updater"]
        Auto["AutomationManager (Default OFF, 0 Threads)"]
        Cfg["config.toml · atomic state.json · User Hardware Report"]
    end

    subgraph Drivers["Native Hardware Drivers"]
        Logi["driver-logitech (HID++ 2.0 · 0x8071 · DPI/Hz · SmartShift · Buttons)"]
        Nzxt["driver-nzxt (Direct2024Plus + Hue2 + Fan/Pump)"]
        Color["driver-colorful (2F4C:* HID + NVAPI I2C)"]
        Cors["driver-corsair (Intel I801 SMBus)"]
        Amd["driver-amd (AMD PIIX4 AM4/AM5 SMBus)"]
        Msi["driver-msi (1462:* 64/185B HID)"]
        Razer["driver-razer (1532:* 90B CRC HID)"]
        Steel["driver-steelseries (1038:* 64B HID)"]
        Smbus["rgb-smbus (Shared PawnIO · ProgramFiles-First)"]
        Hid["rgb-hid (Win32 Overlapped HID)"]
    end

    subgraph Buses["Windows Kernel & Driver Buses"]
        WinHid["hid.dll / setupapi.dll"]
        NvDll["nvapi64.dll (NVIDIA Driver)"]
        Dxgi["d3d11.dll DXGI / GDI 32x18"]
        PawnDll["PawnIOLib.dll + SmbusI801.bin (Intel) & SmbusPIIX4.bin (AMD)"]
    end

    WinUI <-->|"REST :7878"| Axum
    Web <-->|"REST + /ws"| Axum
    HA <-->|"POST /api/*"| Axum
    Tray -->|"Arc<RgbEngine>"| Engine
    Axum <--> Engine
    Cfg <--> Engine
    LHM -.->|"CPU / GPU °C"| Engine
    Dxgi -.->|"ScreenAmbience"| Engine

    Engine --> Logi & Nzxt & Color & Cors & Amd & Msi & Razer & Steel
    Logi & Nzxt & Color & Msi & Razer & Steel --> Hid --> WinHid
    Color --> NvDll
    Cors & Amd --> Smbus --> PawnDll
```

| Crate | Version | License | Purpose |
| :--- | :--- | :--- | :--- |
| `tokio` | `1.x` | MIT | Async runtime, timers, and zero-CPU `Notify` idle loop |
| `axum` | `0.7` | MIT | Embedded HTTP server, REST API, CSP/security headers, and `/ws` WebSocket push |
| `eframe` / `egui` | `0.38` | MIT / Apache-2.0 | Frameless native Windows desktop UI (`rgb4all.exe`, `glow` renderer, zero Electron/WebView2) |
| `rumqttc` | `0.24` | Apache-2.0 | Optional Home Assistant MQTT Auto-Discovery, LWT `PC Online` & power/temp/load telemetry (`plugin-ha`) |
| `reqwest` | `0.12` | MIT / Apache-2.0 | Home Assistant REST sync, Philips Ambilight 2-stage control & GitHub release updater |
| `image` | `0.25` | MIT / Apache-2.0 | PNG icon & header texture loading in `rgb4all.exe` |
| `sha2` / `zip` | `0.10` / `9.10` | MIT / Apache-2.0 | `SHA256SUMS.txt` verification & bounded (`50 MB`) release zip extraction |
| `windows-sys` | `0.59` | MIT / Apache-2.0 | Direct Win32 FFI (`SetupDi*`, `HidD_*`, DPAPI `CryptProtectData`, clipboard, DXGI/GDI, `NVML`) |
| `tray-icon` | `0.19` | MIT / Apache-2.0 | Native Windows System Tray icon & `preferred_ui` dynamic profile menu |
| `libloading` | `0.8` | ISC | Runtime dynamic loading of `nvapi64.dll`, `nvml.dll`, and ProgramFiles-first `PawnIOLib.dll` |
| `serde` / `serde_json` / `toml` | `1.x` / `0.8` | MIT / Apache-2.0 | `config.toml` profiles, atomic `state.json` persistence, `diag --export`, and JSON API |
| `rumqttc` | `0.24` | Apache-2.0 | Home Assistant MQTT Auto-Discovery, LWT `PC Online` status, power/load/temp/fan/battery publishing |
| `reqwest` | `0.12` | MIT / Apache-2.0 | Home Assistant REST API, LibreHardwareMonitor polling (`:8085`), GitHub Releases check, and UI ↔ daemon client |
| `tracing` / `tracing-subscriber` | `0.1` / `0.3` | MIT | Structured logging to `rgb4all.log` with `5 MB` rotation (`rgb4all.log.old`) |

---

## Quick Start

### 1. Install via `.msi` Wizard or Run Portable
1. Download **`rgb4all-v0.8.5-installer-x64.msi`** (recommended) or **`rgb4all-v0.8.5-portable-windows-x86_64.zip`** from [**Latest Stable Release (v0.8.5)**](https://github.com/Ohannesburger/rgb4all/releases/latest).
2. *(Optional — Intel Corsair & AMD AM4/AM5 SMBus DRAM only)* Install the signed [**PawnIO**](https://pawnio.eu) driver, place `SmbusI801.bin` (**Intel**) and/or `SmbusPIIX4.bin` (**AMD**) next to `rgb4all.exe` (or in `C:\Program Files\PawnIO\`), set `safe_mode = false` under `[drivers.corsair]` / `[drivers.amd]`, and run `rgb4all.exe` as Administrator. Both Intel and AMD SMBus drivers work side-by-side.
3. Launch `rgb4all.exe` — it opens the frameless Windows UI and auto-starts the background daemon (`serve`) in the Windows System Tray. You can enable **"Start rgb4all with Windows"** under **System & Updates**, or use `Check for updates...` in the tray/UI for one-click SHA-256 verified updates.

> [!NOTE]
> **Windows SmartScreen Notice (Unsigned Binary):** Releases are currently unsigned while building community visibility to reapply for SignPath Foundation code signing (see [Issues](https://github.com/Ohannesburger/rgb4all/issues)). All releases are compiled publicly via GitHub Actions with `SHA256SUMS.txt` and build provenance attestations. Verify with `Get-FileHash .\rgb4all.exe -Algorithm SHA256`, then click **More info → Run anyway** (or run `Unblock-File .\rgb4all.exe`).

### 2. Build from Source
```powershell
cargo build --release

.\target\release\rgb4all.exe scan --probe         # Enumerate HID buses & probe RGB controllers
.\target\release\rgb4all.exe diag --export        # Export zero-PII rgb4all-diag.json (schema v2)
.\target\release\rgb4all.exe setup --wizard       # Interactive install / startup / conflict fixer
.\target\release\rgb4all.exe update --check       # Check GitHub releases/latest (or --apply)
.\target\release\rgb4all.exe serve                # Silent background daemon + Tray + Web UI (:7878)
.\target\release\rgb4all.exe serve --no-tray      # Headless daemon mode
.\target\release\rgb4all.exe --version            # Print version & author signature
.\target\release\rgb4all.exe                      # Launch unified v0.8.2 frameless Windows UI (auto-starts daemon)
.\target\release\rgb4all.exe --settings           # Open System & Updates / Startup settings
.\target\release\uninstall.exe                    # Dedicated non-freezing GUI uninstaller (--silent for unattended)
```

### REST & WebSocket API (`:7878`)
- `GET /` (`?lang=en` | `?lang=tr`) — Embedded bilingual Web Control Panel (zero-CDN `/vendor/*`)
- `GET /api/status` — Version, master power, active profile, LHM temps, devices, last 5 `history` entries, `conflicts`, automation flags, LAN/auth flags
- `GET /api/devices` — Discovered RGB controllers & zones
- `POST /api/devices/refresh` — Force re-scan all drivers while preserving device states & re-checking conflicts
- `POST /api/automation` — `{"process_auto_switch_enabled": false, "global_hotkeys_enabled": false, "lock_screen_blackout_enabled": false, "hardware_offload": true, "language": "en"}`
- `GET /api/update/check` / `POST /api/update/apply` — Check GitHub Releases, download zip, verify `SHA256SUMS.txt`, swap `.bak`, and restart cleanly
- `POST /api/power` — `{"on": true}` or `{"on": false}`
- `POST /api/all/color` — `{"r": 238, "g": 255, "b": 0, "brightness": 100}`
- `POST /api/all/effect` — `{"effect": {"type": "Rainbow", "speed": 1.0}, "brightness": 100}`
- `POST /api/devices/:id/state` — Per-device effect, brightness, and enable toggle
- `GET /api/profiles` / `POST /api/profiles` / `DELETE /api/profiles/:name` / `POST /api/profiles/:name/apply`
- `GET /api/profiles/export` / `POST /api/profiles/import` — Backup & restore profiles as JSON
- `POST /api/hardware/report` — Generates anonymized `User Hardware Report.json` (zero PII) inside the install directory
- `GET /api/plugins/ha` / `POST /api/plugins/ha/config` / `POST /api/plugins/ha/refresh` / `POST /api/plugins/ha/entity/control` — Home Assistant REST & MQTT bridge endpoints
- `GET /ws` — Real-time WebSocket state synchronization

---

## Roadmap (`v0.1.x` → `v1.0`)

- **`v0.1.0` *(Initial)*:** Core daemon, 4 brands (Logitech, NZXT, Colorful, Corsair), embedded Web UI (`:7878`), System Tray, REST/WS API, LHM `TempReactive`.
- **`v0.1.1` *(Minor)*:** Atomic `state.json` persistence, dynamic `PawnIO` lookup, anonymized HA template.
- **`v0.1.2` *(Minor)*:** G915 TKL Rainbow fix, Tray Exit fix, 3 sample scenarios, GitHub icon (`Ohannesburger`), passive **Update Checker**, **Single Instance** lock, and `5 MB` **log rotation**.
- **`v0.1.3` *(Minor)*:** Universal discovery for existing 4 brands and anonymized **`rgb4all diag --export`** JSON report.
- **`v0.1.4` *(Minor)*:** **AMD** AM4/AM5 SMBus (`SmbusPIIX4.bin`) and **MSI Mystic Light** (`VID 1462` USB HID 64/185B) drivers.
- **`v0.1.5` *(Minor)*:** **Razer Chroma** (`VID 1532` 90B HID + XOR CRC) and **SteelSeries** (`VID 1038` Apex/Rival/Arctis USB HID) drivers.
- **`v0.2.0` *(UI & Smart Automation)*:** Unified glassmorphism **Web UI & `rgb4all.com`** powered by offline-bundled **`ola`**, **`motion`**, and **`two.js`** (interactive live rig preview), **Process History (Last 5)**, **Force Device Refresh**, brand filters, per-device brightness, profile create/delete + JSON `Export`/`Import`, persistent `EN/TR` preference, vendor conflict warning badge, **Process Auto-Switch**, **Global Hotkeys**, and **Lock/Sleep (`Win+L`) Auto-Blackout** (all strictly **default OFF**, zero threads when off), optional **LAN / API token** auth, GitHub icon, and passive SemVer Update Checker.
- **`v0.3.0` *(Auto Setup & Hardware Offload)*:** **Hardware Effect Offload** (`RgbDevice::offload_effect`, Logitech `0x8071` Breathing/Rainbow chip offload for 0% RF/CPU), **`rgb4all setup`** CLI + interactive wizard (`--install`, `--uninstall`, `--startup-on`, `--fix-conflicts`, `packaging/setup.ps1`), **`winget` manifest** (`packaging/winget/`), and **schema v2 `diag --export`**.
- **`v0.4.0` *(Auto Updater & Screen Ambience)*:** **DXGI Desktop Duplication** `ScreenAmbience` effect (with lightweight 32×18 Win32 GDI fallback), **`rgb4all update --check/--apply`** + Web UI one-click **Update Now** (`SHA256SUMS.txt` verified `.bak` swap + clean restart), and full docs & site synchronization across Intel + AMD SMBus platforms.
- **`v0.5.0` *(Native Windows UI)*:** Dedicated lightweight native Rust desktop application (`crates/rgb-ui` → `rgb4all-ui.exe`, `~6.04 MB`, built on `eframe` / `egui` — zero Electron/WebView2) paired with the daemon's `:7878` REST API, featuring glassmorphism theme, interactive `Painter` rig preview, TR/EN switching, DXGI `ScreenAmbience`, Smart Automation toggles, Process History, offline daemon launcher, integrated Update Checker, **Native GUI Setup & Uninstaller (`--setup` / `--uninstall`)**, and synchronized **`preferred_ui` tray interface toggle** (`Use Windows UI` / `Use Web UI`).
- **`v0.5.1` *(Security & Robustness)*:** Loopback-by-default (`lan_enabled = false`), CSP/`nosniff`/`X-Frame-Options` headers, `constant_time_eq` token auth, updater `https` host allowlist + `50 MB` zip-bomb cap, poison-safe `lock_unpoisoned()` mutexes, `safeHex()`/`escapeHtml()` XSS hardening, and `http(s)`-only URL opening.
- **`v0.5.2` *(Compactness & Refactor)*:** Extracted shared **`crates/rgb-smbus`** (ProgramFiles-first `PawnIOLib.dll` lookup; `-650+` duplicate lines across `driver-corsair` & `driver-amd`) and reduced `rgb-ui` idle repaint to `1000 ms`.
- **`v0.5.3` *(Razer Bugfix)*:** Fixed **Razer Cobra Pro (`1532:00B0`/`0x00AF`)** and modern Razer mice (`0x0078..=0x00FF`) using `tx_id = 0x1F` instead of `0xFF`, plus `HidD_GetFeature` response status check and automatic `0x1F ↔ 0xFF` fallback.
- **`v0.6.0` *(MSI & Auto-Updater)*:** Official WiX v5 `.msi` installer wizard, zero `powershell.exe`/`cmd.exe` subprocesses, dual-binary SHA-256 auto-updater with tray **"Check for updates..."**, clean **"All done"** screen, left sidebar UI, and **Logitech G915 TKL hardware sleep fix**.
- **`v0.6.1` *(Unified Single-Exe, Frameless UI, Headset Preview & Branded Installer)*:** Merged desktop UI + daemon into **one `rgb4all.exe`** (Windows UI default, Web UI optional for ~5 MB RAM), strict single-instance focus lock, frameless integrated window controls + full-box lightbulb-cat logo, dedicated **`uninstall.exe`**, **Headset** support & live rig preview, branded `.msi` wizard graphics, and `installer` / `portable` release naming.
- **`v0.6.2` *(Tray Quit Sync, Startup Toggles, 15 Effects / 28 Presets & Non-Freezing Uninstaller)*:** Fixed Tray Quit leaving UI open / resurrecting daemon, fixed `pill_toggle_switch` responsiveness + added **"Start with Windows"** (`HKCU\...\Run` / Task Scheduler), made `uninstall.exe` self-evacuate to `%TEMP%` & run asynchronously without freezing when *"Keep my settings"* is checked, capped top Quick Profiles at **10**, and added **16 Global Color swatches + 15 effects + 18 extra presets** in the **Master Control pull-down**.
- **`v0.7.0–v0.8.2` *(Battery, Fan & Compact UI)*:** Modular **Power & Battery** (`plugin-battery`, incl. Logitech PRO X Wireless Headset & DualSense) and **Fans & Cooling** (`plugin-fan`, 2D curve editor, FanControl `.json` import, RPM/% toggle, Pump Safety Floor, Global/Per-Fan Tester & Identifier), compact frameless titlebar, unified pill UI, missing driver warnings with official download links, and Logitech HID++ 2.0 **mouse DPI & Polling Rate** tuning.
- **`v0.8.0–v0.8.3` *(Home Assistant, Power Telemetry, DXGI & Clipboard Fixes)*:** Optional `plugin-ha` (16th workspace crate) with **REST + MQTT Auto-Discovery**, **LWT `PC Online`**, **CPU / GPU / Estimated PC Power (W)**, **CPU / GPU Load (%)**, **RAM Usage (%)**, curated **Favorites (vector heart icon)** / **RGB Lights** / **Switches & Fans** / **Scenes** + searchable **+ Add Device** picker, **Philips TV Ambilight 2-stage sync** (`Mode: manual` + auto-restore to `FOLLOW_VIDEO: STANDARD`), **DXGI monitor/HDR switch crash fix**, global **Win32 `Ctrl+C`/`Ctrl+X`/`Ctrl+V`**, and one-click **`User Hardware Report`** button in Settings.
- **`v0.8.4` *(Modern UI (HeroUI) Default, 6-Tab Consolidation, Fan RPM Editor & Classic Parity)*:** Launched the frameless **Modern UI (HeroUI)** as the default desktop experience (`rgb-ui-tauri` 17th crate) with 8 Porsche Iconic Accent palettes, collapsed-by-default hamburger sidebar, 5s Hardware CPU/GPU/RAM/Disk telemetry + PawnIO/LHM alerts, Active/Passive Battery split + Bluetooth/BLE deduplication, full-width `% PWM` / `RPM` interactive fan curve editor (`+ Add Custom Curve`, editable point cards), tray double-click restore for minimized frameless windows, curated 12 built-in profiles (removed `Off`, `Sunset` & 14 single-color presets), and full Classic UI feature parity.
- **`v0.8.5` *(Current — Steam-Style v3 Report, Pro Headset Audio & Blue VO!CE, 24-Command Button Tray & Isometric Preview)*:** Added **Steam Survey-style `User Hardware Report` (`schema_version: 3`, Zero-PII)** with Secure Boot/TPM 2.0, CPU ISA flags, GPU VendorID/DeviceID/Hz, Audio endpoints & storage summary; fixed **Logitech `0x8300` onboard EQ** (`fn 0x20`/`0x30`), **Blue VO!CE `LSC`/`PK`/`HSC`** + anti-clipping Preamp, customizable Headphone EQ presets, Equalizer APO Surround width, and native WAV **Mic Test + Download Sample**; added **24-command Button Inspector Tray + G-Shift 2 + Macro Recorder**, **Detailed Isometric** Live Hardware Preview, **NPU & Network** 5s telemetry, stamped export filenames, and container-responsive fluid layout.
- **`v0.9` *(Planned)*:** **Bug Squash & Code-Signed App** — stability polish and signed MSI / `.exe` releases for SmartScreen-free installation.
- **`v1.0` *(Planned)*:** **Feature-Complete Major Release** — full stable public release.

---

## Help Make `rgb4all` Universal *(Community Hardware Support)*

`rgb4all` is a solo open-source project and I don't own every RGB device on the market — **your hardware reports directly help expand support for everyone.**

1. **Generate a hardware report (zero personal data):** Click **Settings → User Hardware Report** in the app (saves `User Hardware Report.json` into the install folder) or run `.\rgb4all.exe diag --export` in PowerShell.
2. **Open a GitHub Issue:** Go to [**Issues → New Issue**](https://github.com/Ohannesburger/rgb4all/issues/new) and share your exact **brand/model**, the `scan --probe` output (VID/PID & UsagePage), and whether it is wired or wireless.
3. **Test or submit a PR:** If you're a Rust developer, feel free to open a Pull Request — even simple "works / doesn't work" test confirmations on new models are hugely helpful!

---

## Open-Source Ecosystem & Active Helper Repositories

`rgb4all` integrates with and builds upon the following active open-source projects, drivers, frameworks, and libraries:

| Category | Project / Repository | Role in `rgb4all` |
| :--- | :--- | :--- |
| **Hardware & Kernel** | [namazso/PawnIO](https://github.com/namazso/PawnIO) & [PawnIO.Modules](https://github.com/namazso/PawnIO.Modules) *(LGPL-2.1)* | Dynamic Intel/AMD SMBus & Super I/O ring-0 bridge for RAM RGB & fan control |
| **Telemetry** | [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) *(MPL-2.0)* | Optional `:8085` CPU/GPU/motherboard temperature & fan sensor feed |
| **Audio DSP** | [Equalizer APO](https://github.com/jthedering/equalizerapo) *(GPL-2.0)* | Real-time Windows capture/render DSP & Blue VO!CE / Surround EQ bridge |
| **Protocols & Curves** | [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB) *(GPL-2.0)* · [FanControl](https://github.com/Rem0o/FanControl.Releases) | Hardware RGB wire-protocol research, OpenRGB SDK port `:6742`, `.json` curve import |
| **Desktop & Web UI** | [Tauri](https://github.com/tauri-apps/tauri) · [egui / eframe](https://github.com/emilk/egui) · [React](https://github.com/facebook/react) · [Vite](https://github.com/vitejs/vite) · [Tailwind CSS](https://github.com/tailwindlabs/tailwindcss) · [Lucide](https://github.com/lucide-icons/lucide) | Modern HeroUI shell, Classic native Rust UI, and Lucide vector iconography |
| **Core Rust Crates** | [tokio](https://github.com/tokio-rs/tokio) · [axum](https://github.com/tokio-rs/axum) · [windows-rs](https://github.com/microsoft/windows-rs) · [tray-icon](https://github.com/tauri-apps/tray-icon) · [rumqttc](https://github.com/bytebeamio/rumqtt) · [reqwest](https://github.com/seanmonstar/reqwest) · [serde](https://github.com/serde-rs/serde) · [libloading](https://github.com/nagisa/rust_libloading) · [sha2](https://github.com/RustCrypto/hashes) · [zip](https://github.com/zip-rs/zip2) · [tracing](https://github.com/tokio-rs/tracing) · [anyhow](https://github.com/dtolnay/anyhow) | Async daemon runtime, REST/WS server, Win32/COM FFI, MQTT HA bridge & updater |
| **Embedded Web UI** | [ola](https://github.com/franciscop/ola) · [motion](https://github.com/motiondivision/motion) · [two.js](https://github.com/jonobr1/two.js) *(MIT)* | Zero-CDN offline bundled animation & 2D live rig preview |
| **UI Audit** | [yasirnoori/unslop-dashboard](https://github.com/yasirnoori/unslop-dashboard) | Layered spacing, contrast (4.5:1), typography & visual audit discipline |

---

## Branding, License & Disclaimers

<p align="center"><img src="assets/logo-animated.gif" width="320" alt="rgb4all animated logo"></p>

- **Original Work & Branding:** `rgb4all` is conceived, written, and branded by **Berkan Özkan** ([berkanozkan@ymail.com](mailto:berkanozkan@ymail.com)). Source code is licensed under [**GPL-2.0-or-later**](LICENSE). All third-party open-source crate licenses and acknowledgements are documented in [**THIRD_PARTY_NOTICES.md**](THIRD_PARTY_NOTICES.md); apart from those licensed third-party components, the `rgb4all` brand, original code, and custom artwork are copyright **© 2026 Berkan Özkan**.
- **Hardware & SMBus/I2C Disclaimer (NO WARRANTY):** `rgb4all` interacts directly with low-level USB HID, GPU I2C, and motherboard SMBus registers and is provided **"AS IS" without warranty of any kind**. SMBus writes default to `safe_mode = true` in `config.example.toml`.
- **Dynamic Drivers & Trademarks:** `PawnIO` (`LGPL-2.1-or-later`) and `nvapi64.dll` are loaded dynamically from the host OS and are not redistributed in release archives.
- **Trademark & Non-Affiliation Disclaimer:** All product names, logos, and brands mentioned in `rgb4all` are the property of their respective owners and are used solely for hardware identification and compatibility purposes. `rgb4all` is an independent open-source project and is not affiliated with, endorsed by, or sponsored by any of the mentioned manufacturers.
