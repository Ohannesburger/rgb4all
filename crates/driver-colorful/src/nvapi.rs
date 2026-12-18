#![allow(non_snake_case, dead_code)]

use anyhow::{bail, Result};
use libloading::Library;
use std::ffi::CStr;
use std::os::raw::{c_char, c_int, c_void};

const NVAPI_ID_INITIALIZE: u32 = 0x0150_E828;
const NVAPI_ID_ENUM_PHYSICAL_GPUS: u32 = 0xE5AC_921F;
const NVAPI_ID_GPU_GET_FULL_NAME: u32 = 0xCEEE_8E9F;
const NVAPI_ID_GPU_GET_PCI_IDS: u32 = 0x2DDF_B66E;
const NVAPI_ID_I2C_WRITE_EX: u32 = 0x283A_C65A;
const NVAPI_ID_I2C_READ_EX: u32 = 0x4D7B_0709;

type QueryInterfaceFn = unsafe extern "C" fn(u32) -> *const c_void;
type InitializeFn = unsafe extern "C" fn() -> c_int;
type EnumPhysicalGpusFn = unsafe extern "C" fn(*mut *mut c_void, *mut u32) -> c_int;
type GetFullNameFn = unsafe extern "C" fn(*mut c_void, *mut c_char) -> c_int;
type GetPciIdsFn =
    unsafe extern "C" fn(*mut c_void, *mut u32, *mut u32, *mut u32, *mut u32) -> c_int;
type I2cWriteExFn = unsafe extern "C" fn(*mut c_void, *mut NvI2cInfoV3, *mut u32) -> c_int;

#[repr(C)]
pub struct NvI2cInfoV3 {
    pub version: u32,
    pub displayMask: u32,
    pub bIsDDCPort: u8,
    pub i2cDevAddress: u8,
    pub pbI2cRegAddress: *mut u8,
    pub regAddrSize: u32,
    pub pbData: *mut u8,
    pub cbSize: u32,
    pub i2cSpeed: u32,
    pub i2cSpeedKhz: u32,
    pub portId: u8,
    pub bIsPortIdSet: u32,
}

#[derive(Debug, Clone)]
pub struct NvGpuInfo {
    pub name: String,
    pub device_id: u32,
    pub subsys_id: u32,
}

pub struct NvApiContext {
    _lib: Library,
    gpu_handle: *mut c_void,
    i2c_write_ex: Option<I2cWriteExFn>,
    pub gpu_info: NvGpuInfo,
}

unsafe impl Send for NvApiContext {}
unsafe impl Sync for NvApiContext {}

impl NvApiContext {
    pub fn open_first_gpu() -> Result<Self> {
        #[cfg(not(windows))]
        bail!("NVAPI only supported on Windows");

        #[cfg(windows)]
        unsafe {
            let lib = Library::new("nvapi64.dll")?;
            let qi: libloading::Symbol<QueryInterfaceFn> = lib.get(b"nvapi_QueryInterface\0")?;

            let init_ptr = qi(NVAPI_ID_INITIALIZE);
            if init_ptr.is_null() {
                bail!("NvAPI_Initialize not found");
            }
            let init_fn: InitializeFn = std::mem::transmute(init_ptr);
            if init_fn() != 0 {
                bail!("NvAPI_Initialize failed");
            }

            let enum_ptr = qi(NVAPI_ID_ENUM_PHYSICAL_GPUS);
            let enum_fn: EnumPhysicalGpusFn = std::mem::transmute(enum_ptr);
            let mut handles = [std::ptr::null_mut(); 64];
            let mut count = 0u32;
            if enum_fn(handles.as_mut_ptr(), &mut count) != 0 || count == 0 {
                bail!("No NVIDIA physical GPU found");
            }
            let gpu = handles[0];

            let mut name_buf = [0 as c_char; 64];
            let name_ptr = qi(NVAPI_ID_GPU_GET_FULL_NAME);
            let name = if !name_ptr.is_null() {
                let name_fn: GetFullNameFn = std::mem::transmute(name_ptr);
                if name_fn(gpu, name_buf.as_mut_ptr()) == 0 {
                    CStr::from_ptr(name_buf.as_ptr())
                        .to_string_lossy()
                        .trim()
                        .to_string()
                } else {
                    "NVIDIA GPU".into()
                }
            } else {
                "NVIDIA GPU".into()
            };

            let mut dev_id = 0u32;
            let mut sub_id = 0u32;
            let mut rev_id = 0u32;
            let mut ext_id = 0u32;
            let pci_ptr = qi(NVAPI_ID_GPU_GET_PCI_IDS);
            if !pci_ptr.is_null() {
                let pci_fn: GetPciIdsFn = std::mem::transmute(pci_ptr);
                let _ = pci_fn(gpu, &mut dev_id, &mut sub_id, &mut rev_id, &mut ext_id);
            }

            let i2c_ptr = qi(NVAPI_ID_I2C_WRITE_EX);
            let i2c_write_ex = if !i2c_ptr.is_null() {
                Some(std::mem::transmute::<*const c_void, I2cWriteExFn>(i2c_ptr))
            } else {
                None
            };

            Ok(Self {
                _lib: lib,
                gpu_handle: gpu,
                i2c_write_ex,
                gpu_info: NvGpuInfo {
                    name,
                    device_id: dev_id,
                    subsys_id: sub_id,
                },
            })
        }
    }

    pub fn i2c_write_raw(&self, addr_8bit: u8, data: &mut [u8], port_id: Option<u8>) -> Result<()> {
        let Some(write_fn) = self.i2c_write_ex else {
            bail!("NvAPI_I2CWriteEx unavailable");
        };
        let version = (std::mem::size_of::<NvI2cInfoV3>() as u32) | (3 << 16);
        let mut info = NvI2cInfoV3 {
            version,
            displayMask: 0,
            bIsDDCPort: 0,
            i2cDevAddress: addr_8bit,
            pbI2cRegAddress: std::ptr::null_mut(),
            regAddrSize: 0,
            pbData: data.as_mut_ptr(),
            cbSize: data.len() as u32,
            i2cSpeed: 0xFFFF,
            i2cSpeedKhz: 1, // 100 kHz
            portId: port_id.unwrap_or(0),
            bIsPortIdSet: if port_id.is_some() { 1 } else { 0 },
        };
        let mut unknown = 0u32;
        let rc = unsafe { write_fn(self.gpu_handle, &mut info, &mut unknown) };
        if rc != 0 {
            bail!("NvAPI_I2CWriteEx failed with status {}", rc);
        }
        Ok(())
    }
}
