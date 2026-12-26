use crate::types::RgbColor;

/// Sample a BGRA8888 frame using a lightweight 32x18 grid, weighting outer border pixels
/// higher for natural desktop ambient lighting while preserving pure black on dark screens.
pub fn sample_ambience_bgra(bgra: &[u8], width: usize, height: usize, stride_bytes: usize) -> RgbColor {
    if width == 0 || height == 0 || stride_bytes < width * 4 || bgra.len() < height * stride_bytes {
        return RgbColor::BLACK;
    }

    let cols = width.clamp(1, 32);
    let rows = height.clamp(1, 18);
    let mut sum_r: u64 = 0;
    let mut sum_g: u64 = 0;
    let mut sum_b: u64 = 0;
    let mut total_w: u64 = 0;

    for gy in 0..rows {
        let y = (gy * height) / rows + (height / (rows * 2));
        let y = y.min(height - 1);
        let row_off = y * stride_bytes;
        let is_edge_y = gy < 3 || gy >= rows.saturating_sub(3);

        for gx in 0..cols {
            let x = (gx * width) / cols + (width / (cols * 2));
            let x = x.min(width - 1);
            let off = row_off + x * 4;
            if off + 3 >= bgra.len() {
                continue;
            }
            let b = bgra[off] as u64;
            let g = bgra[off + 1] as u64;
            let r = bgra[off + 2] as u64;

            let is_edge_x = gx < 4 || gx >= cols.saturating_sub(4);
            let w: u64 = if is_edge_x || is_edge_y { 2 } else { 1 };
            sum_r += r * w;
            sum_g += g * w;
            sum_b += b * w;
            total_w += w;
        }
    }

    if total_w == 0 {
        return RgbColor::BLACK;
    }
    RgbColor::new(
        (sum_r / total_w).min(255) as u8,
        (sum_g / total_w).min(255) as u8,
        (sum_b / total_w).min(255) as u8,
    )
}

/// Smooth temporal transition so rapid scene cuts don't strobe LEDs.
pub fn smooth_ambience_color(prev: RgbColor, target: RgbColor, speed: f32) -> RgbColor {
    let alpha = (0.14 * speed.clamp(0.1, 5.0)).clamp(0.04, 0.92);
    prev.lerp(target, alpha)
}

