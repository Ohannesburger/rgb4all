# Changelog

## [v0.8.6-beta.7] - 2027-01-02

### MX Master 3S Auto-Arming of Diverted Shortcuts & Thumbwheel After Wake/Refresh
- **Logitech Wake & Device Refresh Re-Arm (`driver-logitech`, `server.rs`):** Fixed `init_features` on non-RGB peripherals (`MX Master 3S`) so `0x1D4B` wireless status notifications and `features_probed` are properly initialized, added `needs_divert_arm` in `poll_idle` to automatically arm `desired_diverts` / `desired_thumbwheel` as soon as a sleeping peripheral wakes up, and re-ran `actions.apply_saved_to_devices` after `replace_devices` in `post_refresh_devices` and `post_drivers_smbus`.

## [v0.8.6-beta.6] - 2027-01-02

### Animated Loop Anti-Freeze, SMBus/NVAPI Throttling & MX Master 3S Controls/Shortcuts Fix
- **Zero-Starvation Animated RGB Loop (`engine.rs`, `driver-corsair`, `driver-colorful`):** Moved `tick_animated_frame` into `tokio::task::spawn_blocking` with a guaranteed `10 ms` unlocked breathing window between slow frames, and throttled animated SMBus (`CorsairDdr5Device`) and NVAPI I2C (`ColorfulGpuDevice`) writes to `80 ms` (`~12.5 Hz`, `set_color_immediate` still bypasses) so animated effects (`Rainbow`, `Breathing`, etc.) never freeze the UI or starve button/shortcut polling or cause multi-device sync drift.
- **MX Master 3S Controls & Diverted Shortcuts Persistence (`driver-logitech`, `DeviceDetailPage.tsx`):** Persisted `desired_diverts` and `desired_thumbwheel` on `LogitechDevice` before HID++ transmission (setting `pending_wakeup_restore = true` if asleep at startup so `poll_idle` re-arms shortcuts on wake), allowed `get_mouse_tuning_internal` to wake/probe when `cached_tuning` is empty, and auto-triggered `loadTuning(true)` when opening the `Controls & Pointer` tab.

## [v0.8.6-beta.5] - 2027-01-02

### Deep Home Assistant Sync, RAM SMBus Activation & Logitech Wireless Reliability
- **End-to-End Home Assistant & MQTT Sync (`plugin-ha`, `plugins.rs`, `HomePage.tsx`, `RgbPage.tsx`):**
  - Eliminated hollow UI controls in `HomePage.tsx`: wired `Sync Room Lights` to `snapshot.config.sync_lights_enabled`, persisted `mqtt_enabled` and `ha_url`/`mqtt_user` hydration, migrated `localStorage` rules into real backend `profile_rules` (with entity `<datalist>` and optional color), added live 8s HA state refresh, inline entity color picker, Ambilight `TV Video` restore action, and `last_error` banner.
  - Added `hs_color` → `rgb_color` fallback, `supports_brightness`/`supports_transition` capability flags, self-published `rgb4all` entity filtering, and sibling `switch.*_screen_state` (`TV Screen Off`) detection in `parse_ha_states`.
  - Unified `control_single_ha_entity` across PC Sync, Direct Card Control, RGB Groups, and Profile Rules so Philips Ambilight (`Mode: manual` + `hs_color`, no `transition`), Matter `hs` lights, and `onoff`-only lights never receive invalid payloads.
  - Fixed MQTT `rgb/set` brightness-only commands (`SetRgbBrightness`), real-time `EngineEvent` state publishing with `"color_mode": "rgb"`, and `RgbPage.tsx` `ha_entity_ids` group support.
- **RAM RGB SMBus Control (`engine.rs`, `server.rs`, `main.rs`, `DeviceDetailPage.tsx`, `SettingsPage.tsx`, `RgbPage.tsx`):** Added `POST /api/drivers/smbus` runtime toggle (`corsair_safe_mode` / `amd_safe_mode`) with atomic `config.toml` persistence + live device re-discovery, `SAFE MODE` badge on RAM cards, and one-click **"Enable RAM RGB Writes"** in `DeviceDetailPage.tsx` & `SettingsPage.tsx`.
- **Logitech G915 TKL & G903 Lightspeed Reliability (`driver-logitech`):** Bypassed `last_wake_fail` cooldown on explicit `allow_wake` actions, added mouse wake retry + `0x8100` Onboard Memory → Host Mode unlock on mice, stopped swallowing `send_mouse_static` HID++ errors with 1x immediate retry, prevented 2.7s mutex stall on sleeping mice in `init_features`, and used `set_color_immediate` in `poll_idle` wakeup restore.
- **Colorful GPU I2C Recovery (`driver-colorful`):** Cleared `cached_port` on NVAPI I2C write failure to automatically re-probe ports after GPU sleep/driver reset.

## [v0.8.6-beta.4] - 2027-01-02

### Live Home Assistant RGB Sync (Govee & Philips Ambilight) & Logitech Power-Off Fix
- **Live Animated HA RGB Sync (`plugins.rs`, `plugin-ha/src/rest.rs`):** Fixed `pick_sync_rgb()` skipping non-RGB (`zones: []`) and `0x8071` offloaded devices (like `logitech-g903` frozen at `t=0`) so HA follows actively animating RGB devices (`Rainbow`, `Breathing`, `ScreenAmbience`, etc.) via a `500 ms` delta-filtered stream (`transition: 0.4s`), pushes immediately when Sync is toggled ON, sends Philips Ambilight `Mode: manual` only on initial entry/power-on, and logs HA service errors via `tracing::warn!`.
- **Logitech Power-Off Fix (`driver-logitech`):** Updated `LogitechDevice::set_off` to call `self.set_color_immediate(RgbColor::BLACK)` directly without clearing `last_offloaded` prematurely, ensuring hardware-offloaded or idle wireless Logitech devices properly exit offload and turn LEDs off on Master Power Off.

## [v0.8.6-beta.3] - 2027-01-02

### Audio Crash Fix, Gesture Deadzone & Quick-Click Guard, Smooth Inputs/Sliders, `unslop-dashboard` UI Audit & Helper Credits
- **Windows Audio Format Crash Fix (`win_os.rs`):** Fixed `IPolicyConfig::SetDeviceFormat` COM vtable slot (`11` → `6`) and mix-format pairing (`GetMixFormat` slot `3`) so changing Windows output/input audio format applies cleanly without crashing the daemon.
- **Gesture Deadzone & Quick-Click Guard (`actions.rs`, `DeviceDetailPage.tsx`):** Raised default gesture deadzone (`50` → `180`, range `10..1200`) with a dedicated slider + numeric input, and added a `<180 ms` quick-click guard so fast Middle Click presses never misfire directional gestures.
- **Smooth Numeric Inputs & Sliders (`NumericDraftInput.tsx`, `theme.css`, `FanPage.tsx`, `BatteryPage.tsx`, `DeviceDetailPage.tsx`):** Enabled `user-select: text` on inputs/selects/textareas, replaced eager-clamping number inputs with `NumericDraftInput` (free typing, `Enter`/`Blur` commit, smooth `ArrowUp`/`ArrowDown`), and deferred slider HTTP writes to `onPointerUp`/`onKeyUp`.
- **UI Clarity & `unslop-dashboard` Audit (`SettingsPage.tsx`, `BatteryPage.tsx`, `theme.css`, `style.css`, `crates/rgb-ui/src/theme.rs`):** Added bordered cards around Settings & Battery toggle rows, added Hardware Offload multi-device sync/latency disclaimer (Modern & Classic UI), and applied `unslop-dashboard` contrast (`>= 5.2:1`), calm borders, and shadow/spacing refinements across Modern, Classic, and Embedded Web UI.
- **Dependencies & Docs (`Cargo.lock`, `.github/workflows/`, `README.md`, `docs/README.tr.md`):** Merged Dependabot updates (`tokio 1.55.1`, GitHub Actions `setup-node v7` / `pnpm v6` / `install-action` / `action-gh-release`) and documented all active helper Git repositories in both READMEs.

## [v0.8.6-beta.2] - 2027-01-02

### Controls & Pointer Consolidation, Scroll/Thumbwheel Sensitivity, Gesture Mouse Clicks, Page Nav & Live Windows Audio Output/Input Settings
- **Unified Mouse Controls & Pointer (`DeviceDetailPage.tsx`):** Merged `Buttons` and `Pointer` into a single `Controls & Pointer` tab for mice, and deduplicated `Standard Action` vs `Gesture (rawXY)` editing with a clean mode switcher.
- **Mouse Clicks & Page Back/Forward (`actions.rs`, `win_os.rs`, `DeviceDetailPage.tsx`):** Added `Left/Right/Middle/Back/Forward` mouse click presets (available in Gesture Click & slots) via Win32 `SendInput`, plus `Page Back (Alt+←)` and `Page Forward (Alt+→)` browser/Explorer navigation presets.
- **Scroll Wheel & Thumbwheel Sensitivity (`win_os.rs`, `server.rs`, `actions.rs`, `DeviceDetailPage.tsx`):** Added Windows `Scroll Wheel Sensitivity` slider (`SPI_SETWHEELSCROLLLINES`, 1–20 lines), exposed `Thumbwheel Sensitivity` slider across all active modes (`Volume`, `TabSwitch`, `Zoom`, `Custom`), and doubled `Thumbwheel Volume` step responsiveness.
- **USB Receivers Placement (`BatteryPage.tsx`, `DevicesPage.tsx`):** Filtered USB receivers/dongles out of the Battery page and placed them in a collapsible `USB Receivers & Dongles` section under Hardware → Peripherals.
- **Windows Output & Input Audio Settings (`win_os.rs`, `server.rs`, `DeviceDetailPage.tsx`):** Added live default device selection, Windows audio format switching (`IPolicyConfig::SetDeviceFormat`), output **Test** chime (`PlaySoundW`), and Output/Input volume controls.

## [v0.8.6-beta.1] - 2027-01-02

### Security & Performance Audit, Wireless Battery Fix, Zero-Flash Startup, Universal `0x1B04` Gesture & `0x2150` Thumbwheel, Unified Settings Card
- **Security & Performance Audit (`server.rs`, `updater.rs`, `pawnio.rs`, `plugins.rs`):** Added strict Origin/Host guard middleware, constant-time API token verification, PawnIO & fan-loop optimizations, and zero idle CPU overhead.
- **Universal Hardware Compatibility (`devices_catalog.json`, `catalog.rs`, `driver-logitech`, `driver-*`):** Expanded `devices_catalog.json` to 44 entries across 7 categories (`aio`, `case`, `headset`, `keyboard`, `mouse`, `ram`, `rgb_kit`) and added Logitech MX Master / MX Anywhere BLE PIDs (`0xB012`, `0xB019`, `0xB01A`, `0xB037`).
- **Universal MX Master Gesture (`0x1B04` `rawXY`) & Left Thumbwheel (`0x2150`):** Added model-agnostic `rawXY` capability discovery (`0x0100`), Hold + Move (`Click`/`Up`/`Down`/`Left`/`Right`) gesture state machine, conditional `rawXY` divert + wake-up restore, `0x2150` Thumbwheel (`Native` horizontal scroll default + `TabSwitch`, `Zoom`, `Volume`, `Custom`, `Invert`), Win32 `SendInput` mouse wheel (`win_os.rs`), and active `Detect Controls` (`?force=1`) probing.
- **Zero-Flash Window Startup Position (`tauri.conf.json`, `rgb-ui-tauri`, `rgb-ui`):** Restored saved monitor window bounds while hidden (`visible: false`) before showing the window, eliminating primary-monitor startup flash.
- **Wireless Battery Drain Fix (`driver-logitech`, `plugin-battery`, `engine.rs`):** Preserved wireless sleep across background battery/tuning polls (`MIN_WIRELESS_BATTERY_POLL_SECS = 900`, `allow_wake = false`), skipped SW frames for sleeping wireless devices, and restored offload RGB + diverted controls on wake.
- **Settings UI Consolidation (`SettingsPage.tsx`):** Merged Service, Startup, Updates, and Diagnostics & Report into a single unified card.

