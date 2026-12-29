//! Bend a live DWM window image towards a Dock icon. No readback of application pixels.
use super::*;
use windows_numerics::Matrix4x4;

struct Band {
    id: isize,
    visual: Option<IDCompositionVisual3>,
}
impl Drop for Band {
    fn drop(&mut self) {
        unsafe {
            let _ = DwmUnregisterThumbnail(self.id);
        }
    }
}

pub struct Warp {
    bands: Vec<Band>,
    tree: Option<Tree>,
    // In these coordinates the Dock is above or below the source.
    width: i32,
    height: i32,
    sideways: bool,
    modern: bool,
}

fn swap(r: Rect, sideways: bool) -> Rect {
    if sideways {
        rect(r.y, r.x, r.h, r.w)
    } else {
        r
    }
}
fn pixels(r: Rect) -> RECT {
    RECT { left: r.x.round() as i32, top: r.y.round() as i32, right: r.right().round() as i32, bottom: r.bottom().round() as i32 }
}

#[derive(Clone, Copy)]
struct Line {
    x: f32,
    y: f32,
    width: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn line(from: Rect, to: Rect, fraction: f32, t: f32, modern: bool) -> Line {
    // The near edge narrows first. Move all rows along the axis together so they never fold over.
    let lag = if to.cy() < from.cy() { fraction } else { 1. - fraction };
    // Modern pulls a narrow neck towards the icon before the far edge starts moving.
    let (bend, slide) = if modern { (ease((t - 0.58 * ease(lag)) / 0.42), ease((t - 0.29) / 0.71)) } else { (ease((t - 0.22 * lag) / 0.78), ease((t - 0.05) / 0.95)) };
    let y = from.y + from.h * fraction;
    Line { x: from.x + (to.x - from.x) * bend, width: from.w + (to.w - from.w) * bend, y: y + (to.y + to.h * fraction - y) * slide }
}

// Each band is a trapezoid. Its lower corners coincide with the next band's upper corners.
fn projection(a: Line, b: Line, w: f32, h: f32, sideways: bool) -> Matrix4x4 {
    let ratio = a.width / b.width;
    let mut m = Matrix4x4 { M11: a.width / w, M21: (b.x * ratio - a.x) / h, M22: (b.y * ratio - a.y) / h, M24: (ratio - 1.) / h, M33: 1., M41: a.x, M42: a.y, M44: 1., ..Default::default() };
    if sideways {
        std::mem::swap(&mut m.M11, &mut m.M22);
        std::mem::swap(&mut m.M12, &mut m.M21);
        std::mem::swap(&mut m.M14, &mut m.M24);
        std::mem::swap(&mut m.M41, &mut m.M42);
    }
    m
}

impl Warp {
    pub fn new(dest: isize, source: isize, sideways: bool, tiles: u8, modern: bool) -> Option<Self> {
        let (dest, source) = (HWND(dest as _), HWND(source as _));
        let probe = Band { id: unsafe { DwmRegisterThumbnail(dest, source).ok()? }, visual: None };
        let size = unsafe { DwmQueryThumbnailSourceSize(probe.id).ok()? };
        drop(probe);
        if size.cx < 32 || size.cy < 32 {
            return None;
        }
        let (width, height) = if sideways { (size.cy, size.cx) } else { (size.cx, size.cy) };
        let count = (tiles.clamp(8, 96) as i32).min(height);
        let mut warp = Self { bands: Vec::with_capacity(count as usize), tree: None, width, height, sideways, modern };
        if modern {
            if let Some(f) = shared() {
                warp.tree = Tree::new(dest);
                if let Some(tree) = &warp.tree {
                    for i in 0..count {
                        let y = i * height / count;
                        let h = (i + 1) * height / count - y;
                        let src = swap(rect(0., y as f32, width as f32, h as f32), sideways);
                        let p = DWM_THUMBNAIL_PROPERTIES {
                            dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | 0x400_0000,
                            rcDestination: pixels(rect(0., 0., src.w, src.h)),
                            rcSource: pixels(src),
                            fVisible: true.into(),
                            ..Default::default()
                        };
                        let (mut v, mut id) = (std::ptr::null_mut(), 0);
                        unsafe {
                            if f(dest, source, 2, &p, tree.dev.as_raw(), &mut v, &mut id).is_err() || v.is_null() {
                                break;
                            }
                            let image = IUnknown::from_raw(v);
                            let mut band = Band { id, visual: None };
                            let Ok(page) = tree.dev.CreateVisual().and_then(|v| v.cast::<IDCompositionVisual3>()) else { break };
                            let Ok(image) = image.cast::<IDCompositionVisual>() else { break };
                            if page.AddVisual(&image, false, None).is_err() || tree.host.AddVisual(&page, false, None).is_err() {
                                break;
                            }
                            band.visual = Some(page);
                            warp.bands.push(band);
                        }
                    }
                    if warp.bands.len() == count as usize {
                        return Some(warp);
                    }
                    warp.bands.clear();
                    warp.tree = None;
                }
            }
        }
        for _ in 0..count {
            warp.bands.push(Band { id: unsafe { DwmRegisterThumbnail(dest, source).ok()? }, visual: None });
        }
        Some(warp)
    }

