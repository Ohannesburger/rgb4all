use anyhow::Result;
use rgb_core::{AmdDriverConfig, DeviceBrand, DeviceInfo, DeviceKind, RgbColor, RgbDevice, ZoneInfo};
use rgb_smbus::{classify_dimm_addr, find_smbus_module, PawnIoSmbus, DIMM_LED_COUNT};

pub use rgb_smbus::{
    all_dimm_scan_addrs, build_block_write_inbuf, build_color_packet, crc8,
    encode_word_write_chunks, find_module_in, is_supported_dimm_signature,
    DimmGeneration as AmdDimmGeneration, DDR4_SMBUS_RANGE, DDR5_SMBUS_RANGE, DIMM_PACKET_LEN,
    DIMM_REG_COLOR_BLOCK,
};

pub const PIIX4_MODULE_NAME: &str = "SmbusPIIX4.bin";

pub struct AmdSmbusDimmDevice {
    id: String,
    info: DeviceInfo,
    smbus: PawnIoSmbus,
    dimm_addrs: Vec<u8>,
    safe_mode: bool,
}

impl RgbDevice for AmdSmbusDimmDevice {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        if self.safe_mode || self.dimm_addrs.is_empty() {
            return Ok(());
        }
        for &addr in &self.dimm_addrs {
            if let Err(e) = self.smbus.write_dimm_color(addr, color) {
                tracing::warn!("AMD PIIX4 write 0x{:02X} failed: {}", addr, e);
            }
        }
        Ok(())
    }
}

pub fn discover(cfg: &AmdDriverConfig) -> Vec<rgb_core::BoxedDevice> {
    if !cfg.enabled {
        return Vec::new();
    }

    // Check module availability before opening PawnIO so non-AMD systems avoid opening an extra handle.
    let Some(bin_path) = find_smbus_module(PIIX4_MODULE_NAME) else {
        tracing::debug!("AMD PIIX4: {} not found, skipping AM4/AM5 SMBus scan", PIIX4_MODULE_NAME);
        return Vec::new();
    };

    let ctx = match PawnIoSmbus::open(&bin_path) {
        Ok(c) => c,
        Err(e) => {
            tracing::warn!("AMD PIIX4 init note: {}", e);
            return Vec::new();
        }
    };

    let dimm_addrs = ctx.probe_dimm_addrs();
    if dimm_addrs.is_empty() {
        tracing::info!(
            "AMD PIIX4 v0x{:X} ({}) loaded, no DIMM responded on 0x58..0x5F/0x18..0x1F",
            ctx.version,
            bin_path.display()
        );
        return Vec::new();
    }

    let addrs_str: Vec<String> = dimm_addrs
        .iter()
        .map(|a| {
            let gen = classify_dimm_addr(*a).map(|g| g.label()).unwrap_or("DIMM");
            format!("{}:0x{:02X}", gen, a)
        })
        .collect();
    let note = format!(
        "PawnIO v0x{:X} PIIX4 (AM4/AM5) active, {} DIMM(s) at [{}]{}",
        ctx.version,
        dimm_addrs.len(),
        addrs_str.join(", "),
        if cfg.safe_mode { " (safe_mode=true)" } else { "" }
    );
    tracing::info!("AMD PIIX4: {}", note);

    let zones: Vec<ZoneInfo> = dimm_addrs
        .iter()
        .enumerate()
        .map(|(i, addr)| {
            let gen = classify_dimm_addr(*addr).map(|g| g.label()).unwrap_or("DIMM");
            ZoneInfo {
                id: format!("amd-dimm-{}", i + 1),
                name: format!("{} DIMM {} (0x{:02X})", gen, i + 1, addr),
                led_count: DIMM_LED_COUNT,
            }
        })
        .collect();

    vec![Box::new(AmdSmbusDimmDevice {
        id: "amd-piix4-dimm".to_string(),
        info: DeviceInfo {
            id: "amd-piix4-dimm".to_string(),
            name: format!("AMD AM4/AM5 SMBus DRAM ({} DIMM)", dimm_addrs.len()),
            brand: DeviceBrand::Amd,
            kind: DeviceKind::Memory,
            zones,
            connected: true,
            note: Some(note),
        },
        smbus: ctx,
        dimm_addrs,
        safe_mode: cfg.safe_mode,
    })]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discover_returns_empty_when_disabled() {
        let cfg = AmdDriverConfig {
            enabled: false,
            safe_mode: true,
        };
        assert!(discover(&cfg).is_empty());
    }
}
