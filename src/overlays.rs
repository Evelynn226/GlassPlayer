// The main WebView owns the controls and the sidebar. Clip that WebView to
// their union while the sidebar is over video, keeping mpv's HWND rectangular.
use crate::backdrop::{Rect, Regions};
use serde_json::Value;
use tao::window::Window;
use windows_sys::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};
use wry::{WebView, WebViewExtWindows};

#[derive(Default)]
pub struct Overlays {
    pub stage: Rect,
    pub regions: Regions,
    pub bar: i32,
    scale: f64,
}

fn set_region(view: &WebView, region: HRGN) {
    unsafe {
        if SetWindowRgn(view.hwnd().0, region, 1) == 0 && !region.is_null() {
            DeleteObject(region);
        }
    }
}

impl Overlays {
    pub fn layout(&mut self, win: &Window, video: isize, web: &WebView, card: &WebView, v: &Value) {
        let client = win.inner_size();
        let scale = win.scale_factor();
        let stage = serde_json::from_value::<Rect>(v["value"].clone())
            .map(|r| crate::placement::video_rect(r, client, scale))
            .unwrap_or_default();
        let [x, y, w, h] = stage;
        let region = |key: &str| {
            serde_json::from_value::<Rect>(v[key].clone())
                .ok()
                .filter(|[l, t, a, b]| {
                    *l >= 0
                        && *t >= 0
                        && *a > 0
                        && *b > 0
                        && l.saturating_add(*a) <= w
                        && t.saturating_add(*b) <= h
                })
        };
        let info = region("info");
        let side = region("side");
        let bar = v["bar"].as_i64().unwrap_or_default().clamp(0, i64::from(h)) as i32;
        let floating = bar > 0 || side.is_some();
        let was_floating = self.bar > 0 || self.regions[1].is_some();
        let moved = self.stage != stage || self.scale != scale;
        let [old_info, old_side] = self.regions;
        let diameter = |r: f64| (2. * r * scale).round() as i32;
        unsafe {
            if floating {
                if moved || old_side != side || self.bar != bar {
                    let clip = CreateRectRgn(0, 0, client.width as i32, client.height as i32);
                    let hole = CreateRectRgn(x, y + bar, x + w, y + h);
                    CombineRgn(clip, clip, hole, RGN_DIFF);
                    DeleteObject(hole);
                    if let Some([l, t, a, b]) = side {
                        let d = diameter(14.);
                        let pane =
                            CreateRoundRectRgn(x + l, y + t, x + l + a + 1, y + t + b + 1, d, d);
                        CombineRgn(clip, clip, pane, RGN_OR);
                        DeleteObject(pane);
                    }
                    set_region(web, clip);
                }
            } else if was_floating {
                set_region(web, std::ptr::null_mut());
            }
            if moved || floating != was_floating {
                if w == 0 {
                    ShowWindow(video as _, SW_HIDE);
                } else {
                    let after = if floating {
                        web.hwnd().0
                    } else if old_info.is_some() {
                        card.hwnd().0
                    } else {
                        HWND_TOP
                    };
                    SetWindowPos(
                        video as _,
                        after,
                        x,
                        y,
                        w,
                        h,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
            }
            if let Some([l, t, a, b]) = info {
                if moved || info != old_info || floating != was_floating {
                    let _ = card.set_bounds(wry::Rect {
                        position: wry::dpi::PhysicalPosition::new(x + l, y + t).into(),
                        size: wry::dpi::PhysicalSize::new(a as u32, b as u32).into(),
                    });
                    let d = diameter(11.);
                    set_region(card, CreateRoundRectRgn(0, 0, a + 1, b + 1, d, d));
                    SetWindowPos(
                        card.hwnd().0,
                        if floating { web.hwnd().0 } else { HWND_TOP },
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                    if old_info.is_none() {
                        let _ = card.set_visible(true);
                    }
                }
            } else if old_info.is_some() {
                let _ = card.set_visible(false);
                let _ = web.focus();
            }
        }
        self.bar = bar;
        self.stage = stage;
        self.regions = [info, side];
        self.scale = scale;
    }
}

// The pointer can cross the video HWND, the card or either WebView without a
// mouse-leave event. Only forward transitions across the two hover thresholds.
pub fn watch_top(h: isize, proxy: tao::event_loop::EventLoopProxy<crate::Msg>) {
    std::thread::spawn(move || {
        use windows_sys::Win32::Foundation::{POINT, RECT};
        let mut over = false;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(45));
            let mut pt = POINT::default();
            let mut bounds = RECT::default();
            let win = h as _;
            let next = unsafe {
                if IsWindow(win) == 0 {
                    return;
                }
                let dpi = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(win) as i32;
                IsWindowVisible(win) != 0
                    && IsIconic(win) == 0
                    && GetCursorPos(&mut pt) != 0
                    && GetAncestor(WindowFromPoint(pt), GA_ROOT) == win
                    && ScreenToClient(win, &mut pt) != 0
                    && GetClientRect(win, &mut bounds) != 0
                    && pt.x >= 0
                    && pt.x < bounds.right
                    && pt.y >= 0
                    && pt.y * 96 < (if over { 56 } else { 16 }) * dpi
            };
            if next != over {
                over = next;
                if proxy
                    .send_event(crate::Msg::Send(
                        serde_json::json!({"event":"topHover","over":over}),
                    ))
                    .is_err()
                {
                    return;
                }
            }
        }
    });
}