    /// t = 0 is the window, t = 1 the icon. Reverse time for restore.
    pub fn frame(&self, from: Rect, to: Rect, t: f32) -> Result<()> {
        let (from, to) = (swap(from, self.sideways), swap(to, self.sideways));
        let n = self.bands.len() as i32;
        let mut a = line(from, to, 0., t, self.modern);
        let opacity = 1. - ease((t - 0.84) / 0.16);
        for (i, band) in self.bands.iter().enumerate() {
            let y = i as i32 * self.height / n;
            let end = (i as i32 + 1) * self.height / n;
            let b = line(from, to, end as f32 / self.height as f32, t, self.modern);
            let h = (end - y) as f32;
            if let Some(v) = &band.visual {
                unsafe {
                    v.SetTransform2(&projection(a, b, self.width as f32, h, self.sideways))?;
                    v.SetOpacity2(opacity)?;
                }
            } else {
                let src = rect(0., y as f32, self.width as f32, h);
                let dst = rect((a.x + b.x) * 0.5, a.y, (a.width + b.width) * 0.5, b.y - a.y);
                let visible = b.y.round() > a.y.round();
                let p = DWM_THUMBNAIL_PROPERTIES {
                    dwFlags: DWM_TNP_VISIBLE | if visible { DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_OPACITY } else { 0 },
                    rcDestination: pixels(swap(dst, self.sideways)),
                    rcSource: pixels(swap(src, self.sideways)),
                    fVisible: visible.into(),
                    opacity: (255. * opacity) as u8,
                    ..Default::default()
                };
                unsafe {
                    DwmUpdateThumbnailProperties(band.id, &p)?;
                }
            }
            a = b;
        }
        if let Some(tree) = &self.tree {
            unsafe {
                tree.dev.Commit()?;
            }
        }
        Ok(())
    }
}

#[test]
fn bands_join_at_both_corners_on_all_edges() {
    let from = rect(-8., 20., 1440., 916.);
    for sideways in [false, true] {
        for edge in [0., 1040.] {
            let to = rect(790., edge, 36., 36.);
            for t in [0., 0.25, 0.5, 0.75, 1.] {
                let a = line(from, to, 0.4, t, true);
                let b = line(from, to, 0.45, t, true);
                assert!(a.y < b.y && a.width > 0. && b.width > 0.);
                let m = projection(a, b, 1200., 40., sideways);
                for (u, v, l) in [(0., 0., a), (1., 0., a), (0., 1., b), (1., 1., b)] {
                    let (x, y) = if sideways { (v * 40., u * 1200.) } else { (u * 1200., v * 40.) };
                    let w = x * m.M14 + y * m.M24 + m.M44;
                    let px = (x * m.M11 + y * m.M21 + m.M41) / w;
                    let py = (x * m.M12 + y * m.M22 + m.M42) / w;
                    let (cx, cy) = if sideways { (py, px) } else { (px, py) };
                    assert!((cx - l.x - l.width * u).abs() < 0.01 && (cy - l.y).abs() < 0.01);
                }
            }
            let near = if edge == 0. { 0. } else { 1. };
            for modern in [false, true] {
                assert_eq!(line(from, to, near, 0., modern).width, from.w);
                assert_eq!(line(from, to, 1. - near, 1., modern).width, to.w);
            }
            let taper = |modern| line(from, to, 1. - near, 0.5, modern).width - line(from, to, near, 0.5, modern).width;
            assert!(taper(true) > taper(false) + from.w * 0.4);
        }
    }
}

#[test]
#[ignore = "requires a Windows session with DWM"]
fn live_window_flows_to_dock() {
    use windows::Win32::UI::WindowsAndMessaging::*;
    struct Win(HWND);
    impl Drop for Win {
        fn drop(&mut self) {
            unsafe {
                let _ = DestroyWindow(self.0);
            }
        }
    }
    unsafe {
        let create = |flags: WINDOW_EX_STYLE| Win(CreateWindowExW(flags | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, w!("STATIC"), w!(""), WS_POPUP, 120, 220, 400, 400, None, None, None, None).unwrap());
        let src = create(WINDOW_EX_STYLE::default());
        let _ = ShowWindow(src.0, SW_SHOWNOACTIVATE);
        for minimized in [false, true] {
            if minimized {
                let _ = ShowWindow(src.0, SW_SHOWMINNOACTIVE);
                assert!(IsIconic(src.0).as_bool());
            }
            DwmFlush().unwrap();
            for modern in [false, true] {
                for sideways in [false, true] {
                    let dest = create(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOREDIRECTIONBITMAP);
                    SetLayeredWindowAttributes(dest.0, COLORREF(0), 255, LWA_ALPHA).unwrap();
                    let warp = Warp::new(dest.0 .0 as isize, src.0 .0 as isize, sideways, 35, modern).unwrap();
                    assert_eq!(warp.bands.iter().map(|b| b.id).collect::<std::collections::HashSet<_>>().len(), 35);
                    eprintln!("minimized={minimized} mesh={} {}x{}", warp.tree.is_some(), warp.width, warp.height);
                    let from = rect(0., 0., 320., 320.);
                    let to = rect(360., 360., 32., 32.);
                    for t in [0., 0.45, 0.85, 1., 0.6, 0.] {
                        warp.frame(from, to, t).unwrap();
                    }
                }
            }
        }
    }
}