#[cfg(windows)]
mod win {
    use super::sample_ambience_bgra;
    use crate::types::RgbColor;
    use libloading::Library;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
        SelectObject, SetStretchBltMode, StretchBlt, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        COLORONCOLOR, DIB_RGB_COLORS, HBITMAP, HDC, SRCCOPY,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    };

    const GDI_W: i32 = 32;
    const GDI_H: i32 = 18;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const IID_IDXGIDEVICE: Guid = Guid {
        data1: 0x54ec_77fa,
        data2: 0x1377,
        data3: 0x44e6,
        data4: [0x8c, 0x32, 0x88, 0xfd, 0x5f, 0x44, 0xc8, 0x4c],
    };
    const IID_IDXGI_OUTPUT1: Guid = Guid {
        data1: 0x00cd_dea8,
        data2: 0x939b,
        data3: 0x4b83,
        data4: [0xa3, 0x40, 0xa6, 0x85, 0x22, 0x66, 0x66, 0xcc],
    };
    const IID_ID3D11_TEXTURE2D: Guid = Guid {
        data1: 0x6f15_aaf2,
        data2: 0xd208,
        data3: 0x4e89,
        data4: [0x9a, 0xb4, 0x48, 0x95, 0x35, 0xd3, 0x4f, 0x9c],
    };

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct DxgiSampleDesc {
        count: u32,
        quality: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct D3d11Texture2dDesc {
        width: u32,
        height: u32,
        mip_levels: u32,
        array_size: u32,
        format: u32,
        sample_desc: DxgiSampleDesc,
        usage: u32,
        bind_flags: u32,
        cpu_access_flags: u32,
        misc_flags: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct D3d11MappedSubresource {
        p_data: *mut u8,
        row_pitch: u32,
        depth_pitch: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct DxgiOutduplPointerPosition {
        position: Point,
        visible: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct DxgiOutduplFrameInfo {
        last_present_time: i64,
        last_mouse_update_time: i64,
        accumulated_frames: u32,
        rects_coalesced: i32,
        protected_content_masked_out: i32,
        pointer_position: DxgiOutduplPointerPosition,
        total_metadata_buffer_size: u32,
        pointer_shape_buffer_size: u32,
    }

    struct ComPtr(*mut c_void);
    unsafe impl Send for ComPtr {}
    unsafe impl Sync for ComPtr {}

    impl ComPtr {
        #[inline]
        unsafe fn vtbl(&self) -> *const *const c_void {
            *(self.0 as *const *const *const c_void)
        }

        #[inline]
        unsafe fn method<T: Copy>(&self, idx: usize) -> T {
            let ptr = *self.vtbl().add(idx);
            std::mem::transmute_copy(&ptr)
        }

        unsafe fn query_interface(&self, iid: &Guid) -> Option<ComPtr> {
            let func: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 =
                self.method(0);
            let mut out: *mut c_void = null_mut();
            let hr = func(self.0, iid, &mut out);
            if hr >= 0 && !out.is_null() {
                Some(ComPtr(out))
            } else {
                None
            }
        }
    }

    impl Drop for ComPtr {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let release: unsafe extern "system" fn(*mut c_void) -> u32 = self.method(2);
                    let _ = release(self.0);
                }
                self.0 = null_mut();
            }
        }
    }

    type D3d11CreateDeviceFn = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *mut c_void,
        u32,
        *const u32,
        u32,
        u32,
        *mut *mut c_void,
        *mut u32,
        *mut *mut c_void,
    ) -> i32;

    const DXGI_ERROR_WAIT_TIMEOUT: i32 = 0x887A_0027_u32 as i32;
    const DXGI_FORMAT_B8G8R8A8_UNORM: u32 = 87;
    const D3D11_USAGE_STAGING: u32 = 3;
    const D3D11_CPU_ACCESS_READ: u32 = 0x0002_0000;
    const D3D11_MAP_READ: u32 = 1;
    const D3D_DRIVER_TYPE_HARDWARE: u32 = 1;
    const D3D11_SDK_VERSION: u32 = 7;

    // Keep d3d11.dll pinned for process lifetime so COM Release() never executes inside an unloaded module.
    static D3D11_LIB: std::sync::OnceLock<Option<Library>> = std::sync::OnceLock::new();

    struct DxgiDuplicator {
        // Strict reverse-creation drop order: staging -> dupl -> context -> device.
        staging: Option<(ComPtr, u32, u32)>,
        dupl: ComPtr,
        context: ComPtr,
        device: ComPtr,
        last_color: RgbColor,
    }

    impl DxgiDuplicator {
        fn try_new() -> Option<Self> {
            unsafe {
                let lib = D3D11_LIB
                    .get_or_init(|| Library::new("d3d11.dll").ok())
                    .as_ref()?;
                let create_fn: libloading::Symbol<D3d11CreateDeviceFn> =
                    lib.get(b"D3D11CreateDevice\0").ok()?;
                let levels = [0xB000u32, 0xA100u32, 0xA000u32];
                let mut dev_raw: *mut c_void = null_mut();
                let mut ctx_raw: *mut c_void = null_mut();
                let hr = create_fn(
                    null_mut(),
                    D3D_DRIVER_TYPE_HARDWARE,
                    null_mut(),
                    0x20, // D3D11_CREATE_DEVICE_BGRA_SUPPORT
                    levels.as_ptr(),
                    levels.len() as u32,
                    D3D11_SDK_VERSION,
                    &mut dev_raw,
                    null_mut(),
                    &mut ctx_raw,
                );
                if hr < 0 || dev_raw.is_null() || ctx_raw.is_null() {
                    return None;
                }
                let device = ComPtr(dev_raw);
                let context = ComPtr(ctx_raw);

                let dxgi_dev = device.query_interface(&IID_IDXGIDEVICE)?;
                let get_adapter: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                    dxgi_dev.method(7);
                let mut adapter_raw: *mut c_void = null_mut();
                if get_adapter(dxgi_dev.0, &mut adapter_raw) < 0 || adapter_raw.is_null() {
                    return None;
                }
                let adapter = ComPtr(adapter_raw);

                let enum_outputs: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
                    adapter.method(7);
                let mut output_raw: *mut c_void = null_mut();
                if enum_outputs(adapter.0, 0, &mut output_raw) < 0 || output_raw.is_null() {
                    return None;
                }
                let output = ComPtr(output_raw);
                let output1 = output.query_interface(&IID_IDXGI_OUTPUT1)?;

                let dup_out: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32 =
                    output1.method(22);
                let mut dupl_raw: *mut c_void = null_mut();
                if dup_out(output1.0, device.0, &mut dupl_raw) < 0 || dupl_raw.is_null() {
                    return None;
                }
                let dupl = ComPtr(dupl_raw);
                tracing::info!("ScreenAmbience: DXGI Desktop Duplication active");
                Some(Self {
                    staging: None,
                    dupl,
                    context,
                    device,
                    last_color: RgbColor::BLACK,
                })
            }
        }

        fn capture(&mut self) -> Result<RgbColor, i32> {
            unsafe {
                let acquire: unsafe extern "system" fn(
                    *mut c_void,
                    u32,
                    *mut DxgiOutduplFrameInfo,
                    *mut *mut c_void,
                ) -> i32 = self.dupl.method(8);
                let release_frame: unsafe extern "system" fn(*mut c_void) -> i32 = self.dupl.method(14);

                let mut info = DxgiOutduplFrameInfo::default();
                let mut res_raw: *mut c_void = null_mut();
                let hr = acquire(self.dupl.0, 0, &mut info, &mut res_raw);
                if hr == DXGI_ERROR_WAIT_TIMEOUT {
                    return Ok(self.last_color);
                }
                if hr < 0 || res_raw.is_null() {
                    return Err(hr);
                }

                let desktop_res = ComPtr(res_raw);
                let Some(tex) = desktop_res.query_interface(&IID_ID3D11_TEXTURE2D) else {
                    drop(desktop_res);
                    let _ = release_frame(self.dupl.0);
                    return Err(-1);
                };

                let get_desc: unsafe extern "system" fn(*mut c_void, *mut D3d11Texture2dDesc) =
                    tex.method(10);
                let mut desc = D3d11Texture2dDesc::default();
                get_desc(tex.0, &mut desc);

                if desc.format != DXGI_FORMAT_B8G8R8A8_UNORM || desc.width == 0 || desc.height == 0 {
                    drop(tex);
                    drop(desktop_res);
                    let _ = release_frame(self.dupl.0);
                    return Err(-2);
                }

                let need_new_staging = match &self.staging {
                    Some((_, w, h)) => *w != desc.width || *h != desc.height,
                    None => true,
                };
                if need_new_staging {
                    let mut st_desc = desc;
                    st_desc.mip_levels = 1;
                    st_desc.array_size = 1;
                    st_desc.sample_desc = DxgiSampleDesc { count: 1, quality: 0 };
                    st_desc.usage = D3D11_USAGE_STAGING;
                    st_desc.bind_flags = 0;
                    st_desc.cpu_access_flags = D3D11_CPU_ACCESS_READ;
                    st_desc.misc_flags = 0;

                    let create_tex: unsafe extern "system" fn(
                        *mut c_void,
                        *const D3d11Texture2dDesc,
                        *const c_void,
                        *mut *mut c_void,
                    ) -> i32 = self.device.method(5);
                    let mut st_raw: *mut c_void = null_mut();
                    let hr_st = create_tex(self.device.0, &st_desc, null(), &mut st_raw);
                    if hr_st < 0 || st_raw.is_null() {
                        drop(tex);
                        drop(desktop_res);
                        let _ = release_frame(self.dupl.0);
                        return Err(hr_st);
                    }
                    self.staging = Some((ComPtr(st_raw), desc.width, desc.height));
                }

                let Some((ref st_tex, w, h)) = self.staging else {
                    drop(tex);
                    drop(desktop_res);
                    let _ = release_frame(self.dupl.0);
                    return Err(-3);
                };

                let copy_res: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) =
                    self.context.method(47);
                copy_res(self.context.0, st_tex.0, tex.0);
                // Always release desktop texture & resource BEFORE calling ReleaseFrame().
                drop(tex);
                drop(desktop_res);
                let _ = release_frame(self.dupl.0);

                let map_fn: unsafe extern "system" fn(
                    *mut c_void,
                    *mut c_void,
                    u32,
                    u32,
                    u32,
                    *mut D3d11MappedSubresource,
                ) -> i32 = self.context.method(14);
                let unmap_fn: unsafe extern "system" fn(*mut c_void, *mut c_void, u32) =
                    self.context.method(15);

                let mut mapped = D3d11MappedSubresource {
                    p_data: null_mut(),
                    row_pitch: 0,
                    depth_pitch: 0,
                };
                let hr_map = map_fn(self.context.0, st_tex.0, 0, D3D11_MAP_READ, 0, &mut mapped);
                if hr_map < 0 || mapped.p_data.is_null() {
                    return Err(hr_map);
                }

                let byte_len = (h as usize) * (mapped.row_pitch as usize);
                let slice = std::slice::from_raw_parts(mapped.p_data, byte_len);
                let color = sample_ambience_bgra(slice, w as usize, h as usize, mapped.row_pitch as usize);
                unmap_fn(self.context.0, st_tex.0, 0);
                self.last_color = color;
                Ok(color)
            }
        }
    }

    struct GdiSampler {
        mem_dc: HDC,
        bmp: HBITMAP,
        old_obj: *mut c_void,
        bits: *mut u8,
    }
    unsafe impl Send for GdiSampler {}
    unsafe impl Sync for GdiSampler {}

    impl GdiSampler {
        fn new() -> Option<Self> {
            unsafe {
                let screen_dc = GetDC(null_mut());
                let mem_dc = CreateCompatibleDC(screen_dc);
                ReleaseDC(null_mut(), screen_dc);
                if mem_dc.is_null() {
                    return None;
                }
                let mut bmi: BITMAPINFO = std::mem::zeroed();
                bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                bmi.bmiHeader.biWidth = GDI_W;
                bmi.bmiHeader.biHeight = -GDI_H;
                bmi.bmiHeader.biPlanes = 1;
                bmi.bmiHeader.biBitCount = 32;
                bmi.bmiHeader.biCompression = BI_RGB;

                let mut bits: *mut c_void = null_mut();
                let bmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                if bmp.is_null() || bits.is_null() {
                    DeleteDC(mem_dc);
                    return None;
                }
                let old_obj = SelectObject(mem_dc, bmp);
                SetStretchBltMode(mem_dc, COLORONCOLOR);
                tracing::info!("ScreenAmbience: GDI 32x18 downscale sampler active");
                Some(Self {
                    mem_dc,
                    bmp,
                    old_obj,
                    bits: bits as *mut u8,
                })
            }
        }

        fn capture(&mut self) -> RgbColor {
            unsafe {
                let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
                let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
                let w = GetSystemMetrics(SM_CXSCREEN).max(1);
                let h = GetSystemMetrics(SM_CYSCREEN).max(1);
                let screen_dc = GetDC(null_mut());
                if screen_dc.is_null() {
                    return RgbColor::BLACK;
                }
                let ok = StretchBlt(
                    self.mem_dc,
                    0,
                    0,
                    GDI_W,
                    GDI_H,
                    screen_dc,
                    x,
                    y,
                    w,
                    h,
                    SRCCOPY,
                );
                ReleaseDC(null_mut(), screen_dc);
                if ok == 0 {
                    return RgbColor::BLACK;
                }
                let len = (GDI_W as usize) * (GDI_H as usize) * 4;
                let buf = std::slice::from_raw_parts(self.bits, len);
                sample_ambience_bgra(buf, GDI_W as usize, GDI_H as usize, (GDI_W as usize) * 4)
            }
        }
    }

    impl Drop for GdiSampler {
        fn drop(&mut self) {
            unsafe {
                if !self.old_obj.is_null() {
                    SelectObject(self.mem_dc, self.old_obj);
                }
                if !self.bmp.is_null() {
                    DeleteObject(self.bmp);
                }
                if !self.mem_dc.is_null() {
                    DeleteDC(self.mem_dc);
                }
            }
        }
    }

    pub struct ScreenSampler {
        dxgi: Option<DxgiDuplicator>,
        gdi: Option<GdiSampler>,
        dxgi_failures: u8,
    }

    impl Default for ScreenSampler {
        fn default() -> Self {
            Self::new()
        }
    }

    impl ScreenSampler {
        pub fn new() -> Self {
            let dxgi = DxgiDuplicator::try_new();
            let gdi = if dxgi.is_none() { GdiSampler::new() } else { None };
            Self {
                dxgi,
                gdi,
                dxgi_failures: 0,
            }
        }

        pub fn sample(&mut self) -> RgbColor {
            if let Some(ref mut dx) = self.dxgi {
                match dx.capture() {
                    Ok(c) => {
                        self.dxgi_failures = 0;
                        return c;
                    }
                    Err(hr) => {
                        self.dxgi_failures = self.dxgi_failures.saturating_add(1);
                        if self.dxgi_failures >= 3 {
                            tracing::debug!(
                                "ScreenAmbience: DXGI err 0x{:08X}, falling back to GDI 32x18",
                                hr as u32
                            );
                            self.dxgi = None;
                            self.gdi = GdiSampler::new();
                        }
                    }
                }
            }
            if let Some(ref mut g) = self.gdi {
                return g.capture();
            }
            RgbColor::BLACK
        }
    }
}

