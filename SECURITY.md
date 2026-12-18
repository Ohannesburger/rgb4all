# Security & Hardware Safety Policy

## Network Scope
By default, `rgb4all` binds its HTTP/WebSocket control panel to the address configured in `config.toml` (`127.0.0.1:7878` recommended for desktop-only use, or LAN IP when paired with Home Assistant on a trusted private network). `rgb4all` contains **zero telemetry, analytics, cloud accounts, or outbound tracking**.

## Hardware Bus Safety (USB HID / I2C / SMBus)
- **Colorful GPU I2C (`0x61`)** writes are strictly gated by PCI Subsystem Vendor ID `0x7377` so non-Colorful NVIDIA GPUs are never written to.
- **Corsair DDR5 SMBus** writes verify Corsair DRAM identity registers (`0x43` / `0x44`) and default to `safe_mode = true` in `config.example.toml`.

## Reporting Issues
Report security or hardware-safety issues directly to **Berkan Özkan** at [berkanozkan@ymail.com](mailto:berkanozkan@ymail.com).