## [0.8.5] - 2027-01-01

### Steam-Style Hardware Report (v3), Blue VO!CE & Onboard EQ, 24-Command Button Tray, Collapsible Headset UI & Fluid HeroUI Polish
- **Steam Survey-Style `User Hardware Report` (Schema v3, Zero-PII) (`rgb-core`, `rgb-daemon`):** Upgraded `collect_extended_system_report()` and `build_diag_report()` with `computer_security` (Form Factor, Touch, Secure Boot, TPM 2.0, NTFS), `cpu_features` (Vendor, Family/Model/Stepping, cores/threads, x86 ISA flags `SSE2..AVX512/AES/SHA/BMI/FMA`), `display_and_gpu` (`VendorID`/`DeviceID`/`Revision`, driver date, monitor count, primary & virtual desktop resolution, refresh rate Hz, display size), `audio_devices`, `storage_summary`, and `ui_locale`. Zero PII — omits MAC/disk serial hashes and user paths.
- **Logitech `0x8300` Onboard EQ & Pro Blue VO!CE / Headphone Audio (`driver-logitech`, `rgb-core`, `DeviceDetailPage.tsx`):** Fixed HID++ `0x8300` EQ read (`fn 0x20`) and write (`fn 0x30`, slot `0x02` RAM+EEPROM with live `0x00` fallback); switched Blue VO!CE Low/High to `LSC`/`HSC` with auto anti-clipping `Preamp`; added customizable Headphone Playback EQ presets, Surround Width slider (`+-` Equalizer APO syntax), native shared-mode WAV **Mic Test + Download Sample**, and 4 collapsible Headset Audio Inspector cards with clickable Headset SVG zones.
- **24-Command Button Inspector Tray & G-Shift Layer 2 (`DeviceDetailPage.tsx`, `api.ts`):** Expanded button remapping to a full categorized 24-command tray with `Normal` / `G-Shift 2` layer switcher, Hardware Remap, Custom Shortcut Builder, and Live Macro Recorder.
- **Stamped Exports, 90s Report Timeout & Equal Settings Cards (`rgb-ui-tauri`, `SettingsPage.tsx`):** Added `_<COMPUTERNAME>_YYYY-MM-DD_HH-MM` stamping to all exports/reports/WAV samples, extended Tauri daemon timeout (`90s` for hardware reports, updates, fan tests), equal-height Software Updates & Diagnostics cards, and tighter spacing.
- **Container-Responsive Fluid Layout, Isometric Preview & NPU/NET Telemetry (`theme.css`, `RigPreviewStage.tsx`, `DevicesPage.tsx`):** Added selectable brandless **Detailed Isometric** / **Minimal Flat** Live Hardware Preview, CSS Container Queries for smooth resizing, **NPU** & **Network (`↓`/`↑`)** 5s telemetry, tray `--modern-ui` launch + 350ms debounce, hidden `rgb4allPowerWatcher`, and WebView2 media-key hardening.

## [v0.8.5-beta.4] - 2026-12-30

### Container-Responsive Fluid Layout, Equal-Height Live Preview & Pro Equalizer APO Voice Chain
- **Equal-Height Live Hardware Preview & Container-Responsive Fluid Layout (`theme.css`, `RgbPage.tsx`, `RigPreviewStage.tsx`, all 6 pages):** Replaced fixed `max-w-7xl` / `lg:` viewport-only grids with CSS Container Queries (`.page-fluid`, `.rgb-bento`, `.fluid-card-grid`) so every page and card grid dynamically adapts to window resizing and sidebar expand/collapse; locked **Live Hardware Preview** and **Master Control + Quick Profiles** to matching top/bottom edges (`flex-1`).
- **Pro Equalizer APO Microphone Voice Chain & APO-Compatible Mic Test (`types.rs`, `win_os.rs`, `server.rs`, `DeviceDetailPage.tsx`):** Added community-verified 8 broadcast/voice EQ presets with **High-Pass Filter (`75–100 Hz` rumble cut)**, **Preamp / Headroom (`-12..+6 dB`)** to prevent clipping, **AM Radio (`HP 450 Hz + LP 2600 Hz`)** bandpass filtering, one-click **Device Selector** launcher (`/api/audio/eq-apo/configurator`), error surfacing (`last_error`), and `echoCancellation/noiseSuppression/autoGainControl: false` in `Mic Test` so WebView2 routes audio through Windows Capture APOs.

## [v0.8.5-beta.3] - 2026-12-30

### WebView2 Hardening, Equalizer APO Real-Time DSP, G915 Multi-Device Color Sync & Full-Height Preview
- **WebView2 Media-Key & Browser Hardening (`rgb-ui-tauri`, `rgb-ui`, `App.tsx`):** Added `--disable-features=HardwareMediaKeyHandling` so keyboard Play/Pause/Next/Prev media keys keep working while `rgb4all` is focused; set `WEBVIEW2_USER_DATA_FOLDER` to `%LOCALAPPDATA%\rgb4all\WebView2`; disabled accidental browser context menus, `F5`/`Ctrl+R`/`Ctrl+P`/`Ctrl+F`/`Ctrl+Wheel` zoom; and added automatic fallback to Classic UI if WebView2 Runtime is absent.
- **G915 ↔ PC Case Multi-Device Color Sync (`engine.rs`, `driver-logitech`):** Disabled per-device hardware animation offload when multiple RGB devices are active so all brands follow the same software animation clock in lockstep, and forced `host_initialized = false` + immediate static write when leaving offload mode so static Quick Profiles never leave G915 out of sync.
- **Equalizer APO Real-Time DSP Bridge (`types.rs`, `win_os.rs`, `server.rs`, `DeviceDetailPage.tsx`):** Added `/api/audio/eq-apo` writing `rgb4all_eq.txt` (and auto-including in `config.txt`) for live Microphone Voice EQ (`140 / 400 / 3550 Hz` + 8 Voice Presets) and Stereo Width / Surround Mix alongside Windows Core Audio and Logitech HID++ `0x8310` Sidetone + `0x8300` Hardware EQ (`Low / Mid / High` + `Cinematic`/`MOBA` presets).
- **Full-Height Live Hardware Preview & Hover Glow (`RgbPage.tsx`, `RigPreviewStage.tsx`):** Stretched the preview card to align with Quick Profiles (`items-stretch`), enlarged the Tower Case and internal component hit targets (AIO, RAM, GPU, Fans), and added HeroUI colored hover glow + live `Inspect: <Part>` label in both **Detailed Isometric** and **Minimal Flat** modes.

## [v0.8.5-beta.2] - 2026-12-29

### Hidden PowerWatcher, Real Windows Core Audio + HID++ 0x8300 EQ & Isometric Case Geometry Fix
- **Hide `rgb4allPowerWatcher` (`plugins.rs`, `win_os.rs`):** Created the background `WM_POWERBROADCAST` watcher window with `WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` and a null title, and tightened `focus_existing_rgb4all_window()` to match only `"rgb4all"` / `"rgb4all v*"` titles so the watcher never appears in the taskbar or Alt+Tab.
- **Real Windows Core Audio + Logitech HID++ `0x8300` Equalizer (`win_os.rs`, `driver-logitech`, `server.rs`, `DeviceDetailPage.tsx`):** Added `/api/audio/system` (`ole32.dll` COM `IAudioEndpointVolume` FFI) for live System Volume, Mic Input Gain, and Mute toggles, plus Logitech HID++ `0x8300` onboard Equalizer reading/writing alongside `0x8310` Sidetone and live browser `Mic Test`. Removed unbacked simulated DSP sliders.
- **Isometric Tower Case Geometry Fix (`RigPreviewStage.tsx`):** Corrected the isometric cuboid projection on the Tower Case top/side/front panels so all faces and fans align cleanly without crossed edges.

## [v0.8.5-beta.1] - 2026-12-29

### Tray Launch Fix, Non-Blocking Fan Install, Fan Test/Custom Curve, NPU/Network Telemetry, Isometric Preview, Headset Mic & HeroUI Website
- **Tray Click / Double-Click Launch & Minimize Restore (`main.rs`, `tray.rs`, `win_os.rs`):** Added `"--modern-ui"` and `"--classic-ui"` to `wants_ui` dispatch in `main.rs` (fixing tray left-click/double-click failing to open Modern UI), added `350ms` click debounce in `tray.rs`, and added `WM_SYSCOMMAND (SC_RESTORE)` + `SW_RESTORE` for minimized frameless Tauri windows.
- **Non-Blocking Fan Plugin Install (`plugins.rs`, `FanPage.tsx`):** Moved `ensure_pawnio_modules` download out of the synchronous `POST /api/plugins/fan/install` HTTP handler into the background `spawn_fan_worker` task and added an `Installing...` loading state in `FanPage.tsx`.
- **Fan Test, `Test All` & `+ Add Custom Curve` Fixes (`api.ts`, `FanPage.tsx`):** Fixed `runFanTest` payload (`mode: "single"`), restored **`Test All`** (`mode: "global"` / `Stop Test`) next to `Show Hidden`, fixed `+ Add Custom Curve` (auto-default curve name, channel upsert, immediate curve selection), and added a curve selector dropdown in the Curve Editor header.
- **5-Second Auto-Dismiss Notices (`FanPage.tsx`, `RgbPage.tsx`, `SettingsPage.tsx`):** Automatically dismisses notification banners after 5 seconds.
- **Hardware Telemetry NPU & Network + LHM `:8085` Status (`lhm.rs`, `types.rs`, `plugins.rs`, `DevicesPage.tsx`):** Added **NPU** (`%` / `°C`, shown when present) and **Network** (`↓` / `↑` throughput) to the 5-second Hardware telemetry strip, and fixed `lhm_active` so installed-but-unexposed LHM instances show `LHM Installed (Enable Web Server :8085)` instead of silently failing.
- **Selectable Live Hardware Preview Style (`RigPreviewStage.tsx`, `SettingsPage.tsx`):** Added a new brandless **Detailed Isometric** preview (Tower Case, Headset, unbranded Mouse, Mechanical Keyboard + connector lines) as default with a **Minimal Flat** option under `Settings → Appearance & Theme → Hardware Preview Style`.
- **Headset Acoustics, Surround & Microphone Voice EQ (`DeviceDetailPage.tsx`):** Added 3-tab **Audio & Mic** controls for headsets (`Acoustics`: System/Mic/Sidetone/Bass/Treble + 5-band EQ + presets; `Surround`: Multi-channel & Super Stereo modes; `Microphone`: Gain/Master Output + 3-band Voice EQ `140 Hz / 400 Hz / 3550 Hz` + presets + live browser `Mic Test` recorder).
- **HeroUI Website Redesign & Universal Driver Docs (`site/style.css`, `site/index.html`, `README.md`, `docs/README.tr.md`):** Redesigned `rgb4all.com` with HeroUI Obsidian (`#09090B`), `#27272A` hairline borders, Porsche Miami Blue / Irish Green accents, and `Plus Jakarta Sans` + `JetBrains Mono` (zero `Inter` or blur blobs); updated README tables to reflect universal protocol-level driver support with `User Hardware Report` verification disclaimer.

