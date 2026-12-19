<p align="center"><img src="assets/logo-animated.gif" width="240" alt="rgb4all animated logo"></p>

<h1 align="center">rgb4all</h1>

<p align="center">
  <b>English</b> ·
  <a href="docs/README.tr.md">Türkçe</a>
</p>

<p align="center"><b>Control multi-vendor PC RGB hardware from one ~5 MB native Rust daemon.</b><br>
Direct USB HID, Logitech HID++ 2.0, NVIDIA NVAPI I2C and signed PawnIO SMBus.<br>
Windows 10 &amp; 11 · Zero bloatware · Zero telemetry · No Electron or WebView2 runtime.</p>

<p align="center">
  <a href="#quick-start"><b>Quick start</b></a> ·
  <a href="#resource-footprint--zero-leak-benchmark"><b>Benchmarks (~5 MB RAM)</b></a> ·
  <a href="#supported-brands--reference-test-system-v01"><b>Supported hardware</b></a> ·
  <a href="#roadmap-v01x--v050"><b>Roadmap</b></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/release-v0.2.0-00b4ff" alt="Release v0.2.0">
  <img src="https://img.shields.io/badge/Windows%2010%20%C2%B7%2011-Native%20Rust-dea584" alt="Windows 10/11 Native Rust">
  <img src="https://img.shields.io/badge/Idle%20RAM-4.85%20MB%20%C2%B7%200%25%20CPU-22c55e" alt="4.85 MB Idle RAM, 0% CPU">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--2.0--or--later-blue" alt="GPL-2.0-or-later"></a>
  <img src="https://img.shields.io/badge/crafted%20by-Berkan%20%C3%96zkan-8b5cf6" alt="Crafted by Berkan Özkan">
</p>

<p align="center"><img src="docs/hero-v0.2-en.png" width="920" alt="rgb4all v0.2.0 Web Control Panel managing 6 multi-vendor RGB devices"><br>
<sub><code>rgb4all v0.2.0</code> running live on Windows 11 with offline <code>ola</code>, <code>motion</code>, and <code>two.js</code> preview across Logitech, NZXT, Colorful, and Corsair hardware.</sub></p>

---

## Why `rgb4all`? *(A Personal Need Project)*

`rgb4all` started as a **personal engineering project** created and branded by **Berkan Özkan** ([berkanozkan@ymail.com](mailto:berkanozkan@ymail.com)) to solve an everyday desktop problem: lighting up a PC with components from four different brands required installing **Logitech G HUB**, **Corsair iCUE 5**, **NZXT CAM**, and **Colorful iGameCenter** simultaneously — burning **1.5 to 2.5 GB of RAM** and keeping more than a dozen background services alive 24/7 just to hold a static color.

`rgb4all` replaces all of them with **one `2.89 MB` native Rust executable** (`rgb4all.exe`) that talks directly to hardware buses, idles at **`4.85 MB` Working Set RAM** and **`0.0%` CPU**, sits quietly in the Windows System Tray, and serves an instant bilingual (**EN / TR**) control panel on demand (`0 MB` UI RAM when the browser tab is closed).

---

## Vision: From Desk to Whole Home

My long-term goal with **`rgb4all`** is to keep multi-brand RGB hardware on **desktop and laptop PCs** working in harmony using the **lowest possible system resources** — zero bloatware, zero telemetry.

Beyond the PC itself, the vision extends to the **entire room and home via Home Assistant**: connecting PC peripherals, cases, and smart-home lighting ecosystems such as **Nanoleaf**, **Philips Hue**, **Govee**, and more into one simple, effortless, automated lighting experience.

---

## What you can do (`v0.2.0`)

