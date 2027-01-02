use anyhow::Result;
use rgb_core::{CorsairDriverConfig, DeviceBrand, DeviceInfo, DeviceKind, RgbColor, RgbDevice, ZoneInfo};
use rgb_smbus::{find_smbus_module, PawnIoSmbus, DIMM_LED_COUNT};
use std::time::{Duration, Instant};

pub const I801_MODULE_NAME: &str = "SmbusI801.bin";
const ANIMATED_SMBUS_MIN_INTERVAL: Duration = Duration::from_millis(80);

pub struct CorsairDdr5Device {
    id: String,
    info: DeviceInfo,
    smbus: PawnIoSmbus,
    dimm_addrs: Vec<u8>,
    safe_mode: bool,
    last_tx: Option<Instant>,
    last_color: Option<RgbColor>,
}

impl CorsairDdr5Device {
    fn write_all_dimms(&mut self, color: RgbColor, immediate: bool) -> Result<()> {
        if self.safe_mode || self.dimm_addrs.is_empty() {
            return Ok(());
        }
        if !immediate {
            if self.last_color == Some(color) {
                return Ok(());
            }
            if self
                .last_tx
                .is_some_and(|t| t.elapsed() < ANIMATED_SMBUS_MIN_INTERVAL)
            {
                return Ok(());
            }
        }
        for &addr in &self.dimm_addrs {
            if let Err(e) = self.smbus.write_dimm_color(addr, color) {
                tracing::warn!("Corsair DDR5 write 0x{:02X} failed: {}", addr, e);
            }
        }
        self.last_tx = Some(Instant::now());
        self.last_color = Some(color);
        Ok(())
    }
}

impl RgbDevice for CorsairDdr5Device {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        self.write_all_dimms(color, false)
    }

    fn set_color_immediate(&mut self, color: RgbColor) -> Result<()> {
        self.write_all_dimms(color, true)
    }
}

pub fn discover(cfg: &CorsairDriverConfig) -> Vec<rgb_core::BoxedDevice> {
    if !cfg.enabled {
        return Vec::new();
    }

    let Some(bin_path) = find_smbus_module(I801_MODULE_NAME) else {
        tracing::warn!("Corsair DDR5: {} not found (Intel SMBus module missing)", I801_MODULE_NAME);
        return Vec::new();
    };

    let ctx = match PawnIoSmbus::open(&bin_path) {
        Ok(c) => c,
        Err(e) => {
            tracing::warn!("Corsair DDR5: PawnIO init note: {}", e);
            return Vec::new();
        }
    };

    let dimm_addrs = ctx.probe_dimm_addrs();
    if dimm_addrs.is_empty() {
        tracing::info!(
            "Corsair DDR5: PawnIO v0x{:X} + {} loaded, no Corsair DIMM responded on 0x58..0x5F/0x18..0x1F",
            ctx.version,
            I801_MODULE_NAME
        );
        return Vec::new();
    }

    let addrs_str: Vec<String> = dimm_addrs.iter().map(|a| format!("0x{:02X}", a)).collect();
    let note = format!(
        "PawnIO v0x{:X} active, {} DIMM(s) at [{}]{}",
        ctx.version,
        dimm_addrs.len(),
        addrs_str.join(", "),
        if cfg.safe_mode { " (safe_mode=true)" } else { "" }
    );
    tracing::info!("Corsair DDR5: {}", note);

    let zones: Vec<ZoneInfo> = dimm_addrs
        .iter()
        .enumerate()
        .map(|(i, addr)| ZoneInfo {
            id: format!("dimm-{}", i + 1),
            name: format!("DIMM {} (0x{:02X})", i + 1, addr),
            led_count: DIMM_LED_COUNT,
        })
        .collect();

    vec![Box::new(CorsairDdr5Device {
        id: "corsair-vengeance-ddr5".to_string(),
        info: DeviceInfo {
            id: "corsair-vengeance-ddr5".to_string(),
            name: format!("Corsair Vengeance RGB DDR5 ({} DIMM)", dimm_addrs.len()),
            brand: DeviceBrand::Corsair,
            kind: DeviceKind::Memory,
            zones,
            connected: true,
            note: Some(note),
        },
        smbus: ctx,
        dimm_addrs,
        safe_mode: cfg.safe_mode,
        last_tx: None,
        last_color: None,
    })]
}
