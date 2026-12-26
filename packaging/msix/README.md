# Microsoft Store (MSIX) Packaging Prep

`rgb4all` is prepared for Microsoft Store submission using a desktop-bridge (`runFullTrust`) MSIX package so users install without Windows SmartScreen warnings and without purchasing a separate EV code-signing certificate.

## Quick Steps
1. Open [Microsoft Partner Center](https://partner.microsoft.com/dashboard) and reserve the app name **`rgb4all`**.
2. Copy your assigned `Publisher` (`CN=...`) and `Identity Name` into [AppxManifest.xml](./AppxManifest.xml).
3. Stage the release binary + assets into a folder (`msix-stage/`):
   - `rgb4all.exe`
   - `devices_catalog.json` (from `packaging/devices_catalog.json`)
   - `AppxManifest.xml`
   - `Assets/StoreLogo.png` (50×50), `Assets/Square44x44Logo.png` (44×44), `Assets/Square150x150Logo.png` (150×150)
4. Pack using Windows SDK `makeappx`:
   ```powershell
   makeappx pack /d msix-stage /p rgb4all-x64.msix
   ```
5. Upload `rgb4all-x64.msix` to Partner Center. Microsoft signs the package automatically upon certification.

## Note on PawnIO / SMBus
Microsoft Store apps run with `runFullTrust` but standard user privileges by default. RAM SMBus / Nuvoton fan access still requires PawnIO + Administrator elevation when enabled.
