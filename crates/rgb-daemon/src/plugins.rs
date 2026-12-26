use anyhow::Result;
use plugin_battery::{
    collect_battery_samples, now_epoch_sec, BatteryDashboardSnapshot, BatteryPluginConfigPatch,
    BatteryPluginState,
};
use plugin_fan::engine::{FanEvaluator, HardwareAction};
use plugin_fan::fancontrol_import::parse_fancontrol_json;
use plugin_fan::nvapi::NvApiFanBackend;
use plugin_fan::nzxt::NzxtFanBackend;
use plugin_fan::pawnio::{ensure_pawnio_modules, is_pawnio_driver_installed, PawnIoFanBackend};
use plugin_fan::presets::apply_preset;
use plugin_fan::{
    FanDashboardSnapshot, FanPluginConfig, FanPluginConfigPatch, FanPreset, HardwareBackendStatus,
    TempSensorSnap,
};
use rgb_core::RgbEngine;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PluginsSummary {
    pub battery_installed: bool,
    pub battery_enabled: bool,
    pub fan_installed: bool,
    pub fan_enabled: bool,
    pub fan_active_control: bool,
}

pub struct PluginManager {
    plugins_dir: PathBuf,
    engine: Arc<RgbEngine>,
    battery: Arc<Mutex<BatteryPluginState>>,
    battery_task: Mutex<Option<tokio::task::AbortHandle>>,
    fan_cfg: Arc<RwLock<FanPluginConfig>>,
    fan_snap: Arc<RwLock<FanDashboardSnapshot>>,
    fan_task: Mutex<Option<tokio::task::AbortHandle>>,
    fan_suspended: Arc<AtomicBool>,
    fan_nvapi: Arc<Mutex<Option<NvApiFanBackend>>>,
    fan_nzxt: Arc<Mutex<Option<NzxtFanBackend>>>,
    fan_pawnio: Arc<Mutex<Option<PawnIoFanBackend>>>,
}

fn resolve_plugins_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if rgb_core::win_os::is_dir_writable(dir) {
                return dir.join("plugins");
            }
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("rgb4all").join("plugins");
    }
    PathBuf::from("plugins")
}

impl PluginManager {
    pub fn new(engine: Arc<RgbEngine>) -> Arc<Self> {
        let plugins_dir = resolve_plugins_dir();
        let bat_state = BatteryPluginState::load_or_default(&plugins_dir.join("battery.json"));
        let fan_cfg = FanPluginConfig::load_or_default(&plugins_dir.join("fan.json"));
        let init_snap = FanDashboardSnapshot {
            config: fan_cfg.clone(),
            ..Default::default()
        };

        Arc::new(Self {
            plugins_dir,
            engine,
            battery: Arc::new(Mutex::new(bat_state)),
            battery_task: Mutex::new(None),
            fan_cfg: Arc::new(RwLock::new(fan_cfg)),
            fan_snap: Arc::new(RwLock::new(init_snap)),
            fan_task: Mutex::new(None),
            fan_suspended: Arc::new(AtomicBool::new(false)),
            fan_nvapi: Arc::new(Mutex::new(None)),
            fan_nzxt: Arc::new(Mutex::new(None)),
            fan_pawnio: Arc::new(Mutex::new(None)),
        })
    }

    pub fn summary(&self) -> PluginsSummary {
        let bat = self.battery.lock().unwrap_or_else(|e| e.into_inner());
        let fan = self.fan_cfg.read().unwrap_or_else(|e| e.into_inner());
        PluginsSummary {
            battery_installed: bat.config.installed,
            battery_enabled: bat.config.enabled,
            fan_installed: fan.installed,
            fan_enabled: fan.enabled,
            fan_active_control: fan.active_control,
        }
    }

    pub fn start_installed_workers(self: &Arc<Self>) {
        let sum = self.summary();
        if sum.battery_installed && sum.battery_enabled {
            self.spawn_battery_worker();
        }
        if sum.fan_installed && sum.fan_enabled {
            self.spawn_fan_worker();
        }
        start_power_and_ctrl_hooks(Arc::clone(self));
    }

    // ---- Battery Plugin API ----

    pub fn battery_snapshot(&self) -> BatteryDashboardSnapshot {
        self.battery
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .snapshot()
    }