## [0.8.4] - 2026-12-29

### Modern UI (HeroUI) Default, Tray/Minimize Restore, Fan RPM Curve Editor & Classic Parity
- **Modern UI (HeroUI) as Default (`rgb-core`, `rgb-ui-tauri`, `ui-web`):** Frameless Tauri v2 desktop interface (`"decorations": false`) with integrated `—` / `□` / `×` window controls, collapsed hamburger sidebar by default, Light/Dark/System modes, 8 Porsche Iconic Accent palettes (`Guards Red`, `Racing Yellow`, `Irish Green`, `Miami Blue`, `Lava Orange`, `Chalk`, `Carrara White`, `Carmine Red`), `Plus Jakarta Sans` + `JetBrains Mono` 15px typography, fluid GPU-composited transitions (`prefers-reduced-motion` honored), and `User Interface Style Selection` (`Modern UI (HeroUI)` / `Classic UI` / `Web UI (:7878)`) with `Restart to Apply`.
- **6-Tab Consolidated Navigation:** Streamlined to `RGB Studio`, `Hardware`, `Battery`, `Fans & Cooling`, `Home Assistant`, and `Settings` — merging Profiles into RGB Studio and Automation into Settings.
- **Minimize → Tray/Taskbar Double-Click Restore (`win_os.rs`, `tray.rs`):** Fixed `focus_existing_rgb4all_window()` to target the `"rgb4all"` desktop window (ignoring zero-title tray/WebView helper windows) and restore minimized frameless windows via `AllowSetForegroundWindow` + `ShowWindow(SW_RESTORE)` + `BringWindowToTop` + `SetForegroundWindow` on tray double-click.
- **Curated Quick Profiles (`rgb-core`, `RgbPage.tsx`):** Removed legacy 14 single-color profiles plus `Off` and `Sunset` from built-in default profiles (Blackout handles turning all lights off), keeping 6 top presets (`Gaming`, `Rainbow`, `Spectrum`, `Cinema`, `Work`, `Red`) + curated effects.
- **Hardware Page Live Telemetry (`DevicesPage.tsx`, `rgb-daemon`):** 5-second live polling strip for `CPU`, `GPU`, `RAM`, and `DISK` (`°C` and `%`) with `PawnIO` and `LHM` installation/activity alerts.
- **Battery Dashboard (`plugin-battery`, `BatteryPage.tsx`):** Active (Last 24h) vs collapsible Passive (`>24h` / Offline) device grouping, Windows SetupAPI Bluetooth headset battery polling, Bluetooth/BLE device deduplication (`clean_battery_display_name` / `canonical_battery_name`), and spinning refresh indicator.
- **Fans & Cooling (`FanPage.tsx`, `plugin-fan`):** Full-width (`960x250`) interactive curve editor with live `% PWM` ↔ `RPM` switching across channel cards, SVG Y-axis/point labels, and editable point cards (`°C`, `×` remove, `[-] [value] [+]`); `+ Add Custom Curve`; accurate 3-state backend status pills (`NVAPI`, `NZXT HID`, `PawnIO`, `LHM`); `.json` import/export.
- **Home Assistant (`HomePage.tsx`):** Collapsible Bridge Settings, pill-style entity toggles, auto-refresh on launch and toggle.
- **Classic UI Feature Parity (`crates/rgb-ui`):** Mirrored Hardware 5s telemetry, PawnIO/LHM alerts, `User Interface Style Selection` + `Restart to Apply`, and customizable automation pickers to Classic UI (`eframe/egui`).
- **Updater & Brand Kit:** Removed redundant Win32 progress popup (inline Settings progress bar), compact `460x300` post-update splash, and refreshed `v0.8.4` Modern UI Brand Kit visuals.

## [v0.8.4-beta.9] - 2026-12-29

### Modern UI Default, Classic UI Parity, Duplicate Title Removal & Header Alignment
- **Modern UI (`UiMode::Modern`) as Default (`rgb-core`, `rgb-ui`):** Switched `UiMode::default()` and `UiSettings::default().preferred_ui` from `Windows` to `Modern` so HeroUI launches by default while keeping `Classic UI` and `Web UI` selectable in Settings.
- **Classic UI Functional Parity (`crates/rgb-ui/src/app.rs`, `i18n.rs`):** Added the Hardware system telemetry strip (`CPU`/`GPU`/`RAM`/`DISK` + `PawnIO`/`LHM` alerts), **User Interface Style Selection** + **Restart to Apply**, updated PawnIO admin label, and updated hardware hub subtitle to Classic UI.
- **Removed Duplicate Page Titles (`SettingsPage`, `HomePage`, `FanPage`, `BatteryPage`):** Removed redundant `<h1>` titles from page interiors since the active page name is already shown in the top bar and sidebar.
- **TopBar Page Title Alignment (`TopBar.tsx`):** Matched the open-sidebar TopBar brand width (`240px`) and `pl-5` padding so the top bar page title aligns vertically with the main content cards below.

## [v0.8.4-beta.8] - 2026-12-29

### Unified Full-Width TopBar, Fluid Animations, Cleaner Profiles & Accurate Fan Backend Status
- **Unified Full-Width Frameless TopBar & Fluid Transitions (`App.tsx`, `TopBar.tsx`, `theme.css`):** Moved `TopBar` to span `100%` width above the collapsible sidebar so branding (`44x44` logo + `rgb4all` + `Service Active`) stays anchored top-left with zero duplication or layout clash in both open and collapsed states. Added GPU-composited transitions (`220ms` sidebar slide/width, `160ms` page enter, `180ms` topbar nav strip, `120ms` tactile button press, spring pill toggle, honoring `prefers-reduced-motion`).
- **Removed Separate Update Progress Popup (`crates/rgb-daemon/src/updater.rs`):** Disabled the standalone Win32 `UpdateProgressWindow` popup so update progress stays cleanly inside **Settings → Updates**.
- **Cleaned Default Profiles (`crates/rgb-core/src/types.rs`, `RgbPage.tsx`):** Removed the 14 single-color built-in presets (`Tam Kırmızı`, `Tam Beyaz`, `Cyan`, `Full Green`, `Full Blue`, `Purple`, `Orange`, `Yellow`, `Magenta`, `Turquoise`, `Emerald`, `Gold`, `Crimson`, `Sakura Pink`, `Warm White`) so Quick Profiles remains uncluttered.
- **Accurate Fan Backend Status Pills (`FanPage.tsx`):** `NVAPI`, `NZXT HID`, `PawnIO`, and `LHM` badges now reflect `Active`, `Installed`, or `Not Installed` (`Idle` for NZXT HID) using live `probeSetupStatus()` + `/api/telemetry`.
- **Settings Polish (`SettingsPage.tsx`, `i18n.ts`):** Moved **User Interface Style Selection** (+ **Restart to Apply**) into **Appearance & Theme** directly below **System Tray Icon**, and updated the app subtitle to **Unified Multi-Vendor Hardware Hub — RGB, Fan & Pump Control, Wireless Battery & Home Assistant**.

## [v0.8.4-beta.7] - 2026-12-29

### Frameless Window, Larger Typography, Hardware 5s Telemetry, Editable Fan Curves & UI Switcher
- **Frameless HeroUI Title Bar (`tauri.conf.json`, `rgb-ui-tauri`, `TopBar.tsx`):** Enabled `"decorations": false` and embedded native `—` / `□` / `×` window controls + drag-to-move directly inside the HeroUI top bar; removed duplicate branding when the sidebar is open, sized the collapsed logo to `44x44px` matching the hamburger button, and removed the top-right/sidebar `EN`/`TR` switcher (language selection lives in Settings).
- **Readable Typography (`theme.css`):** Increased global base font size from `13px` to `15px`.
- **RGB Studio & Hardware Telemetry (`RgbPage.tsx`, `DevicesPage.tsx`, `rgb-core`, `rgb-daemon`):** Moved `Apply to All` (`Tümüne Uygula`) into the Master Control header next to `Blackout`; moved system telemetry out of RGB Studio to the top of **Hardware** with 5-second live polling for **CPU, GPU, RAM, and DISK** (`°C` and `%`) plus `PawnIO: Not Installed` and `LHM: Not Installed` alerts.
- **Fans & Cooling (`FanPage.tsx`):** Stretched the SVG thermal curve full-width (`960x250`) to eliminate empty side margins; added **`+ Add Custom Curve`** next to presets; added per-point delete (`×`) buttons and `[-] [editable number] [+]` inputs for both `°C` and `%`.
- **Settings (`SettingsPage.tsx`, `i18n.ts`):** Renamed `Default Tray Interface` to **`User Interface Style Selection`** with a **`Restart to Apply`** button (`restart_ui` IPC) when selecting a different UI mode, and updated the admin label to **`Always Run as Administrator (Required for PawnIO)`**.

## [v0.8.4-beta.6] - 2026-12-29

### HeroUI Modern UI, 6-Tab Consolidation, Compact Update Splash & ThinkPad Battery Dedup
- **HeroUI Modern UI (`ui-web/`):** Rebuilt `ui-web` with the HeroUI design system, 8 Porsche Iconic Accent Palettes (`Guards Red`, `Racing Yellow`, `Irish Green`, `Miami Blue`, `Lava Orange`, `Chalk`, `Carrara White`, `Carmine Red`), `Plus Jakarta Sans` + `JetBrains Mono` typography, `>=44px` interactive targets, WCAG AA contrast, and `prefers-reduced-motion` support (zero `Inter`, zero `backdrop-filter`).
- **6-Tab Navigation & Collapsed Topbar Fit (`TopBar.tsx`, `App.tsx`, `crates/rgb-ui/src/app.rs`):** Consolidated `Profiles` into **RGB Studio** and `Automation` into **Settings**; renamed `Power & Battery` to **Battery** (`Pil`); moved `Service Active` directly underneath the `rgb4all` brand mark when collapsed so all 6 tabs fit cleanly on one row; kept **Master `Power: ON/OFF`** strictly inside **RGB Studio**, and **Theme Selector + `OpenRGB SDK Server`** strictly inside **Settings**.
- **Page Upgrades (`ui-web/src/pages/`):**
  - **RGB Studio:** Vertical **Live Hardware Preview** (PC Case → Headset + Mouse → Keyboard), 6 standard presets (`Gaming`, `Rainbow`, `Spectrum`, `Cinema`, `Work`, `Red`), `+ Group` / `Export` / `Import` / `Import External`, all 15 effects (`Police`, `TempReactive`), Process History (`N/5`).
  - **Hardware:** Single-row Category + Brand + `Force Refresh` filter bar; removed battery badges (battery lives solely in **Battery**); full pointer/buttons/audio inspector.
  - **Battery:** Active (<24h) vs collapsible Passive (>24h / Offline) split, KPI pills, 24h SVG sparklines, and full 6-field config.
  - **Fans & Cooling:** Inline status pills (`NVAPI`, `NZXT HID`, `PawnIO`, `LHM`) next to title; device-based curve selection above interactive SVG curve editor + collapsible hysteresis tuning.
  - **Home Assistant:** Collapsible Bridge Settings with HA URL-derived MQTT host (no duplicate Broker/Port inputs), wide `User`/`Pass` inputs, inline **ON/OFF Pill** entity toggles, and `RGB Profile -> HA Rules`.
