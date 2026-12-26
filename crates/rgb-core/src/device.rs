use crate::types::{DeviceInfo, Effect, MouseTuningInfo, RawBatteryInfo, RgbColor};
use anyhow::Result;

pub trait RgbDevice: Send + Sync {
    fn id(&self) -> &str;
    fn info(&self) -> DeviceInfo;
    fn set_color(&mut self, color: RgbColor) -> Result<()>;
    /// Apply a user-initiated static color/profile change immediately without animation frame-rate throttling.
    fn set_color_immediate(&mut self, color: RgbColor) -> Result<()> {
        self.set_color(color)
    }
    fn set_zone_colors(&mut self, zone_index: usize, colors: &[RgbColor]) -> Result<()> {
        let _ = zone_index;
        if let Some(first) = colors.first().copied() {
            self.set_color(first)
        } else {
            self.set_off()
        }
    }
    fn set_off(&mut self) -> Result<()> {
        self.set_color(RgbColor::BLACK)
    }
    fn supports_direct_mode(&self) -> bool {
        true
    }
    fn needs_keepalive(&self) -> bool {
        false
    }
    fn has_idle_poll(&self) -> bool {
        false
    }
    fn poll_idle(&mut self, _desired_color: RgbColor) {}
    /// Optionally offload an animated effect directly to the device's hardware controller chip.
    /// Returns `Ok(true)` if hardware now drives the effect autonomously (0% engine RF/CPU).
    fn offload_effect(&mut self, _effect: &Effect, _brightness: u8) -> Result<bool> {
        Ok(false)
    }
    /// Non-intrusive wireless battery query (only called when the Battery plugin is installed).
    fn poll_battery(&mut self) -> Option<RawBatteryInfo> {
        None
    }
    /// Read adjustable mouse DPI and polling rate (HID++ 2.0 `0x2201` / `0x8060`).
    fn get_mouse_tuning(&mut self) -> Option<MouseTuningInfo> {
        None
    }
    /// Write adjustable mouse DPI and/or polling rate (HID++ 2.0 `0x2201` / `0x8060`).
    fn set_mouse_tuning(&mut self, _dpi: Option<u16>, _polling_hz: Option<u16>) -> Result<()> {
        Ok(())
    }
}

pub type BoxedDevice = Box<dyn RgbDevice>;