    pub async fn install_battery(self: &Arc<Self>) -> BatteryDashboardSnapshot {
        {
            let mut st = self.battery.lock().unwrap_or_else(|e| e.into_inner());
            st.config.installed = true;
            st.config.enabled = true;
            let _ = st.save(&self.plugins_dir.join("battery.json"));
        }
        self.spawn_battery_worker();
        self.refresh_battery().await
    }

    pub fn uninstall_battery(&self) -> BatteryDashboardSnapshot {
        if let Some(h) = self
            .battery_task
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            h.abort();
        }
        let mut st = self.battery.lock().unwrap_or_else(|e| e.into_inner());
        st.config.installed = false;
        let _ = st.save(&self.plugins_dir.join("battery.json"));
        st.snapshot()
    }

    pub fn update_battery_config(self: &Arc<Self>, patch: BatteryPluginConfigPatch) -> BatteryDashboardSnapshot {
        let (active, snap) = {
            let mut st = self.battery.lock().unwrap_or_else(|e| e.into_inner());
            patch.apply_to(&mut st.config);
            let _ = st.save(&self.plugins_dir.join("battery.json"));
            (st.config.installed && st.config.enabled, st.snapshot())
        };
        if active {
            self.spawn_battery_worker();
        } else if let Some(h) = self
            .battery_task
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            h.abort();
        }
        snap
    }

    pub async fn refresh_battery(&self) -> BatteryDashboardSnapshot {
        let eng = Arc::clone(&self.engine);
        let samples = tokio::task::spawn_blocking(move || collect_battery_samples(&eng))
            .await
            .unwrap_or_default();
        let mut st = self.battery.lock().unwrap_or_else(|e| e.into_inner());
        st.apply_samples(samples, now_epoch_sec());
        let _ = st.save(&self.plugins_dir.join("battery.json"));
        st.snapshot()
    }

    pub fn tray_battery_summary(&self) -> Option<String> {
        let st = self.battery.lock().unwrap_or_else(|e| e.into_inner());
        if !st.config.installed || !st.config.enabled || !st.config.show_in_tray_tooltip {
            return None;
        }
        let parts: Vec<String> = st
            .devices
            .iter()
            .filter_map(|d| d.percent.map(|p| format!("{}: {}%", d.name, p)))
            .take(3)
            .collect();
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" · "))
        }
    }

    fn spawn_battery_worker(self: &Arc<Self>) {
        let mut guard = self.battery_task.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = guard.take() {
            old.abort();
        }
        let mgr = Arc::clone(self);
        let handle = tokio::spawn(async move {
            loop {
                let (active, interval_sec) = {
                    let st = mgr.battery.lock().unwrap_or_else(|e| e.into_inner());
                    (
                        st.config.installed && st.config.enabled,
                        st.config.poll_interval_sec.clamp(15, 600),
                    )
                };
                if !active {
                    break;
                }
                let _ = mgr.refresh_battery().await;
                tokio::time::sleep(Duration::from_secs(interval_sec as u64)).await;
            }
        })
        .abort_handle();
        *guard = Some(handle);
    }

    // ---- Fan Control Plugin API ----

    pub fn fan_snapshot(&self) -> FanDashboardSnapshot {
        self.fan_snap
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub async fn install_fan(self: &Arc<Self>) -> FanDashboardSnapshot {
        if is_pawnio_driver_installed() {
            if let Err(e) = ensure_pawnio_modules(&self.plugins_dir).await {
                tracing::warn!("PawnIO module download note: {}", e);
            }
        }
        {
            let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
            cfg.installed = true;
            cfg.enabled = true;
            let _ = cfg.save(&self.plugins_dir.join("fan.json"));
        }
        self.spawn_fan_worker();
        tokio::time::sleep(Duration::from_millis(350)).await;
        let has_curves = !self.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).curves.is_empty();
        if !has_curves {
            return self.apply_fan_preset(FanPreset::ExtraSilent);
        }
        self.fan_snapshot()
    }

    pub fn apply_fan_preset(self: &Arc<Self>, preset: FanPreset) -> FanDashboardSnapshot {
        let snap_now = self.fan_snapshot();
        let ctrls: Vec<(String, String, String)> = snap_now
            .control_cards
            .iter()
            .map(|c| (c.id.clone(), c.nickname.clone(), c.backend.clone()))
            .collect();
        let updated_cfg = {
            let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
            apply_preset(&mut cfg, preset, &snap_now.temp_sensors, &snap_now.fan_sensors, &ctrls);
            let _ = cfg.save(&self.plugins_dir.join("fan.json"));
            cfg.clone()
        };
        let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
        snap.config = updated_cfg;
        snap.clone()
    }

    pub fn uninstall_fan(&self) -> FanDashboardSnapshot {
        self.stop_fan_worker_and_restore();
        let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
        cfg.installed = false;
        cfg.active_control = false;
        let _ = cfg.save(&self.plugins_dir.join("fan.json"));
        let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
        snap.config = cfg.clone();
        snap.clone()
    }

    pub fn update_fan_config(self: &Arc<Self>, patch: FanPluginConfigPatch) -> FanDashboardSnapshot {
        let (was_active, now_installed_enabled, now_active_ctrl) = {
            let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
            let prev = cfg.active_control;
            patch.apply_to(&mut cfg);
            let _ = cfg.save(&self.plugins_dir.join("fan.json"));
            (prev, cfg.installed && cfg.enabled, cfg.active_control)
        };
        if was_active && !now_active_ctrl {
            self.restore_all_hardware_auto();
        }
        if now_installed_enabled {
            if self
                .fan_task
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .is_none()
            {
                self.spawn_fan_worker();
            }
        } else {
            self.stop_fan_worker_and_restore();
        }
        let cfg = self.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
        let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
        snap.config = cfg;
        snap.clone()
    }

    pub fn import_fancontrol(self: &Arc<Self>, raw_json: &str) -> Result<FanDashboardSnapshot> {
        let imported = parse_fancontrol_json(raw_json)?;
        {
            let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
            *cfg = imported;
            let _ = cfg.save(&self.plugins_dir.join("fan.json"));
        }
        self.restore_all_hardware_auto();
        self.spawn_fan_worker();
        Ok(self.fan_snapshot())
    }

    pub fn reset_fan_auto(&self) -> FanDashboardSnapshot {
        {
            let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
            cfg.active_control = false;
            let _ = cfg.save(&self.plugins_dir.join("fan.json"));
        }
        self.restore_all_hardware_auto();
        let cfg = self.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
        let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
        snap.config = cfg;
        snap.clone()
    }

    pub fn restore_all_hardware_auto(&self) {
        if let Some(ref mut nv) = *self.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) {
            nv.restore_all_auto();
        }
        if let Some(ref mut pio) = *self.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) {
            pio.restore_all_auto();
        }
    }

    pub fn on_suspend(&self) {
        self.fan_suspended.store(true, Ordering::SeqCst);
        self.restore_all_hardware_auto();
        tracing::info!("Power suspend: restored all controlled fans to BIOS/Auto");
    }

    pub fn on_resume(self: &Arc<Self>) {
        let mgr = Arc::clone(self);
        let delay = self
            .fan_cfg
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .wake_resume_delay_sec
            .clamp(1, 15);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(delay as u64));
            if let Some(ref mut pio) = *mgr.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) {
                pio.reinit_after_wake(&mgr.plugins_dir);
            }
            mgr.fan_suspended.store(false, Ordering::SeqCst);
            tracing::info!("Power resume: re-initialized fan hardware after {delay}s");
        });
    }

    pub fn shutdown_failsafe(&self) {
        self.stop_fan_worker_and_restore();
        let bat = self.battery.lock().unwrap_or_else(|e| e.into_inner());
        let _ = bat.save(&self.plugins_dir.join("battery.json"));
        let fan = self.fan_cfg.read().unwrap_or_else(|e| e.into_inner());
        let _ = fan.save(&self.plugins_dir.join("fan.json"));
    }

    fn stop_fan_worker_and_restore(&self) {
        if let Some(h) = self
            .fan_task
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            h.abort();
        }
        self.restore_all_hardware_auto();
        *self.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *self.fan_nzxt.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *self.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    fn spawn_fan_worker(self: &Arc<Self>) {
        let mut guard = self.fan_task.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = guard.take() {
            old.abort();
        }
        let mgr = Arc::clone(self);
        let handle = tokio::spawn(async move {
            let plugins_dir = mgr.plugins_dir.clone();
            let mut evaluator = FanEvaluator::default();

            // Initialize hardware backends once on blocking thread
            let init_cfg = mgr.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
            let (nv_opt, nz_opt, pio_opt) = tokio::task::spawn_blocking(move || {
                let nv = if init_cfg.enable_nvapi {
                    NvApiFanBackend::open().ok()
                } else {
                    None
                };
                let nz = if init_cfg.enable_nzxt {
                    let hids = rgb_hid::enumerate_hid_devices();
                    NzxtFanBackend::discover_first(&hids)
                } else {
                    None
                };
                let pio = if init_cfg.enable_pawnio && is_pawnio_driver_installed() {
                    Some(PawnIoFanBackend::open(&plugins_dir))
                } else {
                    None
                };
                (nv, nz, pio)
            })
            .await
            .unwrap_or((None, None, None));

            *mgr.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) = nv_opt;
            *mgr.fan_nzxt.lock().unwrap_or_else(|e| e.into_inner()) = nz_opt;
            *mgr.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) = pio_opt;

            let mut last_tick = std::time::Instant::now();
            loop {
                let cfg = mgr.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
                if !cfg.installed || !cfg.enabled {
                    break;
                }
                let dt = last_tick.elapsed().as_secs_f32().clamp(0.1, 5.0);
                last_tick = std::time::Instant::now();
                let suspended = mgr.fan_suspended.load(Ordering::SeqCst);
                let lhm = mgr.engine.lhm();

                let mgr_poll = Arc::clone(&mgr);
                let cfg_poll = cfg.clone();
                let (temps, fans, controls, backends) = tokio::task::spawn_blocking(move || {
                    let mut all_temps = Vec::new();
                    let mut all_fans = Vec::new();
                    let mut all_ctrls = Vec::new();
                    let mut bstat = HardwareBackendStatus {
                        pawnio_installed: is_pawnio_driver_installed(),
                        ..Default::default()
                    };

                    if let Some(ref mut nv) = *mgr_poll.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) {
                        bstat.nvapi_ready = true;
                        let (t, f) = nv.poll_sensors();
                        all_temps.extend(t);
                        all_fans.extend(f);
                        all_ctrls.extend(nv.control_descriptors());
                    }
                    if let Some(ref nz) = *mgr_poll.fan_nzxt.lock().unwrap_or_else(|e| e.into_inner()) {
                        bstat.nzxt_ready = true;
                        let (t, f) = nz.poll_sensors();
                        all_temps.extend(t);
                        all_fans.extend(f);
                        all_ctrls.extend(nz.control_descriptors());
                    }
                    if let Some(ref pio) = *mgr_poll.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) {
                        bstat.pawnio_cpu_ready = pio.cpu_ready();
                        bstat.pawnio_superio_ready = pio.superio_ready();
                        bstat.superio_chip_name = pio.chip_name().map(str::to_string);
                        let (t, f) = pio.poll_sensors();
                        all_temps.extend(t);
                        all_fans.extend(f);
                        all_ctrls.extend(pio.control_descriptors());
                    }
                    if let Some(cpu_c) = lhm.cpu_temp_c {
                        bstat.lhm_bridge_ready = true;
                        if !all_temps.iter().any(|t| t.id.contains("/intelcpu/")) {
                            all_temps.push(TempSensorSnap {
                                id: "/intelcpu/0/temperature/1".into(),
                                name: "CPU Package (LHM)".into(),
                                source: "LHM".into(),
                                temp_c: Some(cpu_c),
                            });
                        }
                    }
                    if let Some(gpu_c) = lhm.gpu_temp_c {
                        bstat.lhm_bridge_ready = true;
                        if !all_temps.iter().any(|t| t.id.contains("NVApiWrapper")) {
                            all_temps.push(TempSensorSnap {
                                id: "NVApiWrapper/gpu0/sensor/0".into(),
                                name: "GPU Core (LHM)".into(),
                                source: "LHM".into(),
                                temp_c: Some(gpu_c),
                            });
                        }
                    }
                    if !cfg_poll.active_control {
                        bstat.note = Some("Read-Only Monitoring (Safe Mode)".into());
                    }
                    (all_temps, all_fans, all_ctrls, bstat)
                })
                .await
                .unwrap_or_default();

                let (actions, snap) =
                    evaluator.step(dt, &cfg, &temps, &fans, &controls, backends, suspended);
                *mgr.fan_snap.write().unwrap_or_else(|e| e.into_inner()) = snap;

                if !actions.is_empty() {
                    let mgr_act = Arc::clone(&mgr);
                    let zero_rpm = cfg.zero_rpm_override;
                    let _ = tokio::task::spawn_blocking(move || {
                        for act in actions {
                            match act {
                                HardwareAction::SetPwm { control_id, pct } => {
                                    apply_hw_pwm(&mgr_act, &control_id, pct, zero_rpm);
                                }
                                HardwareAction::RestoreAuto { control_id } => {
                                    restore_hw_auto(&mgr_act, &control_id);
                                }
                            }
                        }
                    })
                    .await;
                }

                tokio::time::sleep(Duration::from_millis(cfg.poll_interval_ms.clamp(250, 5000))).await;
            }
        })
        .abort_handle();
        *guard = Some(handle);
    }
}

