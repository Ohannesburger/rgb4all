# Changelog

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
