//! Click-through highlights for Explorer's native navigation controls.
use super::*;
use std::sync::mpsc::{self, Receiver};
use windows::Win32::{
    System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
    UI::Accessibility::*,
};

type Fields = [RECT; 3];

fn measure(bridge: HWND) -> windows::core::Result<Fields> {
    unsafe {
        let ui: IUIAutomation2 = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
        ui.SetConnectionTimeout(150)?;
        ui.SetTransactionTimeout(150)?;
        let root = ui.ElementFromHandle(bridge)?;
        let mut fields = Fields::default();
        for (rect, name) in fields.iter_mut().zip(["NavigationCommands", "PART_AutoSuggestBox", "FileExplorerSearchBox"]) {
            let condition = ui.CreatePropertyCondition(UIA_AutomationIdPropertyId, &name.into())?;
            *rect = root.FindFirst(TreeScope_Descendants, &condition)?.CurrentBoundingRectangle()?;
            let mut pt = POINT { x: rect.left, y: rect.top };
            ScreenToClient(bridge, &mut pt).ok()?;
            *rect = RECT { left: pt.x, top: pt.y, right: pt.x + rect.right - rect.left, bottom: pt.y + rect.bottom - rect.top };
        }
        Ok(fields)
    }
}

#[derive(Default)]
pub(super) struct Toolbar {
    key: Option<(isize, i32, i32, u32)>,
    pending: Option<Receiver<Option<Fields>>>,
    fields: Option<Fields>,
    pub(super) window: isize,
    retries: u8,
    hover: Option<RECT>,
}

impl Drop for Toolbar {
    fn drop(&mut self) {
        let h = hwnd(self.window);
        if self.window != 0 && wins::pid(h) == std::process::id() {
            unsafe {
                let _ = DestroyWindow(h);
            }
        }
    }
}

impl Toolbar {
    pub(super) fn update(&mut self, bridge: Option<HWND>) -> bool {
        let Some(parent) = bridge else {
            *self = Self::default();
            return false;
        };
        let mut r = RECT::default();
        if unsafe { GetClientRect(parent, &mut r) }.is_err() {
            return false;
        }
        let dpi = unsafe { GetDpiForWindow(parent) };
        let key = (id(parent), r.right, r.bottom, dpi);
        if self.key != Some(key) {
            *self = Self::default();
            self.key = Some(key);
        }
        if self.fields.is_none() && self.pending.is_none() && self.retries < 3 && (400..=12000).contains(&r.right) && (60..=600).contains(&r.bottom) {
            self.retries += 1;
            let (tx, rx) = mpsc::channel();
            self.pending = Some(rx);
            let handle = id(parent);
            util::thread("explorer-fields", move || {
                let _ = tx.send(measure(hwnd(handle)).ok());
            });
            return true;
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => return true,
                Ok(Some(fields)) => self.fields = layout(fields, r.right, r.bottom),
                _ => {}
            }
            self.pending = None;
        }
        let Some(fields) = self.fields else { return false };
        let mut pt = POINT::default();
        unsafe {
            let Ok(owner) = GetParent(parent) else { return false };
            let mut offset = POINT::default();
            if !ClientToScreen(parent, &mut offset).as_bool() || !ScreenToClient(owner, &mut offset).as_bool() {
                return false;
            }
            let inside = GetForegroundWindow() == owner && GetCursorPos(&mut pt).is_ok() && ScreenToClient(parent, &mut pt).as_bool() && pt.x >= 0 && pt.x < r.right && pt.y >= 0 && pt.y < r.bottom;
            let hover = if inside { highlight(fields, pt) } else { None };
            if self.window != 0 && GetParent(hwnd(self.window)).ok() != Some(owner) {
                *self = Self::default();
                return false;
            }
            if self.window == 0 || self.hover != hover {
                let top = fields[0].top;
                let height = fields[0].bottom - top;
                if self.window == 0 {
                    let flags = WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_NOPARENTNOTIFY;
                    let Ok(layer) = CreateWindowExW(flags, w!("Static"), w!(""), WS_CHILD, 0, top, r.right, height, Some(owner), None, None, None) else {
                        self.fields = None;
                        return false;
                    };
                    self.window = id(layer);
                }
                let layer = hwnd(self.window);
                if !paint(layer, r.right, height, fields, hover) {
                    *self = Self::default();
                    return false;
                }
                self.hover = hover;
                if SetWindowPos(layer, Some(HWND_TOP), offset.x, offset.y + top, r.right, height, SWP_NOACTIVATE | SWP_SHOWWINDOW).is_err() {
                    *self = Self::default();
                    return false;
                }
            }
            inside
        }
    }
}