- **Tauri IPC & Tray Style Sync (`crates/rgb-ui-tauri`, `crates/rgb-ui/src/lib.rs`):** Loaded persisted `tray_icon_style` from `state.json`, made `daemon_url`/`api_token` runtime-mutable, and added IPC hooks (`set_daemon_connection`, `pick_file`, `probe_setup_status`, `stop_vendor_conflicts`, `set_run_as_admin`, `relaunch_as_admin`, `run_install`, `run_uninstall`, `start_local_daemon`, `get_device_groups`/`save_device_groups`).
- **Compact Post-Update Splash (`crates/rgb-ui`):** Sized `LaunchMode::SetupComplete` to a compact `460x300` splash window that expands smoothly to `1240x860` when opening the dashboard.
- **ThinkPad Battery Deduplication (`crates/plugin-battery`):** Added `clean_battery_display_name` and `canonical_battery_name` helpers to collapse Bluetooth profile suffixes (`Hands-Free AG`, `Stereo`, `Avrcp Transport`, `LE`) and short BLE aliases (`MX MCHNCL` → `mx mechanical`), with a new unit test.
- **Neutral Copy & Low-RAM Web UI Hygiene (`crates/rgb-daemon/web/style.css`, `i18n.rs`):** Removed third-party suite names from tooltips/descriptions and stripped `Inter`, `.ambient` blur blobs, and `backdrop-filter` from the embedded `:7878` web panel.

## [v0.8.4-beta.5] - 2026-12-28

### Fast Cached CI, Active/24h Battery Filter & Bluetooth MX Non-RGB Discovery
- **Incremental CI Builds (`.github/workflows/release.yml`):** Added `Swatinem/rust-cache@v2` (`cache-on-failure: true`), `pnpm` cache via `pnpm/action-setup@v4` + `setup-node@v4`, and workflow `concurrency` cancellation so only modified crates rebuild and re-test.
- **Power & Battery Active/Passive Split (`plugin-battery`, `battery_page.rs`):** Filtered out disconnected paired Bluetooth audio devices via `DEVPKEY_Device_IsConnected`, deduplicated `Hands-Free AG` profiles, and separated devices into **Active / Last 24h** vs a collapsible **Passive Devices (>24h / Offline)** section at the bottom.
- **Bluetooth Logitech Non-RGB Hardware (`driver-logitech`):** Added fallback names and guaranteed Non-RGB registration for Bluetooth LE Logitech peripherals (`MX Mechanical` `0xB366`, `MX Ergo` `0xB01D`, `MX Master 3S` `0xB034`, `MX Keys`, etc.) in **Hardware → Non-RGB**.

## [v0.8.4-beta.4] - 2026-12-28

### Classic UI Polish, Bluetooth Headset Battery, Customizable Automation & Dynamic Lighting Fix
- **Standard Bluetooth Headset Battery (`plugin-battery`):** Added Windows SetupAPI `DEVPKEY_Bluetooth_Battery` polling (`poll_windows_bluetooth_batteries`) so standard Bluetooth headphones and audio devices appear in **Power & Battery** alongside vendor HID++ peripherals.
- **Fan Control & PawnIO/LHM Status (`fan_page.rs`, `plugin-fan`, `rgb-daemon`):** Added visible **Export Fan Config** success/error banner in `fan_page.rs` and surfaced `lhm_installed` + `pawnio_installed` as **Installed (idle)** instead of **Not Installed** when installed in `C:\Program Files\...`.
- **Conflict Badge, Version Footer & Import External Modal (`app.rs`, `i18n.rs`):** Moved `Conflict: Windows Dynamic Lighting` and `OpenRGB SDK` pills so they remain visible when the hamburger sidebar is expanded; removed duplicate topbar version text so version + `x64` appear cleanly at the bottom; added missing `"btn_close"` localization key fixing `?` on the Import External Cancel/Close button.
- **Power & Battery Refresh Spinner (`battery_page.rs`, `app.rs`):** Wired the spinning `Refresh` icon animation to `refreshing_devices` and cleared it on `ApiEvent::BatterySnapshot`.
- **Customizable Process Auto-Switch & Global Hotkeys (`rgb-core`, `rgb-daemon`, `rgb-ui`):** Added `.exe` file picker (`Browse .exe...`), rule add/delete UI, customizable Global Hotkey modifier/key/action bindings persisted to `state.json`, and **Set Web UI Address** button in Settings.
- **Stop Vendor Conflict Fix (`installer.rs`, `api.rs`):** Updated `stop_conflicting_vendor_apps()` to clear `AmbientLightingEnabled`, `ControlledByThirdParty`, and `UseSystemAmbientLighting` under `HKCU\Software\Microsoft\Lighting` (opening `ms-settings:personalization-lighting` if still active) and immediately refresh daemon conflict state.

## [v0.8.4-beta.3] - 2026-12-28

### Classic UI Restored as Default, Bluetooth HID++ Discovery (`MX Mechanical` / `MX Ergo`), Battery Dedupe & PawnIO/LHM Detection
- **Classic Windows UI Restored as Default (`rgb-core`, `rgb-ui`, `rgb-ui-tauri`):** Restored the mature native `egui` UI (`UiMode::Windows`) as the default desktop interface. The experimental Tauri v2 UI remains available as an optional toggle (`UiMode::Modern` / `--modern-ui`) in **Settings → Preferred Interface**.
- **Logitech Bluetooth LE HID++ (`UP=0xFF43`) Discovery & Battery Deduplication (`driver-logitech`, `plugin-battery`):** Added `0xB366` (**MX Mechanical**) and `0xB01D` (**MX Ergo**) PID classification and `0xFF`/`0x01`/`0x00` Bluetooth probing so non-RGB Bluetooth Logitech peripherals appear in **Hardware** and deduplicate strictly by PID in **Power & Battery** (no duplicate cards).
- **PawnIO & LibreHardwareMonitor Detection (`setup.rs`, `pawnio.rs`, `rgb-smbus`):** Expanded search paths across `%ProgramFiles%`, `%ProgramW6432%`, `%ProgramFiles(x86)%`, and `System32\drivers\PawnIO.sys` (detecting `PawnIO.sys` driver installations even when `PawnIOLib.dll` is placed separately), and added `LibreHardwareMonitor.exe` installation detection in diagnostic reports.

## [v0.8.4-beta.2] - 2026-12-28

### Full API Parity, Export Fan Config, Battery Dedupe & Visual Polish
- **Tauri Launch & Tray Style Sync (`rgb-ui`, `rgb-ui-tauri`):** Routed `LaunchMode::SetupComplete` (`--updated`) to the Tauri v2 UI with an inline update banner, aligned tray icon styles to `mono_white` / `mono_cyan` / `color_mascot`, and added `save_download_file` writing exports directly to `%USERPROFILE%\Downloads` (fixing `Program Files` permission errors).
- **Fan Control Fixes (`FanPage.tsx`, `api.rs`):** Fixed `active_control` toggle, `Graph`/`Mix` curve schema + live draggable SVG curve editor with axis labels and right-click point removal, `show_hidden` toggle, per-card curve selector & enable pill, and **Export Fan Config**.
- **Home Assistant & Battery Fixes (`HomePage.tsx`, `BatteryPage.tsx`, `plugin-battery`):** Fixed HA entity toggle (`domain` field), added curated `Favorites` / `Lights` / `Switches & Fans` / `All` tabs, mapped `BatteryChargeState` enum + 24h sparkline + estimated hours, and pruned stale `logitech-bat-*` duplicate cards on load/poll.
- **Visual & Device Polish (`RgbPage.tsx`, `DevicesPage.tsx`, `DeviceSvg.tsx`, `TopBar.tsx`, `theme.css`):** Added `color-scheme` dark/light native control styling, custom pill switches & sliders, real mascot icon + fixed `v` prefix, live PC telemetry strip, Non-RGB peripheral separation, accurate battery badge matching, dynamic RAM DIMM stick count, and Beta/Stable update channel controls in Settings.

## [v0.8.4-beta.1] - 2026-12-27

### New Tauri v2 Desktop UI
- **Tauri v2 + React 19 + Tailwind CSS (`crates/rgb-ui-tauri`, `ui-web/`):** Replaced the main `egui` window (`--ui`, `--settings`, `--setup`) with a refined matte Tauri v2 WebView2 interface embedded directly inside `rgb4all.exe` (keeping single-binary distribution and zero background overhead when closed).
- **Theme & Bilingual Support:** Added **System / Dark / Light** matte charcoal/off-white themes with cobalt blue accents and instant **English / Türkçe** switching.
- **Clean Top-Tab Navigation & Parametric Vector Devices:** Top tab bar (`RGB`, `Devices`, `Battery`, `Fan`, `Home`, `Settings`) with a grid-to-3-column device drill-down featuring live-glow parametric technical SVG silhouettes and interactive leader-line button callouts.
- **Full Module Parity:** Master RGB control + 10 quick presets + profiles, Power & Battery, Fan Control with interactive draggable SVG multi-point curve editor + drag-and-drop FanControl `.json` import + 4 presets, Home Assistant optimistic toggles, and Settings (tray icon style, autostart, updates, diagnostics, Trademark Disclaimer).

## [v0.8.3] - 2026-12-27

### Native PC Telemetry, Wireless Headsets & Gamepads, Universal Button Remapper, HA Auto-Refresh & Bold Tray Icons
- **Headsets & Gamepads (`driver-logitech`, `plugin-battery`):** Added **Logitech G733 (`046D:0AB5`)** 2-zone RGB, **Logitech PRO X Wireless (`046D:0ABA`)** Non-RGB Peripheral with HID++ `0x8310` Sidetone (`0–100%`), **F710 / Xbox** XInput battery polling, and pure-HID **DualShock 4 / DualShock 3** battery decoders, plus battery card deduplication (`PRO X Wireless`, `G733`, `MX Master 3S`).
- **Universal Button Remapper & G903 Tuning Cache (`driver-logitech`, `rgb-ui`):** Added HID++ wake-ping retry (`0x1B04`), `cached_tuning` retention for sleeping wireless mice, and G903 Lightspeed default CID fallback.
- **Native PC Telemetry (`GET /api/telemetry`, `lhm.rs`, `pawnio.rs`):** Zero-external-LHM Win32 + NVML + PawnIO RAPL/MSR (`cpu_power_w`, `cpu_clock_mhz`, `cpu_core_voltage_v`, GPU & RAM metrics) for PhoneBox & Home Assistant.
- **Home Assistant & Updater Polish (`plugins.rs`, `updater.rs`, `app.rs`):** Startup auto-refresh, 15s background polling, optimistic toggle UI, MSI-style Win32 GDI progress bar during updates, "Service/Servis" wording, bold full-bleed 64×64 tray icons (`Mono White`, `Mono Cyan`, `Color Mascot`), and EN/TR Trademark Disclaimer.

## [v0.8.3-beta.9] - 2026-12-27

### G903 Programmable Buttons + Tuning Cache, PRO X Wireless Dedupe, Bold Full-Bleed Tray Icons & Hero-Only README
- **G903 Programmable Buttons & Tuning Cache (`driver-logitech`):** Added `cached_tuning` preservation so sleeping wireless mice retain DPI/button configuration in the UI, plus standard G903 Lightspeed programmable CIDs (`Middle`, `Back`, `Forward`, `Tilt L/R`, `DPI Cycle`) fallback when `0x1B04` is asleep.
- **PRO X Wireless & G733 Battery Deduplication (`plugin-battery`):** Added `0x0ABA` (`PRO X Wireless`) and `0x0AB5` (`G733`) to `skip_logi_pids` and normalized `logitech-prox-wireless` / `logitech-bat-0aba-*` slot keys so only one battery card appears.
- **Dedicated Bold Full-Bleed Tray Icons (`crates/rgb-daemon/assets/tray_*_64.rgba`):** Replaced thin-line mono/color tray icons with high-contrast, solid-filled 64×64 silhouettes scaled to match standard Windows 16×16/24×24 tray icons.
- **GitHub README Cleanup (`README.md`, `docs/README.tr.md`):** Kept only the clean UI preview and `01-website-hero-16x9.mp4` link on GitHub, removing the multi-video strip and Brand Kit showcase clutter.

