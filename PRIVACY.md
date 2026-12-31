# Privacy Policy (`rgb4all`)

**Effective Date:** 2026-12-31  
**Project:** `rgb4all` by Berkan Özkan (`berkanozkan@ymail.com`)

`rgb4all` is a local-first, open-source desktop utility built with privacy by design.

## 1. Zero Telemetry & Zero Analytics
- The `rgb4all` desktop application (`rgb4all.exe`, macOS `.app`, and background daemon) contains **no telemetry, no analytics SDKs, no crash reporting services, and no tracking**.
- No usage data, device serial numbers, or hardware profiles are ever automatically uploaded to any server.

## 2. Local Data Storage
All configuration, state, lighting profiles, fan curves, and optional plugin settings are stored strictly on your local machine:
- **Windows:** `%LOCALAPPDATA%\rgb4all\` (or the install folder for portable mode)
- **macOS:** `~/Library/Application Support/rgb4all/`

## 3. Optional Network Features (User-Initiated Only)
The application makes outbound network requests **only** when you explicitly configure or trigger one of the following features:
- **Update Check:** Connects to GitHub Releases (`api.github.com` / `github.com`) only when checking for or applying an update.
- **Home Assistant Plugin:** Connects only to the local/custom Home Assistant URL and MQTT broker you enter. Your Long-Lived Access Token is redacted in UI responses and never shared elsewhere.
- **PawnIO Modules (Optional, Windows Fan Plugin):** Downloads signed/allowlisted modules only when you explicitly request module installation in the Fan plugin.

## 4. Hardware Reports (`User Hardware Report.json`)
When you click **Generate Hardware Report** in Settings (or run `rgb4all diag --export`), a local JSON file is saved to your computer. It intentionally excludes PII, network credentials, and tokens. It is **never** sent anywhere automatically — you decide whether to review and attach it to a GitHub Issue.

## 5. Contact
For privacy questions or security reports, please open an issue at [github.com/Ohannesburger/rgb4all/issues](https://github.com/Ohannesburger/rgb4all/issues) or review [SECURITY.md](SECURITY.md).
