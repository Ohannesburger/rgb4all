# Contributing to `rgb4all`

Thank you for helping make `rgb4all` faster, cleaner, and compatible with more hardware!

## Branch & Release Model
- **`main`** — Stable releases and public documentation/website. Direct pushes are restricted to the maintainer; please open Pull Requests against `beta` (or `beta-macos` for macOS-specific changes).
- **`beta`** — Active Windows/core beta development (`v0.8.5-beta.x`).
- **`beta-macos`** — Active macOS beta development (`v0.8.5-macos-beta.x`, IOKit HID & universal `.dmg`).

## Ways to Contribute
1. **Report a Bug:** Use the [Bug Report template](.github/ISSUE_TEMPLATE/bug_report.yml).
2. **Add Hardware Support:** Generate an anonymized report from **Settings → Generate Hardware Report** (or `rgb4all diag --export`) and submit it via the [Device Support Request template](.github/ISSUE_TEMPLATE/device_request.yml).
3. **Test macOS Beta 1:** Download `v0.8.5-macos-beta.1` (universal Apple Silicon + Intel `.dmg`), test HID device detection after granting **Input Monitoring**, and report findings in GitHub Issues.
4. **Submit a Pull Request:**
   - Keep commits small, focused, and clearly described.
   - Verify frontend changes with `cd ui-web && ./node_modules/.bin/tsc --noEmit && ./node_modules/.bin/vite build`.
   - Avoid adding heavy runtime dependencies or external CDNs — `rgb4all` prioritizes minimal binary size, ~6 MB idle daemon RAM, and 100% offline UI assets.

## Code License
By contributing, you agree that your contributions will be licensed under the [GNU General Public License v2.0 or later (GPL-2.0-or-later)](LICENSE).