## [v0.8.3-beta.8] - 2026-12-27

### G733 RGB, PRO X Wireless Non-RGB & Sidetone, F710/Xbox/DS3/DS4 Gamepads, Universal Button Remapper & Service Naming
- **Logitech `UP=0xFF43` Headset Support (`driver-logitech`, `rgb-core`):** Added **Logitech G733 (`046D:0AB5`)** 2-zone RGB headset discovery and **Logitech PRO X Wireless (`046D:0ABA`)** as a Non-RGB Peripheral with HID++ `0x8310` **Sidetone (0–100%)** slider in the UI.
- **Gamepad Battery Support (`plugin-battery`):** Added Windows `xinput1_4.dll` (`XInputGetBatteryInformation`) polling for **Logitech Wireless Gamepad F710 (`046D:C21F`)** and **Xbox 360/One/Series X|S** controllers, plus pure-HID decoders for **Sony DualShock 4 (`054C:05C4`/`09CC`)** and **DualShock 3 (`054C:0268`)**.
- **Universal Button Remapping & Wake Retry (`driver-logitech`, `rgb-ui`):** Added HID++ wake-ping retry for `0x1B04` on sleeping mice (e.g. G903), expanded UI tuning & button remapper to all supported Mouse/Keyboard/Headset cards with 10s auto-retry and a manual **Detect Controls** button.
- **"Service / Servis" Naming & GitHub Media Refresh (`i18n.rs`, `README.md`, `docs/README.tr.md`):** Renamed user-facing `"Daemon"` labels to `"Service"` / `"Servis"` and embedded the new Brand Kit logo showcase + 5 × 10s video showcase strip directly into both READMEs.

## [v0.8.3-beta.7] - 2026-12-27

### Crisp Large Tray Icons, HA Startup Auto-Refresh & Optimistic Toggle, Update Progress Bar & Native CPU Vcore/Power/Clock
- **Larger Crisp Tray Icons (`crates/rgb-daemon/assets/tray_*_64.rgba`):** Tight-cropped transparent padding and thickened monochrome stencil strokes (`MaxFilter`) so `Mono White`, `Mono Cyan`, and `Color Mascot` match standard Windows 16×16/24×24 tray icon scale.
- **Home Assistant Startup Auto-Refresh & Optimistic Control (`plugins.rs`, `server.rs`, `ha_page.rs`):** Automatically fetches HA entity states on daemon startup and every 15s in the background; immediately reflects `on`/`off` state in the UI after clicking a control button, followed by a 600ms background state reconciliation.
- **MSI-Style Update Progress Bar (`updater.rs`, `server.rs`, `app.rs`):** Displays a live topmost Win32 GDI progress bar (`rgb4all Updater` — Checking → Downloading → SHA-256 Verifying → Installing → Restarting) during both elevated and non-elevated updates, plus an inline `egui::ProgressBar` while applying.
- **Native CPU Power, Clock & Core Voltage (`lhm.rs`, `pawnio.rs`, `plugins.rs`):** Added PawnIO Intel `MSR_PERF_STATUS (0x198)` `cpu_core_voltage_v` (Vcore) and fed live `cpu_power_w`, `cpu_clock_mhz`, and `cpu_core_voltage_v` into both `GET /api/telemetry` and `GET /api/status` (`lhm`) inside the existing 2s loop (zero extra threads).
- **UI Visibility (`app.rs`):** Added the 3-mode Tray Icon selector to the Setup modal and made the EN/TR Trademark & Non-Affiliation Disclaimer visible in both the Setup modal and the main footer.

## [v0.8.3-beta.6] - 2026-12-27

### Native PC Telemetry API, MX Master 3S Dedupe, Masonry Layout, LAN/PawnIO Hardening & Brand Kit
- **Native PC Telemetry (`GET /api/telemetry`, zero external LHM required):** Added unified PC telemetry JSON combining Win32 CPU load/clock/uptime & `GlobalMemoryStatusEx` RAM GB, full `nvml.dll` GPU metrics (temp, power, power limit, core/mem clocks, VRAM used/total, fan %), PawnIO Intel RAPL MSR (`0x611`) real CPU Watts, and `plugin-fan` RPM/% + NZXT liquid temperature.
- **Power & Battery Duplicate MX Master 3S Fix (`plugin-battery`):** Deduplicated engine non-RGB discovery (`logitech-c548-02`) vs standalone Bolt/Unifying battery probes (`logitech-bat-c548-02`) by `PID + dev_idx`, keeping one live `%` card.
- **Hardware Panel Ordering & Dynamic Masonry (`rgb-ui`):** Placed Non-RGB peripherals below RGB devices in a dedicated section and replaced rigid row chunks with balanced dynamic column masonry so cards of varying heights leave zero vertical gaps.
- **Security Hardening (`rgb-core`, `plugin-fan`, `plugin-ha`):** Defaulted `lan_enabled = false` in `config.example.toml` and forced loopback fallback when `lan_enabled = true` without `api_token`; pinned SHA-256 hashes for `IntelMSR.bin` and `LpcIO.bin` downloads; blocked cloud metadata hosts (`169.254.169.254`, `metadata.google.internal`) in HA URL validation while preserving local `http://` and LAN IPs.
- **Brand Kit, 3-Mode Tray Icon & Legal Trademark Disclaimer:** Set monochrome white tray icon as default with a 3-option Settings selector (`Mono White`, `Mono Cyan`, `Color Mascot`), applied the refreshed icon/header/video kit across app, website, and READMEs, and added EN/TR trademark & non-affiliation disclaimers across UI Settings, `site/index.html`, `README.md`, `docs/README.tr.md`, and `THIRD_PARTY_NOTICES.md`.

## [v0.8.0] - 2026-12-26

### Home Assistant Integration, Power/Load Telemetry, Ambilight 2-Stage Sync, Vector Heart Icons & User Hardware Report
- **Home Assistant Plugin (`crates/plugin-ha`, 16th workspace crate):** Optional zero-overhead integration combining **REST API** (`fetch_ha_entities`, `call_ha_service`, `push_rgb_to_synced_lights`, `apply_profile_rules`) and **`rumqttc 0.24` MQTT Auto-Discovery**.
- **PC Availability (LWT) & Power/Load/RAM Telemetry (`rgb-core`, `plugin-ha`, `rgb-daemon`):**
  - Added retained MQTT Last Will (`rgb4all/{node}/availability` → `online`/`offline`) exposed as `PC Online` (`binary_sensor`, `device_class: connectivity`) and linked as `availability_topic` on every discovered HA entity.
  - Added zero-dependency Win32 `GlobalMemoryStatusEx` (RAM %), `GetSystemTimes` delta (CPU Load %), dynamic `nvml.dll` (`GPU Power W`, `GPU Load %`), and extended `lhm.rs` parsing for `Power`/`Load` nodes.
  - Published **`CPU Power (W)`**, **`GPU Power (W)`**, **`Estimated PC Power (W)`**, **`CPU Load (%)`**, **`GPU Load (%)`**, and **`RAM Usage (%)`** sensors to HA for long-term energy tracking.
- **Philips TV Ambilight 2-Stage Sync & Auto-Restore (`plugin-ha/src/rest.rs`, `plugins.rs`):**
  - Switched Ambilight updates to a 2-stage sequence (`effect: "Mode: manual"` → 150 ms → `hs_color` + `brightness`), filtered out `rgb4all`'s own MQTT light to prevent self-loops, and automatically restored `FOLLOW_VIDEO: STANDARD` when PC sync is disabled or the TV is unchecked.
- **Curated HA UI & Vector Heart Icon (`ha_page.rs`, `theme.rs`):**
  - Organized entities into **Favorites**, **RGB Lights**, **Switches & Fans**, **Scenes**, and **Browse All** with a searchable **+ Add Device** picker.
  - Added custom vector `VectorIcon::Heart { filled }` / `heart_icon_button()` (gray outline → bright red filled heart) replacing missing Unicode star glyphs.
  - Added Win32 `Ctrl+V` clipboard paste support and dedicated `Paste` buttons for `HA URL` & `Token`.
- **One-Click `User Hardware Report` (`rgb-daemon`, `rgb-ui`):** Added `POST /api/hardware/report` and a **Settings → User Hardware Report** button writing anonymized `User Hardware Report.json` (zero PII) into the install directory (with `%LOCALAPPDATA%\rgb4all` fallback).
- **UI Layout Fix & Website/Docs Refresh:** Fixed `draw_auto_row` full-height stretch on Automation & Settings, upgraded `rgb4all.com` interactive preview with **+ HA Integration** Living Room panel (Philips Ambilight TV, Ceiling Light, Govee Uplighter) + **Speed slider**, and added `v0.9` (Bug Squash & Code-Signed App) & `v1.0` (Feature-Complete Major Release) roadmap milestones.

## [v0.7.3] - 2026-12-26

### Compact Header, Unified Pill System, Mouse DPI/Polling Rate & Missing Driver Links
- **Compact Titlebar & Dynamic Responsive Layout (`rgb-ui`):** Moved brand logo, version, live daemon status, `GPU °C · CPU °C`, and `Power: ON/OFF` into the single frameless titlebar strip and removed the duplicate status bar below the tabs (~120 px more vertical canvas). All grids and panels adapt dynamically to window resizing.
- **Unified Pill Button & Control System (`theme.rs`):** Standardized every button, badge, chip, and toggle across the entire app to uniform pill geometry (`CornerRadius::same(255)`, `26px` height, consistent padding and font size).
- **Missing Driver / Plugin Warnings + Official Links (`fan_page.rs`, `app.rs`):** Backends that are unavailable (`PawnIO Super I/O`, `Intel MSR`, `NVAPI`, `NZXT HID`, `LHM Bridge`) now display an amber **`Not Installed`** badge with a hover explanation and clickable official download URL (`pawnio.eu`, NVIDIA, NZXT, LibreHardwareMonitor).
- **Mouse DPI & Polling Rate Tuning (`driver-logitech`, `rgb-core`, `rgb-daemon`, `rgb-ui`):** Added Logitech HID++ 2.0 `0x2201` (Adjustable DPI) and `0x8060`/`0x8061` (Report Rate: `125 / 250 / 500 / 1000 Hz`) support via `GET/POST /api/devices/:id/mouse-tuning` and inline controls on the **Hardware** tab.
- **Docs & Website Refresh:** Synced `README.md`, `docs/README.tr.md`, and `rgb4all.com` (`site/`) to `v0.7.3` (`15 Crates`, add-on plugins, telemetry, and mouse tuning).

## [v0.7.2] - 2026-12-26

