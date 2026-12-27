//! Share one video sample between the two floating panels. mpv owns
//! the reply until the next wait_event. No frame or path is written to disk.
use crate::mpv::{Event, Handle, Mpv};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    ffi::{CStr, c_char},
    ptr::null,
    time::{Duration, Instant},
};

#[repr(C)]
struct Node {
    value: Data,
    format: i32,
}
#[repr(C)]
union Data {
    number: i64,
    bytes: *const Bytes,
    map: *const Map,
    text: *const c_char,
}
#[repr(C)]
struct Map {
    count: i32,
    values: *const Node,
    keys: *const *const c_char,
}
#[repr(C)]
struct Bytes {
    data: *const u8,
    len: usize,
}

struct Frame<'a> {
    width: usize,
    height: usize,
    stride: usize,
    pixels: &'a [u8],
    red: usize,
}
impl Frame<'_> {
    fn read(e: &Event) -> Option<Frame<'_>> {
        if e.id != 5 || e.error < 0 {
            return None;
        }
        // MPV_EVENT_COMMAND_REPLY contains an mpv_event_command whose first field
        // is the result node. Only accept the documented 8-bit packed formats.
        unsafe {
            let node = e.data.cast::<Node>().as_ref()?;
            if node.format != 8 {
                return None;
            }
            let map = node.value.map.as_ref()?;
            let field = |key: &str, format| {
                for i in 0..map.count as usize {
                    let name = CStr::from_ptr(*map.keys.add(i));
                    let n = &*map.values.add(i);
                    if name.to_bytes() == key.as_bytes() && n.format == format {
                        return Some(n);
                    }
                }
                None
            };
            let number = |k| usize::try_from(field(k, 4)?.value.number).ok();
            let width = number("w")?;
            let height = number("h")?;
            let stride = number("stride")?;
            let bytes = field("data", 9)?.value.bytes.as_ref()?;
            let red = match CStr::from_ptr(field("format", 1)?.value.text).to_bytes() {
                b"bgr0" | b"bgra" => 2,
                b"rgb0" | b"rgba" => 0,
                _ => return None,
            };
            if width == 0
                || height == 0
                || width.checked_mul(4)? > stride
                || height.checked_mul(stride)? > bytes.len
                || bytes.data.is_null()
            {
                return None;
            }
            Some(Frame {
                width,
                height,
                stride,
                red,
                pixels: std::slice::from_raw_parts(bytes.data, bytes.len),
            })
        }
    }
    fn sample(&self, [left, top, w, h]: [i32; 4], [x0, y0, width, height]: Rect) -> String {
        // 32 x 40 cells, each averaged from a 4 x 4 subgrid. Preserve letterboxing.
        let mut rgb = Vec::with_capacity(32 * 40 * 3);
        let coord = |i: i32, n: i32, len: i32, start: i32, extent: i32, pixels: usize| {
            let x = (i as f64 + 0.5) * len as f64 / n as f64 - start as f64;
            let t = x / extent as f64;
            (0.0..1.0)
                .contains(&t)
                .then_some((t * pixels as f64) as usize)
        };
        for row in 0..40 {
            for col in 0..32 {
                let mut sum = [0u16; 3];
                for j in 0..4 {
                    let Some(y) = coord(row * 4 + j, 160, height, top - y0, h, self.height) else {
                        continue;
                    };
                    for i in 0..4 {
                        let Some(x) = coord(col * 4 + i, 128, width, left - x0, w, self.width)
                        else {
                            continue;
                        };
                        let p = &self.pixels[y * self.stride + x * 4..];
                        for (s, k) in sum.iter_mut().zip([self.red, 1, 2 - self.red]) {
                            *s += p[k] as u16
                        }
                    }
                }
                rgb.extend(sum.map(|v| (v / 16) as u8));
            }
        }
        STANDARD.encode(rgb)
    }
}

pub type Rect = [i32; 4];
pub type Regions = [Option<Rect>; 2];
pub type Samples = [Option<String>; 2];