#[cfg(not(windows))]
mod non_win {
    use crate::types::RgbColor;
    pub struct ScreenSampler;
    impl Default for ScreenSampler {
        fn default() -> Self {
            Self::new()
        }
    }

    impl ScreenSampler {
        pub fn new() -> Self {
            Self
        }
        pub fn sample(&mut self) -> RgbColor {
            RgbColor::BLACK
        }
    }
}

#[cfg(windows)]
pub use win::ScreenSampler;

#[cfg(not(windows))]
pub use non_win::ScreenSampler;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_ambience_bgra_averages_solid_and_edges() {
        let w = 32usize;
        let h = 18usize;
        let mut buf = vec![0u8; w * h * 4];
        for px in buf.as_chunks_mut::<4>().0 {
            px[0] = 255; // B
            px[1] = 128; // G
            px[2] = 10;  // R
            px[3] = 255; // A
        }
        let c = sample_ambience_bgra(&buf, w, h, w * 4);
        assert_eq!(c, RgbColor::new(10, 128, 255));
    }

    #[test]
    fn sample_ambience_handles_empty_or_short_buffer() {
        assert_eq!(sample_ambience_bgra(&[], 32, 18, 128), RgbColor::BLACK);
        assert_eq!(sample_ambience_bgra(&[0; 10], 0, 0, 0), RgbColor::BLACK);
    }

    #[test]
    fn smooth_ambience_interpolates_gradually() {
        let next = smooth_ambience_color(RgbColor::BLACK, RgbColor::new(200, 100, 0), 1.0);
        assert!(next.r > 0 && next.r < 100);
        assert!(next.g > 0 && next.g < 50);
    }
}
