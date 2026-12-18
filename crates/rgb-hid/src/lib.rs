use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HidDeviceInfo {
    pub path: String,
    pub vid: u16,
    pub pid: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub input_report_len: u16,
    pub output_report_len: u16,
    pub feature_report_len: u16,
    pub product_string: Option<String>,
    pub manufacturer_string: Option<String>,
}

#[cfg(windows)]
mod win {
    use super::HidDeviceInfo;
    use anyhow::{bail, Context, Result};
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
        SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
        SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
    };
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetFeature, HidD_GetHidGuid,
        HidD_GetManufacturerString, HidD_GetPreparsedData, HidD_GetProductString,
        HidD_SetFeature, HidD_SetOutputReport, HidP_GetCaps, HIDD_ATTRIBUTES, HIDP_CAPS,
        HIDP_STATUS_SUCCESS, PHIDP_PREPARSED_DATA,
    };
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, HANDLE,
        INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, ReadFile, WriteFile, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_OVERLAPPED,
        FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::IO::{CancelIo, GetOverlappedResult, OVERLAPPED};
    use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    fn bail_err(msg: &str) -> Result<usize> {
        bail!("{}", msg)
    }

    fn utf16_buf_to_string(buf: &[u16]) -> Option<String> {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        if len == 0 {
            return None;
        }
        let s = String::from_utf16_lossy(&buf[..len]).trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    }

    pub fn enumerate_hid_devices() -> Vec<HidDeviceInfo> {
        let mut results = Vec::new();
        unsafe {
            let mut guid = std::mem::zeroed();
            HidD_GetHidGuid(&mut guid);
            let dev_info = SetupDiGetClassDevsW(
                &guid,
                null(),
                null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            );
            if dev_info == INVALID_HANDLE_VALUE as isize {
                return results;
            }

            let mut idx = 0u32;
            loop {
                let mut if_data: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
                if_data.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
                if SetupDiEnumDeviceInterfaces(dev_info, null(), &guid, idx, &mut if_data) == 0 {
                    break;
                }
                idx += 1;

                let mut req_size = 0u32;
                SetupDiGetDeviceInterfaceDetailW(
                    dev_info,
                    &if_data,
                    null_mut(),
                    0,
                    &mut req_size,
                    null_mut(),
                );
                if req_size == 0 {
                    continue;
                }

                let mut buf = vec![0u8; req_size as usize];
                let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                (*detail).cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;

                if SetupDiGetDeviceInterfaceDetailW(
                    dev_info,
                    &if_data,
                    detail,
                    req_size,
                    null_mut(),
                    null_mut(),
                ) == 0
                {
                    continue;
                }

                let path_ptr = (*detail).DevicePath.as_ptr();
                let mut len = 0usize;
                while *path_ptr.add(len) != 0 {
                    len += 1;
                }
                let path = String::from_utf16_lossy(std::slice::from_raw_parts(path_ptr, len));

                if let Some(info) = probe_hid_path(&path) {
                    results.push(info);
                }
            }
            SetupDiDestroyDeviceInfoList(dev_info);
        }
        results
    }

    fn probe_hid_path(path: &str) -> Option<HidDeviceInfo> {
        let wide = to_wide(path);
        unsafe {
            // Query metadata without requesting read/write access first so exclusive mice/keyboards still enumerate
            let handle = CreateFileW(
                wide.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            );
            if handle == INVALID_HANDLE_VALUE {
                return None;
            }

            let mut attrs: HIDD_ATTRIBUTES = std::mem::zeroed();
            attrs.Size = std::mem::size_of::<HIDD_ATTRIBUTES>() as u32;
            if HidD_GetAttributes(handle, &mut attrs) == 0 {
                CloseHandle(handle);
                return None;
            }

            let mut preparsed: PHIDP_PREPARSED_DATA = 0;
            let (mut usage_page, mut usage, mut in_len, mut out_len, mut feat_len) =
                (0u16, 0u16, 0u16, 0u16, 0u16);
            if HidD_GetPreparsedData(handle, &mut preparsed) != 0 && preparsed != 0 {
                let mut caps: HIDP_CAPS = std::mem::zeroed();
                if HidP_GetCaps(preparsed, &mut caps) == HIDP_STATUS_SUCCESS {
                    usage_page = caps.UsagePage;
                    usage = caps.Usage;
                    in_len = caps.InputReportByteLength;
                    out_len = caps.OutputReportByteLength;
                    feat_len = caps.FeatureReportByteLength;
                }
                HidD_FreePreparsedData(preparsed);
            }

            let mut prod_buf = [0u16; 128];
            let product_string = if HidD_GetProductString(
                handle,
                prod_buf.as_mut_ptr() as *mut _,
                (prod_buf.len() * 2) as u32,
            ) != 0
            {
                utf16_buf_to_string(&prod_buf)
            } else {
                None
            };

            let mut mfg_buf = [0u16; 128];
            let manufacturer_string = if HidD_GetManufacturerString(
                handle,
                mfg_buf.as_mut_ptr() as *mut _,
                (mfg_buf.len() * 2) as u32,
            ) != 0
            {
                utf16_buf_to_string(&mfg_buf)
            } else {
                None
            };

            CloseHandle(handle);

            Some(HidDeviceInfo {
                path: path.to_string(),
                vid: attrs.VendorID,
                pid: attrs.ProductID,
                usage_page,
                usage,
                input_report_len: in_len,
                output_report_len: out_len,
                feature_report_len: feat_len,
                product_string,
                manufacturer_string,
            })
        }
    }

    pub struct HidDevice {
        handle: HANDLE,
        pub info: HidDeviceInfo,
    }

    unsafe impl Send for HidDevice {}
    unsafe impl Sync for HidDevice {}

    impl Drop for HidDevice {
        fn drop(&mut self) {
            unsafe {
                if self.handle != INVALID_HANDLE_VALUE && !self.handle.is_null() {
                    CloseHandle(self.handle);
                }
            }
        }
    }

    impl HidDevice {
        pub fn open(info: HidDeviceInfo) -> Result<Self> {
            let wide = to_wide(&info.path);
            let handle = unsafe {
                CreateFileW(
                    wide.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    null(),
                    OPEN_EXISTING,
                    FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED,
                    null_mut(),
                )
            };
            if handle == INVALID_HANDLE_VALUE {
                // Fallback to write-only if read is blocked
                let handle_wo = unsafe {
                    CreateFileW(
                        wide.as_ptr(),
                        GENERIC_WRITE,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        null(),
                        OPEN_EXISTING,
                        FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED,
                        null_mut(),
                    )
                };
                if handle_wo == INVALID_HANDLE_VALUE {
                    let err = unsafe { GetLastError() };
                    bail!("CreateFileW failed for {} (win32 err {})", info.path, err);
                }
                return Ok(Self {
                    handle: handle_wo,
                    info,
                });
            }
            Ok(Self { handle, info })
        }

        pub fn write_report(&self, data: &[u8]) -> Result<usize> {
            let mut written = 0u32;
            let event = unsafe { CreateEventW(null(), 1, 0, null()) };
            let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
            ov.hEvent = event;
            let ok = unsafe {
                WriteFile(
                    self.handle,
                    data.as_ptr(),
                    data.len() as u32,
                    &mut written,
                    &mut ov,
                )
            };
            let res = if ok != 0 {
                Ok(written as usize)
            } else {
                let err = unsafe { GetLastError() };
                if err == ERROR_IO_PENDING {
                    let w = unsafe { WaitForSingleObject(event, 200) };
                    if w == WAIT_OBJECT_0 {
                        let mut xfer = 0u32;
                        if unsafe { GetOverlappedResult(self.handle, &ov, &mut xfer, 0) } != 0 {
                            Ok(xfer as usize)
                        } else {
                            Err(anyhow::anyhow!("GetOverlappedResult write failed"))
                        }
                    } else {
                        unsafe {
                            CancelIo(self.handle);
                            let mut dummy = 0u32;
                            let _ = GetOverlappedResult(self.handle, &ov, &mut dummy, 1);
                        }
                        Err(anyhow::anyhow!("WriteFile timed out"))
                    }
                } else {
                    Err(anyhow::anyhow!("WriteFile failed (win32 err {})", err))
                }
            };
            if !event.is_null() {
                unsafe { CloseHandle(event) };
            }
            if res.is_err() {
                // Fallback to HidD_SetOutputReport
                let ok2 = unsafe {
                    HidD_SetOutputReport(self.handle, data.as_ptr() as *mut _, data.len() as u32)
                };
                if ok2 != 0 {
                    return Ok(data.len());
                }
            }
            res
        }

        pub fn read_report_timeout(&self, buf: &mut [u8], timeout_ms: u32) -> Result<usize> {
            let mut read = 0u32;
            let event = unsafe { CreateEventW(null(), 1, 0, null()) };
            let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
            ov.hEvent = event;
            let ok = unsafe {
                ReadFile(
                    self.handle,
                    buf.as_mut_ptr(),
                    buf.len() as u32,
                    &mut read,
                    &mut ov,
                )
            };
            let res = if ok != 0 {
                Ok(read as usize)
            } else {
                let err = unsafe { GetLastError() };
                if err == ERROR_IO_PENDING {
                    let w = unsafe { WaitForSingleObject(event, timeout_ms) };
                    if w == WAIT_OBJECT_0 {
                        let mut xfer = 0u32;
                        if unsafe { GetOverlappedResult(self.handle, &ov, &mut xfer, 0) } != 0 {
                            Ok(xfer as usize)
                        } else {
                            bail_err("GetOverlappedResult read failed")
                        }
                    } else {
                        unsafe {
                            CancelIo(self.handle);
                            let mut dummy = 0u32;
                            let _ = GetOverlappedResult(self.handle, &ov, &mut dummy, 1);
                        }
                        bail_err("ReadFile timed out")
                    }
                } else {
                    Err(anyhow::anyhow!("ReadFile failed (win32 err {})", err))
                }
            };
            if !event.is_null() {
                unsafe { CloseHandle(event) };
            }
            res
        }

        pub fn read_report(&self, buf: &mut [u8]) -> Result<usize> {
            self.read_report_timeout(buf, 200)
        }

        pub fn send_feature_report(&self, data: &[u8]) -> Result<()> {
            let ok = unsafe {
                HidD_SetFeature(self.handle, data.as_ptr() as *mut _, data.len() as u32)
            };
            if ok == 0 {
                let err = unsafe { GetLastError() };
                bail!("HidD_SetFeature failed (win32 err {})", err);
            }
            Ok(())
        }

        pub fn get_feature_report(&self, buf: &mut [u8]) -> Result<()> {
            let ok = unsafe {
                HidD_GetFeature(self.handle, buf.as_mut_ptr() as *mut _, buf.len() as u32)
            };
            if ok == 0 {
                let err = unsafe { GetLastError() };
                bail!("HidD_GetFeature failed (win32 err {})", err);
            }
            Ok(())
        }

        pub fn write_padded(&self, payload: &[u8]) -> Result<usize> {
            let target_len = (self.info.output_report_len as usize).max(payload.len());
            let mut buf = vec![0u8; target_len];
            let n = payload.len().min(buf.len());
            buf[..n].copy_from_slice(&payload[..n]);
            self.write_report(&buf)
                .with_context(|| format!("write_padded {:04X}:{:04X}", self.info.vid, self.info.pid))
        }
    }
}