- **One panel for multiple brands** — Control keyboard, mouse, AIO cooler, motherboard/case ARGB fans, GPU, and DDR5 memory simultaneously or individually, with brand filter pills and per-device brightness sliders.
- **Offline glassmorphism UI (`ola` + `motion` + `two.js`)** — Live interactive PC rig preview canvas, 60 FPS smoothed RGB/brightness transitions, and fluid UI animations bundled locally with zero CDN calls.
- **Process History (Last 5)** — Compact timestamped activity feed directly below Connected Hardware (bilingual EN/TR).
- **Opt-in Smart Automation (Default: OFF)** — Main-page checkboxes for **Process Auto-Switch** (`DCS.exe`, `FlightSimulator.exe`, `FlightSimulator2024.exe`, `vlc.exe`), **Global Hotkeys** (`Ctrl+Alt+Shift+0..4`), and **Lock/Sleep (`Win+L`) Auto-Blackout**, persisted in `state.json` with zero extra threads/CPU when disabled.
- **Force Refresh, Conflict Detection & Profiles** — One-click hardware re-scan (`POST /api/devices/refresh`), running vendor RGB conflict warning badge (`G HUB`, `iCUE`, `CAM`, `iGameCenter`, etc.), custom scenario creation/deletion, and JSON `Export`/`Import`.
- **Optional LAN / API Token** — Set `lan_enabled = false` for loopback-only binding or `api_token` in `config.toml` to require Bearer/`X-API-Token` auth on `/api/*` and `/ws`.
- **Zero-RAM on-demand UI** — Left-click the custom `rgb4all` tray icon to open `http://127.0.0.1:7878` in your default browser; close the tab and UI memory drops back to zero.
- **Bilingual interface (`EN | TR`)** — Persistent English and Turkish toggle (`/?lang=en`, `/?lang=tr`) with zero page reload.
- **Wireless battery & wake smartness** — Never spams RF packets while wireless peripherals sleep. Passively listens for HID++ `0x1D4B` wake events and restores your color within ~50 ms of touching the keyboard or mouse.
- **Built-in effects & thermal reactivity** — `Static`, `Breathing`, `Rainbow`, `Wave`, `Off` (*Blackout*), and `TempReactive` (smooth CPU/GPU temperature gradient powered by LibreHardwareMonitor `:8085`).
- **Home Assistant & Deskpanel ready** — Full JSON REST API and `/ws` WebSocket push out of the box (includes [ha-integration-example.yaml](ha-integration-example.yaml)).

---

## Resource Footprint & Zero-Leak Benchmark

Measured live on Windows 11 Pro x64 driving all 6 physical RGB controllers simultaneously:

| Metric | 4 Vendor RGB Suites *(Combined)* | `rgb4all v0.1` *(Native Rust)* |
| :--- | :--- | :--- |
| **Background Processes / Services** | 15+ processes & kernel services | **1 silent `.exe`** (`windows_subsystem`) |
| **Disk / Binary Size** | ~3.5+ GB installed | **`2.89 MB`** single standalone binary |
| **Settled Idle RAM (Working Set)** | ~1.5 – 2.5 GB | **`4.85 MB`** *(Private: `6.45 MB`)* |
| **Warmed Peak RAM (HTTP + WS + 20 FPS)** | ~1.8 – 2.8 GB | **`17.34 MB`** Working Set |
| **Idle CPU Usage (Static / Off)** | 1.5% – 6.0% continuous | **`0.0%`** (`tokio::Notify` zero-spin sleep) |
| **75-Cycle Stress & Handle Leak Test** | — | **`238 → 238` handles (`Δ = 0`, zero leak)** |

<sub>*Note: The vendor footprint above reflects 4 RGB suites combined; adding a 5th or 6th vendor app increases RAM usage and background service overhead even further.*</sub>

---

## Supported Brands & Reference Test System (`v0.1`)

> [!IMPORTANT]
> **`v0.1` Hardware Scope:** `rgb4all v0.1` currently supports **Intel, NVIDIA, Logitech, NZXT, Colorful, and Corsair** devices (verified on the reference workstation below), with plans to add broader multi-brand and model support alongside a redesigned native UI in upcoming releases (`v0.2+`).