fn parse_trailing_index(id: &str) -> Option<usize> {
    id.rsplit('/').next()?.parse::<usize>().ok()
}

fn apply_hw_pwm(mgr: &PluginManager, control_id: &str, pct: f32, zero_rpm_override: bool) {
    let Some(idx) = parse_trailing_index(control_id) else {
        return;
    };
    let low = control_id.to_ascii_lowercase();
    if low.starts_with("nvapiwrapper/") {
        if let Some(ref mut nv) = *mgr.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) {
            let _ = nv.set_duty(idx, pct, zero_rpm_override);
        }
    } else if low.starts_with("/usbhid/1e71/") {
        if let Some(ref nz) = *mgr.fan_nzxt.lock().unwrap_or_else(|e| e.into_inner()) {
            let _ = nz.set_duty(idx, pct);
        }
    } else if low.starts_with("/lpc/") {
        if let Some(ref mut pio) = *mgr.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) {
            let _ = pio.set_duty(idx, pct);
        }
    }
}

fn restore_hw_auto(mgr: &PluginManager, control_id: &str) {
    let Some(idx) = parse_trailing_index(control_id) else {
        return;
    };
    let low = control_id.to_ascii_lowercase();
    if low.starts_with("nvapiwrapper/") {
        if let Some(ref mut nv) = *mgr.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) {
            let _ = nv.restore_auto(idx);
        }
    } else if low.starts_with("/lpc/") {
        if let Some(ref mut pio) = *mgr.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) {
            let _ = pio.restore_auto(idx);
        }
    }
}

