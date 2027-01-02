use crate::types::{DeviceInfo, Effect, MouseTuningInfo, MouseTuningPatch, RawBatteryInfo, RgbColor};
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
    fn is_wireless_sleeping(&self) -> bool {
        false
    }
    /// Non-blocking passive idle/wake poll. Returns `true` if a wireless wakeup occurred.
    fn poll_idle(&mut self, _desired_color: RgbColor) -> bool {
        false
    }
    /// Optionally offload an animated effect directly to the device's hardware controller chip.
    /// Returns `Ok(true)` if hardware now drives the effect autonomously (0% engine RF/CPU).
    fn offload_effect(&mut self, _effect: &Effect, _brightness: u8) -> Result<bool> {
        Ok(false)
    }
    /// Non-intrusive wireless battery query (only called when the Battery plugin is installed).
    fn poll_battery(&mut self) -> Option<RawBatteryInfo> {
        None
    }
    /// Read adjustable mouse/keyboard tuning (HID++ 2.0 `0x2201`, `0x8060`, `0x2111`/`0x2110`, `0x1B04`, `0x2150`).
    fn get_mouse_tuning(&mut self) -> Option<MouseTuningInfo> {
        None
    }
    /// Read mouse/keyboard tuning; `force = true` bypasses wireless idle cache when user clicks Detect Controls.
    fn get_mouse_tuning_force(&mut self, force: bool) -> Option<MouseTuningInfo> {
        let _ = force;
        self.get_mouse_tuning()
    }
    /// Write adjustable mouse/keyboard tuning (HID++ 2.0 `0x2201`, `0x8060`, `0x2111`/`0x2110`, `0x1B04`).
    fn set_mouse_tuning(&mut self, _dpi: Option<u16>, _polling_hz: Option<u16>) -> Result<()> {
        Ok(())
    }
    /// Write extended peripheral tuning patch (DPI, polling Hz, SmartShift, scroll, host, button remap/divert).
    fn set_mouse_tuning_patch(&mut self, patch: &MouseTuningPatch) -> Result<()> {
        self.set_mouse_tuning(patch.dpi, patch.polling_hz)
    }
    /// Non-blocking poll for diverted button press CIDs (`0x1B04` notification).
    fn poll_diverted_cids(&mut self) -> Vec<u16> {
        Vec::new()
    }
    /// Non-blocking poll for diverted button press/release edge events (`(cid, pressed)`).
    fn poll_diverted_state(&mut self) -> Vec<(u16, bool)> {
        self.poll_diverted_cids()
            .into_iter()
            .map(|c| (c, true))
            .collect()
    }
    /// Non-blocking poll for diverted buttons, `rawXY`, and thumbwheel events.
    fn poll_diverted_input(&mut self) -> Vec<crate::DivertedInputEvent> {
        self.poll_diverted_state()
            .into_iter()
            .map(|(cid, pressed)| crate::DivertedInputEvent::Button { cid, pressed })
            .collect()
    }
}

pub type BoxedDevice = Box<dyn RgbDevice>;