### Tested Reference Workstation
- **CPU:** Intel Core i9-14900KF
- **Motherboard:** Colorful BATTLE-AX Z790M-PLUS D5
- **GPU:** Colorful iGame GeForce RTX 4080 (16 GB)
- **Memory:** 64 GB (2×32 GB) Corsair Vengeance RGB DDR5-6400 (`CMH64GX5M2Y6400C32`)
- **Liquid Cooler:** NZXT Kraken Elite V2
- **Keyboard & Mouse:** Logitech G915 TKL Lightspeed & Logitech G903 Lightspeed
- **OS:** Windows 11 Pro x64

### `v0.1` Supported RGB Controllers

| Brand | Model | Bus / Wire Protocol | Identifier | Capabilities |
| :--- | :--- | :--- | :--- | :--- |
| **Logitech** | **G915 TKL** *(Lightspeed & Wired)* | USB HID++ 2.0 (`UP=0xFF00 U=0x0002`, 20B) | `046D:C545`, `046D:C343` | Auto `0x8100` Host-Mode unlock, `0x8040` dimmer wake, `0x4522` + `0x8071` dual-zone, passive `0x1D4B` wake restore |
| **Logitech** | **G903 Lightspeed** *(Wireless & Wired)* | USB HID++ 2.0 (`0x8070` / `0x8071`, 20B) | `046D:C539`, `046D:C086` | Zero-RF sleep preservation, passive wake restore, preserves onboard DPI/buttons |
| **NZXT** | **Kraken Elite V2** | USB HID (`2024+` 512B Direct `0x26 0x14`) | `1E71:3012` | Direct GRB control across pump ring & fan channels |
| **Colorful** | **BATTLE-AX Z790M-PLUS D5** *( Onboard & Case ARGB )* | USB HID (`UP=0xFF01`, `0x88` Windowed + `0xFF` Commit) | `2F4C:1000` | 140-LED direct ARGB streaming with 150 ms MCU watchdog keepalive |
| **Colorful** | **iGame GeForce RTX 4080** | NVIDIA NVAPI I2C (`NvAPI_I2CWriteEx`) | PCI Subsys `*7377`, I2C `0x61` | 11-byte CRC V1 protocol, strictly gated by Colorful PCI Subsys Vendor `0x7377` |
| **Corsair** | **Vengeance RGB DDR5** | Intel I801 SMBus via signed `PawnIO` | SMBus `0x18..0x1F` / `0x58..0x5F` | Regs `0x43`/`0x44` verification, CRC-8 32B block write (`0x31`) + `0x90/0xA0` word fallback |
| **AMD** | **AM4 / AM5 SMBus DRAM** *(Protocol Ready)* | AMD PIIX4 SMBus via signed `PawnIO` (`SmbusPIIX4.bin`) | SMBus `0x58..0x5F` (DDR4) / `0x18..0x1F` (DDR5) | Dynamic module search, CRC-8 32B block write + `0x90/0xA0` fallback (`safe_mode = true` default) |
| **MSI** | **Mystic Light Motherboards** *(Protocol Ready)* | USB HID (`Report ID 0x52`, 64B / 185B) | `1462:*` | Multi-zone steady/off control without flash writes (`save_data = 0x00`) |
| **Razer** | **Chroma Peripherals** *(Protocol Ready)* | USB HID (90B / 91B Win Feature Report + XOR CRC) | `1532:*` | Extended Matrix (`0x0F/0x02`) & Standard LED (`0x03/0x03`) without flash writes |
| **SteelSeries** | **Apex / Rival / Aerox / Arctis** *(Protocol Ready)* | USB HID (64B Output / Feature Report) | `1038:*` | Basic static/off color control for keyboards, mice, and headsets |

---

## Architecture & Tech Stack