#[cfg(windows)]
static GLOBAL_PLUGINS: std::sync::OnceLock<Arc<PluginManager>> = std::sync::OnceLock::new();

#[cfg(windows)]
unsafe extern "system" fn console_ctrl_handler(_ctrl_type: u32) -> i32 {
    if let Some(mgr) = GLOBAL_PLUGINS.get() {
        mgr.shutdown_failsafe();
    }
    0
}

#[cfg(windows)]
unsafe extern "system" fn power_wnd_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, WM_ENDSESSION, WM_POWERBROADCAST, WM_QUERYENDSESSION,
    };
    const PBT_APMSUSPEND: usize = 0x0004;
    const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;

    if msg == WM_POWERBROADCAST {
        if let Some(mgr) = GLOBAL_PLUGINS.get() {
            if wparam == PBT_APMSUSPEND {
                mgr.on_suspend();
            } else if wparam == PBT_APMRESUMEAUTOMATIC {
                mgr.on_resume();
            }
        }
        return 1;
    }
    if msg == WM_QUERYENDSESSION || msg == WM_ENDSESSION {
        if let Some(mgr) = GLOBAL_PLUGINS.get() {
            mgr.shutdown_failsafe();
        }
        return 1;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn start_power_and_ctrl_hooks(mgr: Arc<PluginManager>) {
    #[cfg(windows)]
    {
        if GLOBAL_PLUGINS.set(mgr).is_err() {
            return;
        }
        unsafe {
            windows_sys::Win32::System::Console::SetConsoleCtrlHandler(
                Some(console_ctrl_handler),
                1,
            );
        }
        std::thread::spawn(|| unsafe {
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                CreateWindowExW, DispatchMessageW, GetMessageW, RegisterClassW, TranslateMessage,
                MSG, WNDCLASSW,
            };
            let class_name: Vec<u16> = OsStr::new("rgb4allPowerWatcher")
                .encode_wide()
                .chain(Some(0))
                .collect();
            let wc = WNDCLASSW {
                lpfnWndProc: Some(power_wnd_proc),
                lpszClassName: class_name.as_ptr(),
                ..std::mem::zeroed()
            };
            RegisterClassW(&wc);
            let _hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                class_name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = mgr;
    }
}