### Hardware-Focused Navigation, PRO X & DualSense Battery, Always-Live Temps, RPM/% Fan Mode, Global/Per-Fan Tester & Identifier
- **Hardware-Focused Tab Navigation (`rgb-ui`):** Renamed tabs to **RGB Studio · Hardware · Profiles · Power & Battery · Fans & Cooling · Automation · Settings** (`RGB Stüdyo · Donanım · Profiller · Pil Durumu · Fan & Soğutma · Otomasyon · Ayarlar`) for cleaner hierarchy and compact layout.
- **UI Cleanup & Polish (`rgb-ui`, `web/`):** Removed redundant **Blackout** button (kept single **Power: ON/OFF** toggle), removed duplicate topbar **Settings** button, fixed vertical centering of toggle switches in Settings (`draw_auto_row`), fixed `?` glyph on Battery **Refresh** button, added **60s auto-refresh note**, and added EN/TR hover tooltips across options.
- **Battery Plugin Expansion (`plugin-battery`, `driver-logitech`):** Added **Logitech PRO X Wireless Gaming Headset (`046D:0ABA`)** multi-collection HID++ support (`0xFF00`/`0xFF43`, 20B/64B, `dev_idx=0x01/0x02/0xFF`) and zero-dependency **Sony DualSense (`054C:0CE6`) / DualSense Edge (`054C:0DF2`)** USB & Bluetooth battery reading.
- **Always-Live CPU/GPU Telemetry (`rgb-core`, `rgb-daemon`):** Decoupled LHM `:8085` polling from `TempReactive` RGB effects (runs in a lightweight background task with backoff), excluded `Distance to TjMax` nodes in `lhm.rs`, and added native **NVAPI GPU & PawnIO CPU** fallback so `GPU °C · CPU °C` stays live even when LibreHardwareMonitor is closed.
- **Fans & Cooling Safety + Testers (`plugin-fan`, `rgb-daemon`, `rgb-ui`):** Added **Pump Safety Floor (`≥40%`)**, **`% PWM` / `RPM` control unit toggle** (piecewise calibration curve conversion), **Global Fan Tester** (`POST /api/plugins/fan/test`, 30s auto-restore, pumps excluded by default), **Per-Fan Tester**, **Fan Identifier** (8s 85% spin + live Δ RPM spike detection), and **Diagnostics** (conflicting process warnings).

## [v0.7.1] - 2026-12-26