```mermaid
flowchart TD
    subgraph UI["Clients & Automation"]
        Web["Embedded Bilingual Web UI (http://127.0.0.1:7878)"]
        Tray["Windows System Tray (tray.rs)"]
        HA["Home Assistant / Deskpanel (REST & WebSocket)"]
        LHM["LibreHardwareMonitor JSON (:8085)"]
    end

    subgraph Core["rgb4all v0.2.0 Core (Rust)"]
        Axum["Axum HTTP & WS Server (server.rs)"]
        Engine["RgbEngine (0% Idle Notify / History / Keepalive)"]
        Auto["AutomationManager (Default OFF, 0 Threads)"]
        Cfg["config.toml & atomic state.json"]
        Diag["CLI diag --export (zero-PII JSON)"]
    end

    subgraph Drivers["Native Hardware Drivers"]
        Logi["driver-logitech (Dynamic HID++ 2.0)"]
        Nzxt["driver-nzxt (Direct2024Plus + Hue2)"]
        Color["driver-colorful (2F4C:* HID + NVAPI I2C)"]
        Cors["driver-corsair (DDR4/DDR5 SMBus CRC-8)"]
        Amd["driver-amd (PIIX4 AM4/AM5 SMBus)"]
        Msi["driver-msi (1462:* 64/185B HID)"]
        Razer["driver-razer (1532:* 90B CRC HID)"]
        Steel["driver-steelseries (1038:* 64B HID)"]
        Hid["rgb-hid (Win32 Overlapped HID)"]
    end

    subgraph Buses["Windows Kernel & Driver Buses"]
        WinHid["hid.dll / setupapi.dll"]
        NvDll["nvapi64.dll (NVIDIA Driver)"]
        PawnDll["PawnIOLib.dll + SmbusI801.bin (Signed PawnIO)"]
    end

    Web <-->|"REST + /ws"| Axum
    HA <-->|"POST /api/*"| Axum
    Tray -->|"Arc<RgbEngine>"| Engine
    Axum <--> Engine
    Cfg <--> Engine
    LHM -.->|"CPU / GPU °C"| Engine

    Engine --> Logi & Nzxt & Color & Cors & Amd & Msi & Razer & Steel
    Logi & Nzxt & Color & Msi & Razer & Steel --> Hid --> WinHid
    Color --> NvDll
    Cors & Amd --> PawnDll
```

| Crate | Version | License | Purpose |
| :--- | :--- | :--- | :--- |
| `tokio` | `1.x` | MIT | Async runtime, timers, and zero-CPU `Notify` idle loop |
| `axum` | `0.7` | MIT | Embedded HTTP server, REST API, and `/ws` WebSocket push |
| `windows-sys` | `0.59` | MIT / Apache-2.0 | Direct Win32 FFI (`SetupDi*`, `HidD_*`, overlapped I/O, `CreateMutexW` single-instance lock, `ShellExecuteW`) |
| `tray-icon` | `0.19` | MIT / Apache-2.0 | Native Windows System Tray icon & dynamic profile menu |
| `libloading` | `0.8` | ISC | Runtime dynamic loading of `nvapi64.dll` and `PawnIOLib.dll` |
| `serde` / `serde_json` / `toml` | `1.x` / `0.8` | MIT / Apache-2.0 | `config.toml` profiles, atomic `state.json` persistence, `diag --export`, and JSON API |
| `reqwest` | `0.12` | MIT / Apache-2.0 | Optional temperature polling from LibreHardwareMonitor (`:8085`) |
| `tracing` / `tracing-subscriber` | `0.1` / `0.3` | MIT | Structured logging to `rgb4all.log` with `5 MB` rotation (`rgb4all.log.old`) |

---

## Quick Start