#[cfg(not(windows))]
mod stub {
    use super::HidDeviceInfo;
    use anyhow::{bail, Result};

    pub fn enumerate_hid_devices() -> Vec<HidDeviceInfo> {
        Vec::new()
    }

    pub struct HidDevice {
        pub info: HidDeviceInfo,
    }

    impl HidDevice {
        pub fn open(_info: HidDeviceInfo) -> Result<Self> {
            bail!("HID only supported on Windows")
        }
        pub fn write_report(&self, _data: &[u8]) -> Result<usize> {
            bail!("HID only supported on Windows")
        }
        pub fn read_report(&self, _buf: &mut [u8]) -> Result<usize> {
            bail!("HID only supported on Windows")
        }
        pub fn read_report_timeout(&self, _buf: &mut [u8], _timeout_ms: u32) -> Result<usize> {
            bail!("HID only supported on Windows")
        }
        pub fn send_feature_report(&self, _data: &[u8]) -> Result<()> {
            bail!("HID only supported on Windows")
        }
        pub fn get_feature_report(&self, _buf: &mut [u8]) -> Result<()> {
            bail!("HID only supported on Windows")
        }
        pub fn write_padded(&self, _payload: &[u8]) -> Result<usize> {
            bail!("HID only supported on Windows")
        }
    }
}

#[cfg(windows)]
pub use win::{enumerate_hid_devices, HidDevice};

#[cfg(not(windows))]
pub use stub::{enumerate_hid_devices, HidDevice};