### Battery & Fan UI Layout Fix, Interactive 2D Curve Graph, 3-Way JSON Import & 4 Zero-RPM Fan Presets
- **Fixed Card Bounds & Overflow (`battery_page.rs`, `fan_page.rs`):** Wrapped every Battery, Fan Control, and Curve grid cell in explicit `Layout::top_down` containers with bounded `inner_w`, `slider_width`, `ComboBox` width, and truncated titles so cards never overflow or clip.
- **Interactive 2D Fan Curve Graph:** Added a `150 px` interactive `0–100°C × 0–100%` plot with grid lines, axis labels, live temperature crosshair + dot, draggable control points, double-click to add, and right-click to remove.
- **3-Way FanControl `.json` Import (`win_os.rs`, `fancontrol_import.rs`):** Added native Windows `.json` file picker (`GetOpenFileNameW`), Win32 clipboard paste (`OpenClipboard` + `Ctrl+V` fallback), drag-and-drop `.json` import, and UTF-8 BOM stripping.
- **4 Built-in Zero-RPM Fan Presets (`plugin-fan/src/presets.rs`):** Added one-click **Extra Silent** (modeled on Berkan's v291 config, 0% ≤ 54°C), **Silent**, **Medium**, and **High** presets with smart GPU/NZXT/Super I/O header binding and pump-tach safety.
- **Engine & Hardware Fixes:** Fixed `/control/` → `/fan/` RPM/PWM pairing, eliminated false `FAIL-SAFE` alerts on unassigned `Curve: None` controls, fixed NZXT Kraken Elite V2 (`1E71:3012`) 512-byte HID status buffer reads, and improved Logitech `MX Master 3S` mouse classification + Smart Sleep state retention.

## [v0.7.0] - 2026-12-26

### Modular Plugin Architecture: Battery Dashboard & Fan Control + 60Hz Smoothness
- **Hamburger Navigation & Optional Add-on Plugins (`rgb-ui`, `web/`):** Renamed `Dashboard` to **RGB Dashboard**, added a collapsible hamburger menu (`☰`), and placed **Battery Dashboard** and **Fan Control** directly beneath it with a `(Needs to be installed)` badge that disappears once installed. Uninstalled plugins consume **0% CPU / 0% RAM** and spawn zero background threads.
- **Battery Dashboard Plugin (`crates/plugin-battery`):** Native wireless peripheral battery monitor supporting Logitech HID++ (`0x1004` Unified Battery, `0x1000` Battery Status, `0x1001` Battery Voltage with piecewise Li-Po % curve) and Razer wireless battery status, with Smart Sleep Detection, 24h drain sparkline, `%/hr` drain rate, estimated remaining hours, and optional tray tooltip summary.
- **Fan Control Plugin (`crates/plugin-fan`):** Thermal curve & mix engine (`Graph` & `Mix Max/Avg/Min`, asymmetric Hysteresis, `Step Up/Down`, `Start/Stop %`, `Zero-RPM Override`) across **NVIDIA NVAPI**, **NZXT Kraken USB HID**, **PawnIO Super I/O & Intel MSR**, and **LHM Bridge**, plus native **FanControl `.json` importer**. Starts in safe **Read-Only** mode and automatically restores **BIOS/Auto** on exit, Windows sleep (`PBT_APMSUSPEND`), shutdown (`WM_ENDSESSION`), or >5s sensor loss.
- **60Hz Transition Pacing, Speed Slider & Dynamic Lighting Guard:** Upgraded engine loop to steady 60Hz (`tokio::time::interval`), reduced Logitech G915/mouse rapid-frame drop from `200ms`/`120ms` to `15ms`, added a **Speed** slider (`0.20x–3.00x`) under Brightness, and added Windows 11 Dynamic Lighting conflict detection/disabling.

## [v0.6.3] - 2026-12-26

### Security Hardening & Supply-Chain Update
- **Upgraded `zip` Crate (`2.6.1` → `9.10`):** Resolved all 9 known 2026 OSV/RustSec advisories in `zip` (`GHSA-8hxf-qr8p-62x4`, `GHSA-m665-v7pm-7grj`, `GHSA-q7v9-x93c-xqv3`, `RUSTSEC-2026-0367/0368/0369/0429/0545/0548`).
- **SHA-Pinned GitHub Actions (`.github/workflows/release.yml`):** Pinned `actions/checkout`, `dtolnay/rust-toolchain`, `actions/attest-build-provenance`, and `softprops/action-gh-release` to immutable commit SHAs.
- **Web UI & Site Hardening:** Replaced `innerHTML` clears/option builds in `crates/rgb-daemon/web/app.js` with `replaceChildren()` and added KVKK/GDPR `/aydinlatma-metni` & `/cerez-politikasi` pages to `rgb4all.com`.

## [v0.6.2] - 2026-12-25

### Tray Quit Sync, Startup & Background Service Toggles, Global Color/Effect Presets & Non-Freezing Uninstaller
- **Tray `Quit / Çıkış` Closes UI & Daemon Cleanly (`tray.rs`, `win_os.rs`, `app.rs`):** Tray right-click **Quit** now sends `WM_CLOSE` to all open `rgb4all` UI windows and terminates lingering helpers before exiting the daemon, and `RgbUiApp` marks `auto_start_attempted = true` once connected so an already-connected UI never resurrects the daemon after Tray Quit. Also `rgb4all.exe serve` uses a silent single-instance mutex check without opening a browser tab on duplicate launch.
- **Working `pill_toggle_switch` & `"Start with Windows"` (`theme.rs`, `installer.rs`, `app.rs`):** Fixed `pill_toggle_switch()` missing `resp.mark_changed()` (which made `"Run rgb4all background service"` unclickable), made `draw_auto_row` clickable across the full row, added a dedicated **"Start rgb4all with Windows / Windows açılışında rgb4all'u otomatik başlat"** toggle using `HKCU\...\Run` (or elevated Task Scheduler) + active install-dir detection.
- **Non-Freezing Self-Evacuating `uninstall.exe` (`uninstaller_ui.rs`, `installer.rs`, `win_os.rs`):** Copies itself to `%TEMP%` (`--from-temp`) before running so `INSTALLFOLDER` is unlocked, optimizes `uninstall_msi_product_if_registered()` with filtered `reg query /f rgb4all`, preserves `config.toml`/`state.json` cleanly when *"Keep my settings"* is checked, runs uninstall on a background thread with a live spinner + in-window completion card (zero `MessageBoxW` freeze), and schedules temp cleanup via `MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)`.
- **Global Default Colors & Effects + Max-10 Quick Profiles & Master Control Pull-Down (`rgb-core`, `rgb-ui`, `web/`):** Added 8 new global RGB effects (**Color Pulse**, **Spectrum Cycle**, **Cyberpunk**, **Aurora**, **Sunset**, **Candle / Fire**, **Strobe**, **Police Siren** — 15 total), 16 one-click Global Default Color swatches in Master Control, and 28 built-in presets: top **Quick Profiles** bar is capped at **10**, with the remaining **18** presets & custom overflow profiles in the **Master Control pull-down menu**.

## [v0.6.1] - 2026-12-25

### Unified Single-Exe (`rgb4all.exe`), Dedicated `uninstall.exe`, Frameless UI, Headset Preview & Branded `.msi`
- **Unified Single Executable (`rgb4all.exe`):** Merged the native desktop UI library (`crates/rgb-ui`) directly into `rgb4all.exe`. Launching `rgb4all.exe` opens the native Windows UI by default and auto-starts the background daemon (`serve`) automatically; Web UI remains selectable inside Settings for ultra-low `~5 MB` RAM usage. Upgrading from `v0.6.0` via auto-updater cleanly removes the legacy `rgb4all-ui.exe` and migrates shortcuts.
- **Strict Single-Instance Window Lock:** Enforced `Local\rgb4all_ui_single_instance_mutex` across all launch modes; launching a second instance restores and focuses the existing `rgb4all.exe` window via Win32 `EnumWindows`.
- **Frameless Integrated Window Chrome & Bigger Lightbulb-Cat Logo:** Removed the duplicate Windows OS titlebar (`with_decorations(false)`) and added integrated Minimize / Maximize / Close controls, drag strip, and 8-direction edge/corner resizing. Enlarged the sidebar brand header with a full `68×68` lightbulb-cat logo box and bold `27pt` `rgb4all` title.
- **Dedicated `uninstall.exe` & Cleaned Settings:** Removed legacy `Install Directory` / `Install / Update Now` / `Uninstall` controls from Settings and added a dedicated `uninstall.exe` inside the `.msi` installation folder. It checks if `rgb4all` is running, asks whether to keep settings (`config.toml` & `state.json`, **unchecked by default**), runs silent `msiexec /x` unregister if installed via `.msi`, and deletes the folder completely after exit.
- **Headset in Live Hardware Preview:** Added `DeviceKind::Headset` across `rgb-core`, SteelSeries (`Arctis`), Razer (`Kraken`, `BlackShark`, `Barracuda`, `Kaira`, `Opus`), and Logitech (`G733`, `G933`, `G935`, `G633`, `G635`, `PRO X`, `Astro`), plus interactive Headset graphic in both native Desktop UI and Web UI rig previews.
- **Branded WiX `.msi` & Renamed Release Packages:** Added custom lightbulb-cat `dialog.bmp` and `banner.bmp` bitmaps to the `.msi` setup wizard, and renamed release assets to **`rgb4all-v0.6.1-installer-x64.msi`** and **`rgb4all-v0.6.1-portable-windows-x86_64.zip`**.

## [v0.6.0] - 2026-12-25

### Official `.msi` Setup Wizard, Zero-PowerShell Defender Hygiene, Dual-Binary Auto-Updater & Fluent Sidebar UI
- **Official WiX v5 `.msi` Installer (`rgb4all-v0.6.0-x64.msi`):** Added `packaging/wix/rgb4all.wxs` and `packaging/wix/license.rtf` with `WixUI_InstallDir` (user-selectable install directory via `Browse...`), Start Menu & Desktop shortcuts, Add/Remove Programs icon & metadata, `MajorUpgrade` preserving user `config.toml`/`state.json`, and a **"Launch rgb4all now"** Finish checkbox. Built, SHA-256 hashed, attested, and attached automatically in `.github/workflows/release.yml`.
- **Zero-PowerShell / Zero-`cmd` Windows Defender Hygiene (`crates/rgb-core/src/win_os.rs`):** Eliminated all `powershell.exe` and `cmd.exe` subprocess calls from `updater.rs`, `setup.rs`, and `installer.rs`. Replaced with native Win32 APIs (`OpenProcess(SYNCHRONIZE)` + `WaitForSingleObject` via `--wait-pid`, ToolHelp `CreateToolhelp32Snapshot` process termination, COM `IShellLinkW`/`IPersistFile` `.lnk` shortcut creation, `SHBrowseForFolderW` folder picker, and self-copy detached cleanup helper) plus `panic = "abort"` in `[profile.release]`.
- **Dual-Binary Auto-Updater & Native Tray Update Dialog:** Upgraded `updater.rs` & `/api/update/apply` to extract, SHA-256 verify, and `.bak`-swap **both** `rgb4all.exe` AND `rgb4all-ui.exe` (and `config.example.toml`, while preserving `config.toml`/`state.json`). Added **"Check for updates..."** (`MessageBoxW` confirmation dialog showing `current -> latest` and SHA-256 assurance) and **"Settings & Setup..."** to the Windows system tray menu.
- **Clean Setup Completion Screen & Left Sidebar Navigation (`crates/rgb-ui`):** Refactored `rgb4all-ui.exe` into a Windows 11 left sidebar (`Dashboard`, `My Devices`, `Profiles`, `Automation`, `System & Updates`, bottom-left `rgb4all v0.6.0, x64` badge) with rounded pill toggle switches, native `Browse...` folder picker, and an **"All done — rgb4all v0.6.0 is installed."** completion screen (`Show details` / `Hide details` expandable `install.log` console, `Open log file`, `Close`, `Open rgb4all`).
- **Logitech G915 TKL Sleep Fix (`driver-logitech`):** Removed the `0x8071 func 0x80 [0x01, 0x00]` power-save override that prevented the G915 TKL from entering hardware sleep, and filtered DJ `0x41` link-drop & HID++ `0x1D4B` disconnect/sleep events in `poll_idle()`.

## [v0.5.3] - 2026-12-24

### Razer Bugfix
- **Razer Cobra Pro & Modern Mice Fix (`driver-razer`):** Fixed `default_tx_id_for_pid()` returning `0xFF` for modern Razer mice PIDs (`0x0078..=0x00FF`, including **Razer Cobra Pro `1532:00B0` / `0x00AF`**, **Cobra `0x00A3`**, Basilisk V3, Viper, DeathAdder V3) — now defaults to `0x1F` per OpenRazer.
- **Response Handshake & Fallback:** Added `HidD_GetFeature` response status check (`2 ms` settle) with automatic `0x1F ↔ 0xFF` transaction ID retry if firmware returns error/unsupported status (`0x03`/`0x04`/`0x05`).

## [v0.5.2] - 2026-12-20

### Compactness, Shared SMBus Crate & Performance
- **Shared `crates/rgb-smbus` Crate:** Extracted the duplicated `PawnIoSmbus`, CRC-8, 32-byte color packet builder, SMBus block-write packer, and `0x90`/`0xA0` word-write encoder out of `driver-corsair` and `driver-amd` into a single tested crate. `driver-corsair` shrank from `405` → `98` lines and `driver-amd` from `546` → `126` lines.
- **DLL Hijacking Mitigation:** `rgb-smbus::find_pawnio_dll()` now checks `%ProgramFiles%\PawnIO\PawnIOLib.dll` **before** exe-local directories when running elevated as Administrator.
- **UI Idle Repaint Optimization:** Reduced `rgb-ui` idle repaint polling from `250 ms` to `1000 ms` when no animations are active. *(Note: narrowing `tokio` `full` features deferred until `Cargo.lock` can be regenerated on Windows.)*

## [v0.5.1] - 2026-12-20

### Security & Robustness Hardening
- **Safe Network Default:** Changed default `server.lan_enabled` to `false` (binds `127.0.0.1:7878` unless explicitly opted into LAN access in `config.toml`).
- **HTTP Security Headers & Constant-Time Auth:** Added `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, and strict offline `Content-Security-Policy`; replaced plain token comparison with `constant_time_eq` and restricted `?token=` query auth strictly to `/ws` and `/api/profiles/export`.
- **Profile Body Limits & Validation:** Added `DefaultBodyLimit::max(512 KB)` on `/api/profiles` POST and `/api/profiles/import`, plus profile name length (`1..=64`) and import count (`<=64`) validation.
- **Hardened Auto Updater (`updater.rs`):** Added `https://` + GitHub host allowlist (`github.com`, `api.github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`, `github-releases.githubusercontent.com`), `50 MB` zip/exe extraction cap against zip bombs, and shared `OnceLock<reqwest::Client>`.
- **Poison-Safe Locks & XSS/URL Guards:** Replaced all 61 `.lock().unwrap()` calls in `RgbEngine` with `lock_unpoisoned()`, added `safeHex()` + `escapeHtml()` hardening in `web/app.js`, and restricted `open_external_url()` to `http://`/`https://`.

## [v0.5.0] - 2026-12-20

### Native Windows Desktop UI (`crates/rgb-ui` / `rgb4all-ui.exe`)
- **Pure Rust Native Desktop App (`eframe` / `egui`, Zero Electron / Zero WebView2):** Added `crates/rgb-ui` producing standalone `rgb4all-ui.exe` (`~6.04 MB`) with embedded Win32 icon (`assets/rgb4all.ico`) and dark glassmorphism styling (`#070b14` backdrop, `#111827` translucent cards, `#00b4ff` cyan / `#8b5cf6` violet / `#22c55e` emerald accents).
- **Default Tray Interface Toggle (`preferred_ui`):** Added `UiMode` (`Windows` / `Web`) synced across `rgb-core`, `rgb-daemon` (`/api/status` & `/api/automation`), `rgb-ui` Settings modal, and Web UI (`crates/rgb-daemon/web/`). Left-clicking the Windows system tray icon opens the selected interface; right-clicking offers both **Open Windows UI** and **Open Web UI**.
- **Settings Modal & Localization Fixes:** Fixed the Settings modal height collapse (`fixed_size(580, 0)` → dynamic `win_h` from `content_rect()`), added `Tam Kırmızı` → `Full Red` and `Tam Beyaz` → `Full White` English profile translations in both UIs, and added Administrator elevation guidance for `PawnIO.sys` (Corsair DDR5 / AMD SMBus DRAM detection requires running `rgb4all.exe` as Administrator).
- **Full v0.4.0 Daemon REST Parity (`http://127.0.0.1:7878/api/*`):** Bilingual instant `TR / EN` toggle, topbar (`v0.5.0` badge, GPU/CPU LHM temps, `Power ON/OFF`, `Blackout`, `Force Refresh`, conflict & security pills), interactive `egui::Painter` live rig preview (Case + AIO + RAM + GPU + KB + Mouse with click-to-highlight), Profiles (`Tam Kırmızı`, `Tam Beyaz`, `Rainbow`, custom create/delete, JSON Import/Export), Master Color/Brightness/Effect (`ScreenAmbience` DXGI included), Smart Automation toggles (`hardware_offload` default ON; Process Auto-Switch, Global Hotkeys, Lock-Screen Blackout strictly default OFF), Connected Hardware cards with brand filters & `HW Chip` badge, Last 5 Process History, and Footer (`GPL-2.0-or-later`, GitHub `Ohannesburger`, Update Checker + one-click Update Now).
- **Offline Daemon Launcher & Token Auth:** Detects offline `:7878` daemon and offers **Start Daemon** (`rgb4all.exe serve`) + **Auto-start** preference alongside optional Bearer/`X-API-Token` unlock modal.
- **Native GUI Setup & Uninstaller (`rgb4all-ui.exe --setup` / `--uninstall`):** Completes the `v0.3.0` installer roadmap with a graphical Setup & Uninstaller wizard directly inside `rgb4all-ui.exe` (and `rgb4all.exe setup --gui`), copying both `rgb4all.exe` and `rgb4all-ui.exe` to `%LOCALAPPDATA%\rgb4all` (or `%ProgramFiles%\rgb4all`), registering **Windows Installed Apps** (`HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\rgb4all`), creating Start Menu & Desktop shortcuts, managing the Windows logon Scheduled Task, checking PawnIO/NVAPI readiness, and supporting one-click clean uninstallation (with optional `config.toml`/`state.json` preservation).
- **Layout & Vector Icon Polish:** Fixed multi-column device card alignment (`horizontal_top`), atomic wrapping badges & Turkish profile chips across narrow/medium/wide window sizes, single footer `Setup` button placement, Administrator UAC notice + one-click `Restart as Administrator` in Setup, scrollbar right-margin spacing, high-contrast cyan slider rails, HD `logo-icon.png` window/header texture, and `egui::Painter` vector icons (`Refresh`, `Power`, `Blackout`, `Setup`, `Check`, `Warning`).
- **Memory Footprint Note (`v0.5.0`):** The 24/7 background service (`rgb4all.exe`, `~3.98 MB`) continues to idle at `~5–7 MB` RAM (`0%` CPU); opening the native `eframe`/`glow` desktop window (`rgb4all-ui.exe`, `~6.04 MB`) uses `~55–60 MB` additional OpenGL/font-atlas RAM while open (`59.7 MB` measured in Windows 11 Task Manager) and drops back to `0 MB` immediately when closed.

## [v0.4.0] - 2026-12-19

### Auto Updater, DXGI Screen Ambience & Full Docs/Site Sync
- **Screen Ambience (`Effect::ScreenAmbience` + DXGI Desktop Duplication):** Added `ScreenAmbience { speed: f32 }` to `Effect` (`rgb-core`), implemented `DxgiDuplicator` via dynamic `d3d11.dll` (`IDXGIOutput1::DuplicateOutput`) with lightweight 32×18 Win32 GDI `StretchBlt` fallback (`~0.5%` CPU, zero resource leaks when inactive), added smooth temporal color interpolation, and exposed `Screen Ambience (DXGI)` in the Web UI.
- **Auto Updater (`rgb4all update` + One-Click Web UI):** Added `rgb4all update [--check | --apply]`, `GET /api/update/check`, `POST /api/update/apply`, and a one-click **Update Now / Şimdi Güncelle** button beside the footer Update Checker. Queries GitHub `releases/latest`, downloads the Windows archive, verifies `SHA256SUMS.txt` on both archive and `rgb4all.exe`, swaps the running binary safely via `.bak`, and triggers a clean restart.
- **Documentation & Website Sync:** Updated `README.md`, `docs/README.tr.md`, `site/index.html`, and `site/app.js` to `v0.4.0` (eliminating stale `v0.1`/`v0.2` references), explicitly highlighted that **Intel (`SmbusI801.bin`) and AMD (`SmbusPIIX4.bin`) SMBus drivers are active together**, and updated the roadmap (`v0.1.0`–`v0.4.0` done, `v0.5.0` next).

## [v0.3.0] - 2026-12-19

### Auto Setup, Conflict Guard & Hardware Offload
- **Hardware Effect Offload (`RgbDevice::offload_effect`):** Added optional `offload_effect(&mut self, effect: &Effect, brightness: u8) -> Result<bool>` to `RgbDevice` and implemented Logitech HID++ `0x8071` (`SendMode` `0x02` Breathing and `0x03` Color Cycle/Rainbow) hardware chip offload for G915 TKL, G903 Lightspeed, and compatible `0x8071` devices. When offloaded, `RgbEngine::run_loop` stops sending software animation frames (0% RF traffic & 0% CPU) and restores the offloaded effect automatically on wireless `0x1D4B` wake. Added `hardware_offload = true` (default) in `AppConfig`, `PersistedState`, `POST /api/automation`, and the Web UI.
- **Auto Setup CLI & Interactive Wizard (`rgb4all setup`):** Added `rgb4all setup [--wizard | --install | --uninstall | --startup-on | --startup-off | --fix-conflicts]` supporting `%LOCALAPPDATA%\rgb4all` (default) or `%ProgramFiles%\rgb4all` (`--system`), Windows logon Scheduled Task registration (`schtasks`), Start Menu shortcut, PawnIO (`PawnIOLib.dll` / `SmbusI801.bin` / `SmbusPIIX4.bin`) status checks, conflicting vendor RGB process/service termination (`LGHUB`, `iCUE`, `NZXT CAM`, `iGameCenter`, `Razer Synapse`, `SteelSeries GG`, `MSI Center`), and clean deferred uninstallation. Added `packaging/setup.ps1` one-click PowerShell helper.
- **Winget Manifest Draft (`packaging/winget/`):** Added `Ohannesburger.rgb4all.yaml`, `Ohannesburger.rgb4all.installer.yaml`, and `Ohannesburger.rgb4all.locale.en-US.yaml` portable zip manifests.
- **Enhanced Anonymized Diagnostics (`rgb4all diag --export`):** Upgraded `rgb4all-diag.json` to schema v2 including PawnIO module presence (`SmbusI801.bin` Intel & `SmbusPIIX4.bin` AMD), NVAPI availability, running vendor conflict summary, and driver config summary while remaining strictly zero-PII.

## [v0.2.0] - 2026-12-19

### Offline-Bundled Web UI Redesign, History & Optional Smart Automation
- **Offline MIT Frontend Stack (Zero-CDN):** Bundled `ola` (`1.2.2`), `motion` vanilla JS (`15.0.3`), and `two.js` (`0.8.26`) locally under `crates/rgb-daemon/web/vendor/` and `site/vendor/` with embedded Axum static routes (`/vendor/*`). Added full MIT attributions to `THIRD_PARTY_NOTICES.md`.
- **Unified Glassmorphism Design (`web/` & `site/`):** Redesigned both the embedded daemon control panel and `rgb4all.com` landing page with the same dark glassmorphism surfaces, gradient typography, neon accents, interactive `two.js` + `ola` live hardware preview scene, and `motion` button/card/pill transitions. Expanded the site roadmap to cover the full release timeline (`v0.1.0` through `v0.5.0`).
- **Process History (Last 5 Actions):** Added `HistoryEntry { ts, message_en, message_tr, kind }` and a 20-entry ring buffer inside `RgbEngine` returning the newest 5 timestamped actions in `/api/status` (colors/effects, profiles, power toggles, refreshes, automation changes). Shown compactly below Connected Hardware in EN/TR.
- **Process Auto-Switch, Global Hotkeys & Lock/Sleep Blackout (Default: OFF):** Added `process_auto_switch_enabled`, `global_hotkeys_enabled`, and `lock_screen_blackout_enabled` (all strictly `false` by default in `AppConfig` and `PersistedState`), cleanly editable on the main page via checkboxes persisted through `POST /api/automation`. Zero extra threads or CPU are spawned when disabled. When enabled: low-CPU ToolHelp process watcher (`DCS.exe`, `FlightSimulator.exe`, `FlightSimulator2024.exe`, `vlc.exe`), Win32 `RegisterHotKey` chords (`Ctrl+Alt+Shift+0..4`), and `WTS_SESSION_LOCK` / `WM_POWERBROADCAST` auto-blackout & restore.
- **Force Device Refresh & QoL:** Added `POST /api/devices/refresh` and UI button to re-enumerate hardware while preserving device states, brand filter pills, per-device brightness slider, custom profile creation/deletion + JSON `Export`/`Import` (`/api/profiles/export`, `/api/profiles/import`), persistent TR/EN language preference, vendor RGB suite conflict warning badge (`G HUB`, `iCUE`, `CAM`, `iGameCenter`, `Synapse`, `SteelSeries GG`, `MSI Center`), optional LAN restriction (`lan_enabled`) and Bearer/API token authentication (`api_token`), GitHub icon (`Ohannesburger`), and passive SemVer Update Checker.

## [v0.1.5] - 2026-12-19

### Razer Chroma & SteelSeries Drivers
- **Razer Chroma Driver (`driver-razer`):** Added USB HID (`VID 0x1532`) 90-byte report builder (Extended Matrix `0x0F/0x02` and Standard LED `0x03/0x03`, `NOSTORE = 0x00`), XOR checksum over bytes `2..88`, Windows 91-byte Feature Report helper, and unit tests.
- **SteelSeries Driver (`driver-steelseries`):** Added USB HID (`VID 0x1038`) Apex (`0x21`), Rival/Aerox (`0x05`), and Arctis (`0x06`) basic color protocol builders, PID/name classifier, and unit tests.
- **Core Integration & Website:** Added `DeviceBrand::Razer` and `DeviceBrand::SteelSeries`, `RazerDriverConfig` and `SteelSeriesDriverConfig` in `DriversConfig` and `config.example.toml`, wired both into `discover_all` and `cmd_scan`, and updated `site/index.html` and `site/app.js` badges/links to `v0.1.5`.

## [v0.1.4] - 2026-12-19

### AMD AM4/AM5 SMBus & MSI Mystic Light Drivers
- **AMD PIIX4 SMBus Driver (`driver-amd`):** Added PawnIO `SmbusPIIX4.bin` dynamic module search (skips opening PawnIO when absent), DDR4 (`0x58..=0x5F`) and DDR5 (`0x18..=0x1F`) SMBus scanning, CRC-8 32-byte packet builder (`0x31`), `0x90`/`0xA0` word-write fallback, `safe_mode = true` default, and unit tests.
- **MSI Mystic Light Driver (`driver-msi`):** Added USB HID (`VID 0x1462`) 64-byte and 185-byte report protocol builders (Report ID `0x52`, non-persistent `save_data = 0x00`), feature-report write with padded output fallback, and unit tests.
- **Core Integration:** Added `DeviceBrand::Amd` and `DeviceBrand::Msi`, `AmdDriverConfig` and `MsiDriverConfig` in `DriversConfig` and `config.example.toml`, and wired both drivers into `discover_all` and `cmd_scan`.

## [v0.1.3] - 2026-12-19

### Universal Existing Brand Support & Anonymized Diagnostics
- **Logitech HID++ 2.0 Auto-Discovery (`driver-logitech`):** Replaced the 4-PID whitelist with dynamic discovery across all `046D:*` `UP=0xFF00` 20-byte HID++ interfaces. Unknown Logitech devices are probed for RGB features (`0x8071`/`0x8070`) and queried for their real name via `0x0005`, while preserving exact behavior for G915 TKL and G903.
- **NZXT Family Handlers (`driver-nzxt`):** Added protocol-family dispatch covering 2024+ Kraken Elite/Plus (`0x26 0x14` 512B) as well as Kraken Z/X3 and Smart Device V2 / RGB & Fan Controller families (`0x22` 64B Hue2 direct).
- **Colorful Motherboard PID Expansion (`driver-colorful`):** Expanded `2F4C:*` motherboard ARGB discovery (`0x1000..=0x1003`) alongside universal PCI Subsys `0x7377` iGame GPU control.
- **Anonymized Diagnostic Export (`rgb4all diag --export`):** Exports a zero-PII `rgb4all-diag.json` report (VID/PID, UsagePage, report lengths, and discovered controllers only) for crowdsourced hardware support issues.
- **Documentation:** Updated resource footprint table to `GB` scale, added 5th/6th vendor app note, and added a crowdsourced hardware contribution guide.

## [v0.1.2] - 2026-12-19

### Fixes & Improvements
- **Logitech G915 TKL Rainbow/Animation Fix:** Eliminated onboard flash (`persist=0x01`) writes and per-frame `0x4522` `BeginModeSet` RF flooding during animations; added 100 ms wireless frame pacing and resilient error counting so G915 TKL smoothly follows Rainbow and animated presets without stalling on the first frame.
- **System Tray Exit & Dynamic Scenarios:** Fixed `Quit / Çıkış` by signaling the main Win32 message thread with `PostThreadMessageW(main_tid, WM_QUIT, 0, 0)`, removing the tray icon cleanly, and exiting immediately. Removed header author name and contact email shortcut; tray now populates all configured profiles dynamically.
- **3 Sample User Scenarios:** Added `Tam Kırmızı` (`#FF0000`), `Tam Beyaz` (`#FFFFFF`), and `Rainbow` to `AppConfig::default()` and `config.example.toml`.
- **Web UI Cleanup & Passive Update Checker:** Removed author name and email from the footer, added a GitHub profile icon link (`https://github.com/Ohannesburger`), and added a passive GitHub `releases/latest` Update Checker badge (`New update available` / `Yeni güncelleme mevcut`).
- **Stability:** Added Windows Single Instance Mutex (`Local\rgb4all_single_instance_mutex`) so double-launching opens the existing panel instead of starting a conflicting instance, plus `5 MB` log rotation (`rgb4all.log.old`).
- **Transparency & CI:** Added Windows SmartScreen / `SHA256SUMS.txt` verification notes to README files and `actions/attest-build-provenance@v2` to the GitHub Release workflow.

## [v0.1.1] - 2026-12-18

### Persistence & Portability
- Added atomic `state.json` persistence next to `rgb4all.exe`: master power, active profile, and per-device color/effect/brightness are automatically saved on change and restored on Windows reboot/startup.
- Generalized `PawnIOLib.dll` and `SmbusI801.bin` discovery to check the executable directory and `%ProgramFiles%\PawnIO\` dynamically.
- Anonymized `<PC_IP>` placeholder in `ha-integration-example.yaml`.

## [v0.1.0] - 2026-12-18

### Initial Release (`v0.1`)
- Unified Windows multi-vendor RGB daemon (`rgb4all.exe`) with ~8–17 MB RAM footprint and near-zero idle CPU usage.
- Embedded dark-mode Web Control Panel, REST API, WebSocket state broadcast (`:7878`), and silent Windows System Tray integration.
- **Logitech HID++ 2.0 Driver (`driver-logitech`)**: Wireless & wired support for G915 TKL (`046D:C545` / `046D:C343`) and G903 Lightspeed (`046D:C539` / `046D:C086`), including `0x8100` Onboard-to-Host unlock, `0x8040` hardware dimmer control, RF sleep wake-up handshake, and zero-RF passive `0x1D4B` wake event color restoration.
- **NZXT USB HID Driver (`driver-nzxt`)**: Direct 512-byte HID protocol for NZXT Kraken Elite V2 (`1E71:3012`).
- **Colorful Driver (`driver-colorful`)**: USB HID `0x88` windowed ARGB streaming with watchdog keepalive for Colorful `2F4C:1000` motherboards, plus NVAPI I2C (`0x61`) control for Colorful iGame GPUs (strictly gated by PCI Subsystem Vendor `0x7377`).
- **Corsair DDR5 SMBus Driver (`driver-corsair`)**: Direct block-write and `0x90/0xA0` word-write fallback via signed `PawnIO` (`PawnIOLib.dll` + `SmbusI801.bin`).
- Built-in presets (`Work`, `Gaming`, `Cinema`, `AI Load` via LibreHardwareMonitor temperatures, `Night`, `Off`) and Home Assistant YAML template.