### 1. Run from Release Archive
1. Download the latest `rgb4all-v0.1.x-windows-x86_64.zip` from [**Releases**](../../releases), extract it, and copy `config.example.toml` to `config.toml` if you want custom settings.
2. *(Optional — Corsair DDR5 SMBus only)* Install the signed [**PawnIO**](https://pawnio.eu) driver, place the official `SmbusI801.bin` module next to `rgb4all.exe` (or in `C:\Program Files\PawnIO\`), set `safe_mode = false` under `[drivers.corsair]`, and run `rgb4all.exe` as Administrator.
3. Launch `rgb4all.exe` — it runs silently in the background and adds the **rgb4all** icon to your Windows System Tray. Left-click the tray icon to open `http://127.0.0.1:7878`.

> [!NOTE]
> **Windows SmartScreen Notice (Unsigned Binary):** Releases are currently unsigned while building community visibility to reapply for SignPath Foundation code signing (see [Issues](https://github.com/Ohannesburger/rgb4all/issues)). All releases are compiled publicly via GitHub Actions with `SHA256SUMS.txt` and build provenance attestations. Verify with `Get-FileHash .\rgb4all.exe -Algorithm SHA256`, then click **More info → Run anyway** (or run `Unblock-File .\rgb4all.exe`).

### 2. Build from Source
```powershell
cargo build --release

.\target\release\rgb4all.exe scan --probe     # Enumerate HID buses & probe RGB controllers
.\target\release\rgb4all.exe serve            # Silent background daemon + Tray + Web UI (:7878)
.\target\release\rgb4all.exe serve --no-tray  # Headless daemon mode
.\target\release\rgb4all.exe --version        # Print version & author signature
```

### REST & WebSocket API (`:7878`)
- `GET /` (`?lang=en` | `?lang=tr`) — Embedded bilingual Web Control Panel (zero-CDN `/vendor/*`)
- `GET /api/status` — Version, master power, active profile, LHM temps, devices, last 5 `history` entries, `conflicts`, automation flags, LAN/auth flags
- `GET /api/devices` — Discovered RGB controllers & zones
- `POST /api/devices/refresh` — Force re-scan all drivers while preserving device states & re-checking conflicts
- `POST /api/automation` — `{"process_auto_switch_enabled": false, "global_hotkeys_enabled": false, "lock_screen_blackout_enabled": false, "language": "en"}`
- `POST /api/power` — `{"on": true}` or `{"on": false}`
- `POST /api/all/color` — `{"r": 238, "g": 255, "b": 0, "brightness": 100}`
- `POST /api/all/effect` — `{"effect": {"type": "Rainbow", "speed": 1.0}, "brightness": 100}`
- `POST /api/devices/:id/state` — Per-device effect, brightness, and enable toggle
- `GET /api/profiles` / `POST /api/profiles` / `DELETE /api/profiles/:name` / `POST /api/profiles/:name/apply`
- `GET /api/profiles/export` / `POST /api/profiles/import` — Backup & restore profiles as JSON
- `GET /ws` — Real-time WebSocket state synchronization

---

## Roadmap (`v0.1.x` → `v0.5.0`)

- **`v0.1.0` *(Initial)*:** Core daemon, 4 brands (Logitech, NZXT, Colorful, Corsair), embedded Web UI (`:7878`), System Tray, REST/WS API, LHM `TempReactive`.
- **`v0.1.1` *(Minor)*:** Atomic `state.json` persistence, dynamic `PawnIO` lookup, anonymized HA template.
- **`v0.1.2` *(Minor)*:** G915 TKL Rainbow fix, Tray Exit fix, 3 sample scenarios, GitHub icon (`Ohannesburger`), passive **Update Checker**, **Single Instance** lock, and `5 MB` **log rotation**.
- **`v0.1.3` *(Minor)*:** Universal discovery for existing 4 brands and anonymized **`rgb4all diag --export`** JSON report.
- **`v0.1.4` *(Minor)*:** **AMD** AM4/AM5 SMBus (`SmbusPIIX4.bin`) and **MSI Mystic Light** (`VID 1462` USB HID 64/185B) drivers.
- **`v0.1.5` *(Minor)*:** **Razer Chroma** (`VID 1532` 90B HID + XOR CRC) and **SteelSeries** (`VID 1038` Apex/Rival/Arctis USB HID) drivers.
- **`v0.2.0` *(UI & Smart Automation — Current)*:** Unified glassmorphism **Web UI & `rgb4all.com`** powered by offline-bundled **`ola`**, **`motion`**, and **`two.js`** (interactive live rig preview), **Process History (Last 5)**, **Force Device Refresh**, brand filters, per-device brightness, profile create/delete + JSON `Export`/`Import`, persistent `EN/TR` preference, vendor conflict warning badge, **Process Auto-Switch**, **Global Hotkeys**, and **Lock/Sleep (`Win+L`) Auto-Blackout** (all strictly **default OFF**, zero threads when off), optional **LAN / API token** auth, GitHub icon, and passive SemVer Update Checker.
- **`v0.3.0` *(Auto Setup)*:** Installer wizard, Windows startup toggle, guided PawnIO & conflicting-service check, clean uninstaller, anonymized diagnostic bundle export, and `winget` readiness (alongside SignPath Foundation signing).
- **`v0.4.0` *(Auto Updater)*:** Download latest release, verify `SHA256SUMS.txt` & signature, atomic backup/replace, and safe restart.
- **`v0.5.0` *(Native Windows UI)*:** Dedicated lightweight native Windows desktop application paired with the daemon.
- **Low Priority / Backlog:** Extended Home Assistant MQTT Auto-Discovery & HACS integration (REST + WebSocket APIs already available).

---

## Help Make `rgb4all` Universal *(Community Hardware Support)*

`rgb4all` is a solo open-source project and I don't own every RGB device on the market — **your hardware reports directly help expand support for everyone.**

1. **Scan your devices (zero personal data):** Run `.\rgb4all.exe scan --probe` or `.\rgb4all.exe diag --export` in PowerShell to generate a zero-PII `rgb4all-diag.json` report.
2. **Open a GitHub Issue:** Go to [**Issues → New Issue**](https://github.com/Ohannesburger/rgb4all/issues/new) and share your exact **brand/model**, the `scan --probe` output (VID/PID & UsagePage), and whether it is wired or wireless.
3. **Test or submit a PR:** If you're a Rust developer, feel free to open a Pull Request — even simple "works / doesn't work" test confirmations on new models are hugely helpful!

---

## Branding, License & Disclaimers

<p align="center"><img src="assets/logo-animated.gif" width="320" alt="rgb4all animated logo"></p>

- **Original Work & Branding:** `rgb4all` is conceived, written, and branded by **Berkan Özkan** ([berkanozkan@ymail.com](mailto:berkanozkan@ymail.com)). Source code is licensed under [**GPL-2.0-or-later**](LICENSE). All third-party open-source crate licenses and acknowledgements are documented in [**THIRD_PARTY_NOTICES.md**](THIRD_PARTY_NOTICES.md); apart from those licensed third-party components, the `rgb4all` brand, original code, and custom artwork are copyright **© 2026 Berkan Özkan**.
- **Hardware & SMBus/I2C Disclaimer (NO WARRANTY):** `rgb4all` interacts directly with low-level USB HID, GPU I2C, and motherboard SMBus registers and is provided **"AS IS" without warranty of any kind**. SMBus writes default to `safe_mode = true` in `config.example.toml`.
- **Dynamic Drivers & Trademarks:** `PawnIO` (`LGPL-2.1-or-later`) and `nvapi64.dll` are loaded dynamically from the host OS and are not redistributed in release archives. *Logitech, NZXT, Colorful, iGame, Corsair, Vengeance, NVIDIA,* and *Windows* are trademarks of their respective owners, cited solely for compatibility identification.