fn layout(mut f: Fields, width: i32, height: i32) -> Option<Fields> {
    if f.iter().any(|r| r.left < 0 || r.top < 0 || r.right > width || r.bottom > height || r.right <= r.left || r.bottom <= r.top) {
        return None;
    }
    let [nav, address, search] = f;
    let h = address.bottom - address.top;
    if !(20..=144).contains(&h)
        || (address.top - search.top).abs() > 1
        || (address.bottom - search.bottom).abs() > 1
        || nav.top > address.top
        || nav.bottom < address.bottom
        || nav.right > address.left + 1
        || search.left - address.right < h / 6
    {
        return None;
    }
    let pad = h / 16;
    f[0].left += pad * 3;
    f[0].right = address.left - 5 * pad;
    for a in &mut f {
        a.top = address.top - pad;
        a.bottom = address.bottom + pad;
        a.left -= pad;
        a.right += pad;
        if a.top < 0 || a.bottom > height || a.left < 0 || a.right > width || a.right - a.left < a.bottom - a.top {
            return None;
        }
    }
    Some(f)
}

fn highlight(fields: Fields, pt: POINT) -> Option<RECT> {
    let [nav, address, search] = fields;
    if !(nav.top..nav.bottom).contains(&pt.y) {
        return None;
    }
    for field in [address, search] {
        if (field.left..field.right).contains(&pt.x) {
            return Some(field);
        }
    }
    if !(nav.left..nav.right).contains(&pt.x) {
        return None;
    }
    let step = (nav.right - nav.left) / 4;
    let index = ((pt.x - nav.left) / step).min(3);
    let center = nav.left + (index * 2 + 1) * (nav.right - nav.left) / 8;
    let radius = ((nav.bottom - nav.top) / 2).min(step / 2);
    if (center - pt.x).abs() > radius {
        return None;
    }
    Some(RECT { left: center - radius, right: center + radius, ..nav })
}

fn paint(layer: HWND, width: i32, height: i32, fields: Fields, hover: Option<RECT>) -> bool {
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as _, biWidth: width, biHeight: -height, biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let Ok(bitmap) = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) else { return false };
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            let _ = DeleteObject(bitmap.into());
            return false;
        }
        let old = SelectObject(dc, bitmap.into());
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (width * height) as usize);
        pixels.fill(0);
        let radius = height as f32 * 0.5;
        for a in fields.iter() {
            for y in 0..height {
                let v = (y as f32 + 0.5) / height as f32;
                for x in a.left..a.right {
                    let dx = (radius - ((x - a.left).min(a.right - 1 - x) as f32 + 0.5)).max(0.);
                    let d = radius - dx.hypot((v - 0.5) * height as f32);
                    let edge = (1. - (d - 0.65).abs()).max(0.);
                    let glow = hover.map_or(0., |hot| {
                        let dx = (radius - ((x - hot.left).min(hot.right - 1 - x) as f32 + 0.5)).max(0.);
                        22. * (radius - dx.hypot((v - 0.5) * height as f32)).clamp(0., 1.)
                    });
                    let alpha = ((3. + 21. * (1. - v).powi(4) + glow) * d.clamp(0., 1.) + edge * (30. + 45. * (1. - v) + glow)) as u32;
                    pixels[(y * width + x) as usize] = (alpha << 24) | ((alpha * 88 / 100) << 16) | ((alpha * 94 / 100) << 8) | alpha;
                }
            }
        }
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as _, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as _, ..Default::default() };
        let ok = UpdateLayeredWindow(layer, None, None, Some(&SIZE { cx: width, cy: height }), Some(dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA).is_ok();
        SelectObject(dc, old);
        let _ = DeleteDC(dc);
        let _ = DeleteObject(bitmap.into());
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_overlapping_or_offscreen_fields() {
        let mut f = [RECT { left: 3, top: 38, right: 201, bottom: 86 }, RECT { left: 201, top: 46, right: 649, bottom: 78 }, RECT { left: 657, top: 46, right: 833, bottom: 78 }];
        let r = layout(f, 844, 134).unwrap();
        assert!(r[0].right < r[1].left && r[1].right < r[2].left);
        assert_ne!(highlight(r, POINT { x: 27, y: 60 }), highlight(r, POINT { x: 75, y: 60 }));
        assert_eq!(highlight(r, POINT { x: 340, y: 60 }), Some(r[1]));
        assert_eq!(highlight(r, POINT { x: 340, y: 10 }), None);
        assert!(layout(f, 700, 134).is_none());
        f[2].left = 631;
        assert!(layout(f, 844, 134).is_none());
    }
}