#[derive(Default)]
pub struct Backdrop {
    regions: Regions,
    revision: u64,
    busy: bool,
    next: Option<Instant>,
    last: String,
}
impl Backdrop {
    // Resizing the player can move the letterbox even when the card stays put.
    pub fn viewport_changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.last.clear();
    }
    pub fn resize(&mut self, regions: Regions) {
        if self.regions != regions {
            self.regions = regions;
            self.viewport_changed();
            if regions == [None; 2] {
                crate::vfg::backdrop(&mut []);
            }
        }
    }
    pub fn reset(&mut self) {
        crate::vfg::backdrop(&mut []);
        self.viewport_changed();
        self.next = None;
    }
    pub fn request(&mut self, m: &Mpv, pts: &str, native: bool) -> Option<Samples> {
        if self.regions == [None; 2] {
            return None;
        }
        if self.busy
            || pts.is_empty()
            || self.last == pts
            || self.next.is_some_and(|t| Instant::now() < t)
        {
            return None;
        }
        if native {
            let mut pixels = vec![0; 160 * 90 * 4];
            if crate::vfg::backdrop(&mut pixels) {
                let frame = Frame {
                    width: 160,
                    height: 90,
                    stride: 640,
                    red: 0,
                    pixels: &pixels,
                };
                self.last = pts.to_string();
                return Some(self.sample(&frame, Self::video_rect(m)?));
            }
            return None;
        }
        let args = [c"screenshot-raw".as_ptr(), c"video".as_ptr(), null()];
        unsafe {
            type Command = unsafe extern "C" fn(Handle, u64, *const *const c_char) -> i32;
            if let Ok(command) = m.symbol::<Command>(c"mpv_command_async") {
                self.busy = command(m.handle, self.revision, args.as_ptr()) >= 0;
            }
        }
        self.next = Some(Instant::now() + Duration::from_millis(200));
        self.last = pts.to_string();
        None
    }
    pub fn reply(&mut self, m: &Mpv, e: &Event) -> Option<Samples> {
        self.busy = false;
        if self.revision != e.user {
            return None;
        }
        let frame = Frame::read(e)?;
        Some(self.sample(&frame, Self::video_rect(m)?))
    }
    fn sample(&self, frame: &Frame<'_>, video: Rect) -> Samples {
        self.regions
            .map(|region| region.map(|rect| frame.sample(video, rect)))
    }
    fn video_rect(m: &Mpv) -> Option<[i32; 4]> {
        let prop = |key: &str| m.get(&format!("osd-dimensions/{key}")).parse::<i32>().ok();
        let left = prop("ml")?;
        let top = prop("mt")?;
        let w = prop("w")? - left - prop("mr")?;
        let h = prop("h")? - top - prop("mb")?;
        if w <= 0 || h <= 0 {
            return None;
        }
        Some([left, top, w, h])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crop_preserves_letterbox_and_channel_order() {
        let f = Frame {
            width: 1,
            height: 1,
            stride: 4,
            pixels: &[30, 20, 10, 0],
            red: 2,
        };
        let b = STANDARD
            .decode(f.sample([0, 50, 100, 50], [0, 0, 100, 100]))
            .unwrap();
        assert_eq!(&b[..3], &[0, 0, 0]);
        assert_eq!(&b[32 * 60..32 * 60 + 3], &[10, 20, 30]);
    }

    #[test]
    fn separate_regions_share_a_frame() {
        let f = Frame {
            width: 2,
            height: 1,
            stride: 8,
            pixels: &[255, 0, 0, 0, 0, 255, 0, 0],
            red: 0,
        };
        let mut b = Backdrop::default();
        b.resize([Some([0, 10, 50, 80]), Some([50, 10, 50, 80])]);
        let [a, z] = b.sample(&f, [0, 10, 100, 80]);
        assert_eq!(
            STANDARD.decode(a.unwrap()).unwrap(),
            [255, 0, 0].repeat(1280)
        );
        assert_eq!(
            STANDARD.decode(z.unwrap()).unwrap(),
            [0, 255, 0].repeat(1280)
        );
        b.resize([None, Some([80, 0, 20, 10])]);
        let [a, z] = b.sample(&f, [0, 10, 100, 80]);
        assert!(a.is_none());
        assert_eq!(STANDARD.decode(z.unwrap()).unwrap(), vec![0; 3840]);
    }
}
