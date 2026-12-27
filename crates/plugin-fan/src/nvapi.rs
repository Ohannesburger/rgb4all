use crate::{FanSensorSnap, TempSensorSnap};
use anyhow::{bail, Result};

#[cfg(windows)]
mod win_impl {
    use super::*;
    use libloading::Library;
    use std::ffi::CStr;
    use std::os::raw::{c_char, c_int, c_void};

    const NVAPI_ID_INITIALIZE: u32 = 0x0150_E828;
    const NVAPI_ID_ENUM_PHYSICAL_GPUS: u32 = 0xE5AC_921F;
    const NVAPI_ID_GPU_GET_FULL_NAME: u32 = 0xCEEE_8E9F;
    const NVAPI_ID_GPU_GET_THERMAL_SETTINGS: u32 = 0xE364_0A56;
    const NVAPI_ID_GPU_CLIENT_FAN_COOLERS_GET_STATUS: u32 = 0x35AE_D5E8;
    const NVAPI_ID_GPU_CLIENT_FAN_COOLERS_SET_CONTROL: u32 = 0xA589_71A5;

    const MAX_COOLERS: usize = 32;
    const MAX_THERMAL_SENSORS: usize = 3;

    type QueryInterfaceFn = unsafe extern "C" fn(u32) -> *const c_void;
    type InitializeFn = unsafe extern "C" fn() -> c_int;
    type EnumPhysicalGpusFn = unsafe extern "C" fn(*mut *mut c_void, *mut u32) -> c_int;
    type GetFullNameFn = unsafe extern "C" fn(*mut c_void, *mut c_char) -> c_int;
    type GetThermalSettingsFn =
        unsafe extern "C" fn(*mut c_void, u32, *mut NvThermalSettings) -> c_int;
    type FanGetStatusFn =
        unsafe extern "C" fn(*mut c_void, *mut NvFanCoolersStatus) -> c_int;
    type FanSetControlFn =
        unsafe extern "C" fn(*mut c_void, *mut NvFanCoolerControl) -> c_int;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct NvSensor {
        controller: i32,
        default_min_temp: u32,
        default_max_temp: u32,
        current_temp: i32,
        target: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NvThermalSettings {
        version: u32,
        count: u32,
        sensor: [NvSensor; MAX_THERMAL_SENSORS],
    }

    impl Default for NvThermalSettings {
        fn default() -> Self {
            Self {
                version: (std::mem::size_of::<Self>() as u32) | (2 << 16),
                count: 0,
                sensor: [NvSensor::default(); MAX_THERMAL_SENSORS],
            }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct NvFanCoolersStatusItem {
        cooler_id: u32,
        current_rpm: u32,
        current_min_level: u32,
        current_max_level: u32,
        current_level: u32,
        _reserved: [u32; 8],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NvFanCoolersStatus {
        version: u32,
        count: u32,
        _reserved: [u64; 4],
        items: [NvFanCoolersStatusItem; MAX_COOLERS],
    }

    impl Default for NvFanCoolersStatus {
        fn default() -> Self {
            Self {
                version: (std::mem::size_of::<Self>() as u32) | (1 << 16),
                count: 0,
                _reserved: [0; 4],
                items: [NvFanCoolersStatusItem::default(); MAX_COOLERS],
            }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct NvFanCoolerControlItem {
        cooler_id: u32,
        level: u32,
        control_mode: u32, // 0 = Auto, 1 = Manual
        _reserved: [u32; 8],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NvFanCoolerControl {
        version: u32,
        _reserved: u32,
        count: u32,
        _reserved2: [u32; 8],
        items: [NvFanCoolerControlItem; MAX_COOLERS],
    }

    impl Default for NvFanCoolerControl {
        fn default() -> Self {
            Self {
                version: (std::mem::size_of::<Self>() as u32) | (1 << 16),
                _reserved: 0,
                count: 0,
                _reserved2: [0; 8],
                items: [NvFanCoolerControlItem::default(); MAX_COOLERS],
            }
        }
    }

    pub struct NvApiFanBackend {
        _lib: Library,
        gpu_handle: *mut c_void,
        gpu_name: String,
        get_thermal: Option<GetThermalSettingsFn>,
        get_fan_status: Option<FanGetStatusFn>,
        set_fan_control: Option<FanSetControlFn>,
        cooler_ids: Vec<u32>,
        controlled_mask: Vec<bool>,
    }

    unsafe impl Send for NvApiFanBackend {}
    unsafe impl Sync for NvApiFanBackend {}

    impl NvApiFanBackend {
        pub fn open() -> Result<Self> {
            unsafe {
                let lib = Library::new("nvapi64.dll")?;
                let qi: libloading::Symbol<QueryInterfaceFn> =
                    lib.get(b"nvapi_QueryInterface\0")?;
                let init_ptr = qi(NVAPI_ID_INITIALIZE);
                if init_ptr.is_null() {
                    bail!("NvAPI_Initialize not found");
                }
                let init_fn: InitializeFn = std::mem::transmute(init_ptr);
                if init_fn() != 0 {
                    bail!("NvAPI_Initialize failed");
                }
                let enum_ptr = qi(NVAPI_ID_ENUM_PHYSICAL_GPUS);
                if enum_ptr.is_null() {
                    bail!("NvAPI_EnumPhysicalGPUs not found");
                }
                let enum_fn: EnumPhysicalGpusFn = std::mem::transmute(enum_ptr);
                let mut handles = [std::ptr::null_mut(); 64];
                let mut count = 0u32;
                if enum_fn(handles.as_mut_ptr(), &mut count) != 0 || count == 0 {
                    bail!("No NVIDIA GPU detected");
                }
                let gpu = handles[0];
                let name_ptr = qi(NVAPI_ID_GPU_GET_FULL_NAME);
                let gpu_name = if !name_ptr.is_null() {
                    let mut buf = [0 as c_char; 64];
                    let f: GetFullNameFn = std::mem::transmute(name_ptr);
                    if f(gpu, buf.as_mut_ptr()) == 0 {
                        CStr::from_ptr(buf.as_ptr()).to_string_lossy().trim().to_string()
                    } else {
                        "NVIDIA GPU".into()
                    }
                } else {
                    "NVIDIA GPU".into()
                };

                let get_thermal = {
                    let p = qi(NVAPI_ID_GPU_GET_THERMAL_SETTINGS);
                    (!p.is_null()).then(|| std::mem::transmute::<*const c_void, GetThermalSettingsFn>(p))
                };
                let get_fan_status = {
                    let p = qi(NVAPI_ID_GPU_CLIENT_FAN_COOLERS_GET_STATUS);
                    (!p.is_null()).then(|| std::mem::transmute::<*const c_void, FanGetStatusFn>(p))
                };
                let set_fan_control = {
                    let p = qi(NVAPI_ID_GPU_CLIENT_FAN_COOLERS_SET_CONTROL);
                    (!p.is_null()).then(|| std::mem::transmute::<*const c_void, FanSetControlFn>(p))
                };

                let mut backend = Self {
                    _lib: lib,
                    gpu_handle: gpu,
                    gpu_name,
                    get_thermal,
                    get_fan_status,
                    set_fan_control,
                    cooler_ids: Vec::new(),
                    controlled_mask: Vec::new(),
                };
                let _ = backend.poll_sensors();
                Ok(backend)
            }
        }

        pub fn gpu_name(&self) -> &str {
            &self.gpu_name
        }

        pub fn control_descriptors(&self) -> Vec<(String, String, String)> {
            (0..self.cooler_ids.len())
                .map(|i| {
                    (
                        format!("NVApiWrapper/gpu0/control/{i}"),
                        format!("{} Fan {}", self.gpu_name, i + 1),
                        "NVAPI".to_string(),
                    )
                })
                .collect()
        }

        pub fn poll_sensors(&mut self) -> (Vec<TempSensorSnap>, Vec<FanSensorSnap>) {
            let mut temps = Vec::new();
            let mut fans = Vec::new();

            if let Some(f) = self.get_thermal {
                for ver_shift in [2u32, 1u32] {
                    let mut ts = NvThermalSettings {
                        version: (std::mem::size_of::<NvThermalSettings>() as u32) | (ver_shift << 16),
                        ..Default::default()
                    };
                    let rc = unsafe { f(self.gpu_handle, 0, &mut ts) };
                    if rc == 0 && ts.count > 0 {
                        let c = ts.sensor[0].current_temp;
                        if (-20..=130).contains(&c) {
                            temps.push(TempSensorSnap {
                                id: "NVApiWrapper/gpu0/sensor/0".into(),
                                name: format!("{} Core", self.gpu_name),
                                source: "NVAPI".into(),
                                temp_c: Some(c as f32),
                            });
                        }
                        break;
                    }
                }
            }

            if let Some(f) = self.get_fan_status {
                let mut st = NvFanCoolersStatus::default();
                let rc = unsafe { f(self.gpu_handle, &mut st) };
                if rc == 0 && st.count > 0 {
                    let n = (st.count as usize).min(MAX_COOLERS);
                    if self.cooler_ids.len() != n {
                        self.cooler_ids = (0..n).map(|i| st.items[i].cooler_id).collect();
                        self.controlled_mask = vec![false; n];
                    }
                    for (i, item) in st.items.iter().enumerate().take(n) {
                        fans.push(FanSensorSnap {
                            id: format!("NVApiWrapper/gpu0/fan/{i}"),
                            name: format!("{} Fan {}", self.gpu_name, i + 1),
                            rpm: Some(item.current_rpm as f32),
                            duty_pct: Some((item.current_level.min(100)) as f32),
                        });
                    }
                }
            }

            (temps, fans)
        }

        pub fn set_duty(&mut self, cooler_idx: usize, pct: f32, zero_rpm_override: bool) -> Result<()> {
            let Some(set_fn) = self.set_fan_control else {
                bail!("NvAPI_GPU_ClientFanCoolersSetControl unavailable");
            };
            let Some(&cooler_id) = self.cooler_ids.get(cooler_idx) else {
                bail!("Invalid NVAPI cooler index {cooler_idx}");
            };
            let clamped = pct.round().clamp(0.0, 100.0) as u32;
            // Below 30% VBIOS floor: switch to Auto (Zero-RPM) when zero_rpm_override is enabled
            let (mode, level) = if zero_rpm_override && clamped < 30 {
                (0u32, 0u32)
            } else {
                (1u32, clamped.max(30))
            };
            let mut ctrl = NvFanCoolerControl {
                count: 1,
                ..Default::default()
            };
            ctrl.items[0] = NvFanCoolerControlItem {
                cooler_id,
                level,
                control_mode: mode,
                _reserved: [0; 8],
            };
            let rc = unsafe { set_fn(self.gpu_handle, &mut ctrl) };
            if rc != 0 {
                bail!("NVAPI SetControl failed (rc={rc})");
            }
            if let Some(m) = self.controlled_mask.get_mut(cooler_idx) {
                *m = mode == 1;
            }
            Ok(())
        }

        pub fn restore_auto(&mut self, cooler_idx: usize) -> Result<()> {
            let Some(set_fn) = self.set_fan_control else {
                return Ok(());
            };
            let Some(&cooler_id) = self.cooler_ids.get(cooler_idx) else {
                return Ok(());
            };
            let mut ctrl = NvFanCoolerControl {
                count: 1,
                ..Default::default()
            };
            ctrl.items[0] = NvFanCoolerControlItem {
                cooler_id,
                level: 0,
                control_mode: 0,
                _reserved: [0; 8],
            };
            let _ = unsafe { set_fn(self.gpu_handle, &mut ctrl) };
            if let Some(m) = self.controlled_mask.get_mut(cooler_idx) {
                *m = false;
            }
            Ok(())
        }

        pub fn restore_all_auto(&mut self) {
            for i in 0..self.cooler_ids.len() {
                if self.controlled_mask.get(i).copied().unwrap_or(false) {
                    let _ = self.restore_auto(i);
                }
            }
        }
    }

    impl Drop for NvApiFanBackend {
        fn drop(&mut self) {
            self.restore_all_auto();
        }
    }
}

#[cfg(not(windows))]
mod win_impl {
    use super::*;
    pub struct NvApiFanBackend;
    impl NvApiFanBackend {
        pub fn open() -> Result<Self> {
            bail!("NVAPI only supported on Windows")
        }
        pub fn control_descriptors(&self) -> Vec<(String, String, String)> {
            Vec::new()
        }
        pub fn poll_sensors(&mut self) -> (Vec<TempSensorSnap>, Vec<FanSensorSnap>) {
            (Vec::new(), Vec::new())
        }
        pub fn set_duty(&mut self, _cooler_idx: usize, _pct: f32, _zero_rpm_override: bool) -> Result<()> {
            Ok(())
        }
        pub fn restore_auto(&mut self, _cooler_idx: usize) -> Result<()> {
            Ok(())
        }
        pub fn restore_all_auto(&mut self) {}
    }
}

pub use win_impl::NvApiFanBackend;
