use super::theme::{BLUE, Rgb};
use std::cell::RefCell;
use tiny_skia::{IntSize, Pixmap};

struct CachedArt {
    key: (usize, u64, bool),
    pixmap: Option<Pixmap>,
    accent: Rgb,
}

thread_local! {
    static ART_CACHE: RefCell<Option<CachedArt>> = const { RefCell::new(None) };
}

pub fn cached_artwork(bytes: &[u8], dark_bg: bool) -> (Option<Pixmap>, Rgb) {
    let key = (bytes.len(), hash_bytes(bytes), dark_bg);
    ART_CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        if let Some(hit) = slot.as_ref().filter(|c| c.key == key) {
            return (hit.pixmap.clone(), hit.accent);
        }
        let pixmap = decode_artwork(bytes);
        let accent = pixmap.as_ref().map_or(BLUE, |pm| dominant_accent(pm, dark_bg));
        *slot = Some(CachedArt { key, pixmap: pixmap.clone(), accent });
        (pixmap, accent)
    })
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

pub fn dominant_accent(pm: &Pixmap, dark_bg: bool) -> Rgb {
    let (mut r_sum, mut g_sum, mut b_sum, mut count) = (0u64, 0u64, 0u64, 0u64);
    for px in pm.pixels().iter().step_by(4) {
        let (r, g, b, a) = (px.red(), px.green(), px.blue(), px.alpha());
        if a > 128 && is_vibrant(r, g, b) {
            (r_sum, g_sum, b_sum, count) = (r_sum + r as u64, g_sum + g as u64, b_sum + b as u64, count + 1);
        }
    }
    if count == 0 {
        return BLUE;
    }
    tune_contrast(((r_sum / count) as u8, (g_sum / count) as u8, (b_sum / count) as u8), dark_bg)
}

fn is_vibrant(r: u8, g: u8, b: u8) -> bool {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    max > 45 && (max - min) > 25
}

fn tune_contrast((r, g, b): Rgb, dark_bg: bool) -> Rgb {
    if dark_bg {
        let boost = (140.0 / (r.max(g).max(b).max(1) as f32)).max(1.0);
        return (
            (r as f32 * boost).min(255.0) as u8,
            (g as f32 * boost).min(255.0) as u8,
            (b as f32 * boost).min(255.0) as u8,
        );
    }
    let scale = (150.0 / (r.max(g).max(b).max(1) as f32)).min(1.0);
    ((r as f32 * scale) as u8, (g as f32 * scale) as u8, (b as f32 * scale) as u8)
}

#[cfg(target_os = "macos")]
pub fn decode_artwork(bytes: &[u8]) -> Option<Pixmap> {
    if bytes.is_empty() {
        return None;
    }
    unsafe { macos_decode(bytes) }
}

#[cfg(not(target_os = "macos"))]
pub fn decode_artwork(_bytes: &[u8]) -> Option<Pixmap> {
    None
}

#[cfg(target_os = "macos")]
unsafe fn macos_decode(bytes: &[u8]) -> Option<Pixmap> {
    use std::ptr::null;
    let data = unsafe { CFDataCreate(null(), bytes.as_ptr(), bytes.len() as isize) };
    let src = if data.is_null() { null() } else { unsafe { CGImageSourceCreateWithData(data, null()) } };
    let img = if src.is_null() { null() } else { unsafe { CGImageSourceCreateImageAtIndex(src, 0, null()) } };
    let pix = if img.is_null() { None } else { unsafe { rasterize_cg_image(img) } };
    unsafe { release_cf(&[img, src, data]) };
    pix
}

#[cfg(target_os = "macos")]
unsafe fn rasterize_cg_image(img: *const std::ffi::c_void) -> Option<Pixmap> {
    let w = unsafe { CGImageGetWidth(img) }.clamp(1, 512) as u32;
    let h = unsafe { CGImageGetHeight(img) }.clamp(1, 512) as u32;
    let mut buf = vec![0u8; (w * h * 4) as usize];
    let cs = unsafe { CGColorSpaceCreateDeviceRGB() };
    let ctx = unsafe { CGBitmapContextCreate(buf.as_mut_ptr(), w as usize, h as usize, 8, (w * 4) as usize, cs, 1) };
    if !ctx.is_null() {
        let rect = CGRect { x: 0.0, y: 0.0, w: w as f64, h: h as f64 };
        unsafe { CGContextDrawImage(ctx, rect, img) };
    }
    unsafe { release_cf(&[ctx, cs]) };
    IntSize::from_wh(w, h).and_then(|s| Pixmap::from_vec(buf, s))
}

#[cfg(target_os = "macos")]
unsafe fn release_cf(ptrs: &[*const std::ffi::c_void]) {
    for &p in ptrs {
        if !p.is_null() {
            unsafe { CFRelease(p) };
        }
    }
}

#[cfg(target_os = "macos")]
#[repr(C)]
struct CGRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[cfg(target_os = "macos")]
#[allow(clippy::duplicated_attributes)]
#[link(name = "CoreFoundation", kind = "framework")]
#[link(name = "ImageIO", kind = "framework")]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CFDataCreate(alloc: *const std::ffi::c_void, bytes: *const u8, len: isize) -> *const std::ffi::c_void;
    fn CFRelease(cf: *const std::ffi::c_void);
    fn CGImageSourceCreateWithData(
        data: *const std::ffi::c_void,
        opts: *const std::ffi::c_void,
    ) -> *const std::ffi::c_void;
    fn CGImageSourceCreateImageAtIndex(
        src: *const std::ffi::c_void,
        idx: usize,
        opts: *const std::ffi::c_void,
    ) -> *const std::ffi::c_void;
    fn CGImageGetWidth(img: *const std::ffi::c_void) -> usize;
    fn CGImageGetHeight(img: *const std::ffi::c_void) -> usize;
    fn CGColorSpaceCreateDeviceRGB() -> *const std::ffi::c_void;
    fn CGBitmapContextCreate(
        data: *mut u8,
        w: usize,
        h: usize,
        bpc: usize,
        bpr: usize,
        cs: *const std::ffi::c_void,
        info: u32,
    ) -> *const std::ffi::c_void;
    fn CGContextDrawImage(ctx: *const std::ffi::c_void, rect: CGRect, img: *const std::ffi::c_void);
}
