//! Where the islands of one screen go.
use crate::state::{Pill, State};
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{DockEdge, Edge, Island, Notch};
use smooth_core::layout::{fit_apps, grow, row, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for the bar.
pub const STRIP: f32 = bar::PILL_H + MARGIN * 2.0 - 4.0;

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let mut out = Vec::with_capacity(st.cfg.bar.order.len());
    for &edge in st.cfg.bar.edges() {
        let panel = grown.filter(|(i, _)| st.cfg.bar.edge_for(*i) == edge);
        place_row(st, sh, ctx, edge, panel, &mut out);
    }
    out
}

/// Temporary activities can cover a window without resizing it.
pub fn reserved(st: &State, monitor: isize, edge: Edge) -> f32 {
    let b = &st.cfg.bar;
    let m = &st.cfg.menu;
    if edge == Edge::Top && b.menu_bar() {
        let rail = m.top(b.visual_preset) + st.thickness(monitor) as f32;
        return if m.notch_for(b.visual_preset) == Notch::Always { rail.max(m.notch_height_for(st.thickness(monitor))) } else { rail };
    }
    if !b.menu_bar() && (!b.dual_bar() || edge == Edge::Top) {
        let widgets = MARGIN + st.thickness(monitor) as f32;
        if b.dual_bar() {
            return widgets;
        }
        let (height, margin) = bar::Dock::dimensions(b.dock_icon());
        return widgets.max(height + margin + 3.);
    }
    strip(st, monitor, edge)
}

pub fn strip(st: &State, monitor: isize, edge: Edge) -> f32 {
    let m = &st.cfg.menu;
    if st.cfg.bar.edge_for(Island::Apps) == edge {
        let dock = STRIP.max(st.cfg.bar.dock_icon() + 18.0 + (st.cfg.bar.dock_icon() * 0.25).round().max(MARGIN));
        return if st.cfg.bar.dual_bar() { dock } else { dock.max(MARGIN + st.thickness(monitor) as f32) };
    }
    if edge != Edge::Top || !st.cfg.bar.menu_bar() {
        return STRIP.max(MARGIN + st.thickness(monitor) as f32);
    }
    if m.notch_for(st.cfg.bar.visual_preset) == Notch::Off {
        m.top(st.cfg.bar.visual_preset) + st.thickness(monitor) as f32
    } else {
        m.notch_height_for(st.thickness(monitor)) + 6.0
    }
}

fn top_row(st: &State, ctx: Ctx, grown: Option<(Island, (f32, f32))>, out: &mut Vec<(Island, Rect)>) {
    let m = &st.cfg.menu;
    let preset = st.cfg.bar.visual_preset;
    let margin = m.margin(preset, ctx.w);
    let y = m.top(preset);
    let mut width = ctx.w - 2.0 * margin;
    if preset == smooth_core::config::VisualPreset::Custom && m.layout == smooth_core::config::MenuLayout::Cluster {
        width = width.min(960.);
    }
    let rail = rect((ctx.w - width) * 0.5, y, width, st.thickness(ctx.monitor) as f32);
    if let Some((i, (w, h))) = grown {
        let w = w.min(rail.w);
        let x = if i == Island::Status {
            match st.zone(ctx.monitor, i) {
                smooth_core::config::Zone::Right => rail.right() - w,
                smooth_core::config::Zone::Left => rail.x,
                _ => (ctx.w - w) * 0.5,
            }
        } else {
            (ctx.w - w) * 0.5
        };
        if i != Island::Status {
            out.push((Island::Status, rail));
        }
        out.push((i, rect(x, y, w, h.min((ctx.h - STRIP - y - MARGIN).max(1.0)))));
        return;
    }
    out.push((Island::Status, rail));
    let active = st.pill() != Pill::Idle;
    let notch = m.notch_for(preset);
    if notch != Notch::Off && (active || notch == Notch::Always) {
        let w = if active { m.reserve(ctx.w) } else { (m.width as f32).min(m.reserve(ctx.w)) };
        if w > 0.0 {
            out.push((Island::Pill, rect((ctx.w - w) * 0.5, 0.0, w, m.notch_height_for(st.thickness(ctx.monitor)) + if active { 6.0 } else { 0.0 })));
        }
    }
}

fn place_row(st: &State, sh: &Shared, ctx: &mut Ctx, edge: Edge, grown: Option<(Island, (f32, f32))>, out: &mut Vec<(Island, Rect)>) {
    if st.cfg.bar.menu_bar() && edge == Edge::Top {
        return top_row(st, *ctx, grown, out);
    }
    let b = &st.cfg.bar;
    let d = bar::Dock::new(b, *ctx);
    if edge == Edge::Bottom && b.vertical() {
        let top = strip(st, ctx.monitor, Edge::Top) + GAP;
        let desktop = b.order.contains(&Island::ShowDesktop);
        let end = ctx.h - d.margin - if desktop { bar::H + GAP } else { 0.0 };
        let x = |w| if b.dock_edge == DockEdge::Left { d.margin } else { ctx.w - d.margin - w };
        ctx.apps = fit_apps(st.tasks_on(ctx.monitor).len(), d.slot, d.fixed(b), end - top);
        let len = bar::size(st, sh, *ctx, Island::Apps).0;
        let y = ((ctx.h - len) * 0.5).round().min(end - len).max(top);
        out.push((Island::Apps, rect(x(d.thickness), y, d.thickness, len)));
        if desktop {
            out.push((Island::ShowDesktop, rect(x(bar::H), ctx.h - d.margin - bar::H, bar::H, bar::H)));
        }
        return;
    }
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let here = order.iter().copied().filter(|i| st.cfg.bar.edge_for(*i) == edge).filter(|i| {
        // The pill still needs its slot when it expands into a panel.
        if *i == Island::Pill && st.cfg.bar.hide_idle_pill {
            return matches!(grown, Some((Island::Pill, _))) || st.pill() != Pill::Idle;
        }
        true
    });
    let mut items: Vec<_> = here.map(|kind| Item { kind, w: if kind == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, kind).0 } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    // The apps take what the others leave.
    let apps = (st.cfg.bar.edge_for(Island::Apps) == edge).then(|| st.tasks_on(ctx.monitor).len());
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + GAP).sum();
        let (least, room) = (d.fixed(b), ctx.w - if apps.is_some() { d.margin } else { MARGIN } * 2.0 - others);
        if let Some(n) = apps {
            ctx.apps = fit_apps(n, d.slot, least, room);
            if (b.dock(edge) || ctx.apps >= n.min(4)) && room >= least {
                break;
            }
        } else if room + GAP >= 0.0 {
            // A row without apps needs no trailing gap.
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    // At the end of the row, the button for the desktop goes to the corner, where Windows has its own. The rest stays in the middle.
    let corner = items.pop_if(|i| i.kind == Island::ShowDesktop).map(|i| Placed { kind: i.kind, x: (ctx.w - MARGIN - i.w).floor(), w: i.w });
    let mut placed = row(&items, ctx.w, GAP);
    let corner = corner.filter(|c| {
        let room = placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x);
        if !room {
            items.push(Item { kind: c.kind, w: c.w });
            placed = row(&items, ctx.w, GAP);
        }
        room
    });
    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = grow(&placed, i, s.0, hold, ctx.w, GAP, MARGIN);
    }
    // Like everything next to a panel, it leaves when there is no room for both.
    placed.extend(corner.filter(|c| placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x)));
    let bottom = edge == Edge::Bottom;
    let rest = if b.menu_bar() { bar::H } else { st.thickness(ctx.monitor) as f32 };
    let line = if bottom { ctx.h - MARGIN } else { MARGIN };
    let place = |p: Placed<Island>| {
        let h = match grown {
            Some((i, s)) if i == p.kind && st.cfg.bar.dual_bar() => s.1.min((ctx.h - STRIP - 2.0 * MARGIN).max(1.0)),
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill && st.pill() != Pill::Idle => bar::pill_height(st),
            _ if p.kind == Island::Apps => d.thickness,
            _ => rest,
        };
        if p.kind == Island::Apps {
            let y = d.margin + 3.0;
            return (p.kind, rect(p.x, if bottom { ctx.h - y - h } else { y }, p.w, h));
        }
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line - h } else { line }, p.w, h))
    };
    out.extend(placed.into_iter().map(place));
}

/// A click or a button in a dual bar belongs to the nearer edge.
pub fn bottom_at(st: &State, ctx: Ctx, y: f32) -> bool {
    if st.cfg.bar.dual_bar() {
        y >= ctx.h / 2.0
    } else {
        st.cfg.bar.edge == Edge::Bottom
    }
}

pub fn growth(st: &State, ctx: Ctx) -> f32 {
    ((bar::Dock::new(&st.cfg.bar, ctx).scale - 1.0) * st.cfg.bar.dock_icon() - 6.0).max(0.0)
}

fn beside_dock(st: &State, ctx: Ctx, from: Rect, size: (f32, f32), gap: f32) -> Option<Rect> {
    let b = &st.cfg.bar;
    let left = b.dock_edge == DockEdge::Left;
    let top = strip(st, ctx.monitor, Edge::Top) + GAP;
    if !b.vertical() || from.cy() < top || (if left { from.cx() } else { ctx.w - from.cx() }) > strip(st, ctx.monitor, Edge::Bottom) {
        return None;
    }
    let x = strip(st, ctx.monitor, Edge::Bottom) + gap + growth(st, ctx);
    let w = size.0.min((ctx.w - x - MARGIN).max(1.0));
    let h = size.1.min((ctx.h - top - MARGIN).max(1.0));
    Some(rect(if left { x } else { ctx.w - x - w }, (from.cy() - h / 2.0).clamp(top, (ctx.h - h - MARGIN).max(top)), w, h))
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let gap = if st.cfg.bar.magnify { 16.0 } else { 10.0 };
    beside_bar(st, ctx, from, size, gap)
}
fn beside_bar(st: &State, ctx: Ctx, from: Rect, size: (f32, f32), gap: f32) -> Rect {
    if let Some(r) = beside_dock(st, ctx, from, size, gap) {
        return r;
    }
    let above = bottom_at(st, ctx, from.cy());
    let inset = (MARGIN + bar::pill_height(st)).max(strip(st, ctx.monitor, st.cfg.bar.edge) - 4.0) + gap;
    let (top, bottom) = match (st.cfg.bar.dual_bar(), above) {
        (true, _) => (if st.cfg.bar.menu_bar() { strip(st, ctx.monitor, Edge::Top) + gap } else { inset }, strip(st, ctx.monitor, Edge::Bottom) - 4.0 + gap),
        (false, true) => (MARGIN, inset),
        (false, false) => (inset, MARGIN),
    };
    let side = if !above && st.cfg.bar.menu_bar() { st.cfg.menu.margin(st.cfg.bar.visual_preset, ctx.w).max(MARGIN) } else { MARGIN };
    let w = size.0.min((ctx.w - 2.0 * side).max(1.0));
    let h = size.1.min((ctx.h - top - bottom).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(side, (ctx.w - w - side).max(side));
    let y = if above { ctx.h - bottom - h } else { top };
    rect(x, y, w, h)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    if let Some(r) = beside_dock(st, ctx, from, s, gap) {
        return r;
    }
    let edge = if bottom_at(st, ctx, from.cy()) { Edge::Bottom } else { Edge::Top };
    let gap = if !st.cfg.bar.vertical() && edge == st.cfg.bar.edge_for(Island::Apps) { gap + growth(st, ctx) } else { gap };
    if st.cfg.bar.dual_bar() && (from.cy() <= strip(st, ctx.monitor, Edge::Top) || from.cy() >= ctx.h - strip(st, ctx.monitor, Edge::Bottom)) {
        return beside_bar(st, ctx, from, s, gap);
    }
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - MARGIN - bar::PILL_H;
    let y = if bottom_at(st, ctx, from.cy()) { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(MARGIN + bar::PILL_H - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    if let Some(r) = beside_dock(st, ctx, rect(x, y, 0.0, 0.0), s, 4.0) {
        return r;
    }
    let bottom = bottom_at(st, ctx, y);
    if if bottom { y > ctx.h - strip(st, ctx.monitor, Edge::Bottom) } else { y < strip(st, ctx.monitor, Edge::Top) } {
        return above(st, ctx, rect(x, if bottom { ctx.h - strip(st, ctx.monitor, Edge::Bottom) } else { strip(st, ctx.monitor, Edge::Top) }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn custom_dimensions_survive_small_screens() {
        let sh = shared();
        let (mut ctx, mut st) = screen(3284., 1080.);
        st.cfg.bar.visual_preset = smooth_core::config::VisualPreset::Custom;
        st.cfg.menu.margin = Some(120);
        st.cfg.menu.thickness = 52;
        st.cfg.menu.width = 400;
        st.cfg.bar.icon_size = 80.;
        let before = smooth_core::themes::Appearance::capture(&st.cfg);
        let initial = islands(&st, &sh, &mut ctx, None);
        for w in [1051., 1366., 800., 1920., 3284.] {
            ctx.w = w;
            let row = islands(&st, &sh, &mut ctx, None);
            assert!(row.iter().all(|(_, r)| r.x >= 0. && r.right() <= w && r.y >= 0. && r.bottom() <= ctx.h), "{row:?}");
            let rail = row.iter().find(|(i, _)| *i == Island::Status).unwrap().1;
            if w == 800. {
                assert!(rail.x < 120.);
            }
            if w >= 1920. {
                assert_eq!(rail.x, 120.);
            }
            assert_eq!(smooth_core::themes::Appearance::capture(&st.cfg), before);
        }
        assert_eq!(islands(&st, &sh, &mut ctx, None), initial);
    }
    #[test]
    fn solid_text_rejects_low_contrast_overrides() {
        let (_, mut st) = screen(1366., 768.);
        st.cfg.look.text = "#000000".into();
        st.style_palette();
        assert!(st.pal.text.contrast(st.pal.solid) >= 4.5);
    }
    #[test]
    fn compact_widgets_and_transient_notch_reserve_only_visible_space() {
        let (mut ctx, mut st) = screen(1920., 1080.);
        st.cfg.bar.visual_preset = smooth_core::config::VisualPreset::SmoothX;
        st.cfg.bar.dual = true;
        let sh = shared();
        for h in [26, 50] {
            st.cfg.menu.thickness = h;
            let row = islands(&st, &sh, &mut ctx, None);
            let status = row.iter().find(|p| p.0 == Island::Status).unwrap().1;
            assert_eq!(status.h, h as f32);
            assert_eq!(reserved(&st, 0, Edge::Top), status.bottom());
        }
        st.cfg.bar.visual_preset = smooth_core::config::VisualPreset::MacBookPro;
        st.cfg.menu.thickness = 26;
        st.cfg.menu.notch = Notch::ActiveOnly;
        assert_eq!(reserved(&st, 0, Edge::Top), 26.);
        st.cfg.menu.notch = Notch::Always;
        assert_eq!(reserved(&st, 0, Edge::Top), st.cfg.menu.notch_height());
    }
    #[test]
    fn display_thickness_follows_name_after_reconnect() {
        let (_, mut st) = screen(1920., 1080.);
        st.cfg.bar.visual_preset = smooth_core::config::VisualPreset::LiquidGlass;
        st.cfg.menu.notch = Notch::Off;
        st.cfg.menu.thickness = 32;
        st.cfg.menu.displays.entry("one".into()).or_default().thickness = Some(48);
        st.displays = [(1, "one".into()), (2, "two".into())].into();
        let shared = strip(&st, 1, Edge::Top);
        st.cfg.menu.per_monitor = true;
        assert_eq!(strip(&st, 1, Edge::Top), shared + 16.);
        assert_eq!(strip(&st, 2, Edge::Top), shared);
        st.displays = [(3, "one".into())].into();
        assert_eq!(strip(&st, 3, Edge::Top), shared + 16.);
        assert_eq!(strip(&st, 1, Edge::Top), shared);
    }
    #[test]
    fn menu_bar_reserves_the_expanded_notch_and_keeps_panels_clear() {
        use smooth_core::config::VisualPreset;
        let sh = shared();
        for width in [1051., 1171., 1366., 1920., 3284.] {
            let (mut ctx, mut st) = screen(width, 768.);
            st.cfg.bar.hide_idle_pill = true;
            st.cfg.menu.margin = Some(120);
            for preset in [VisualPreset::MacBookPro, VisualPreset::LiquidGlass, VisualPreset::Custom] {
                st.cfg.bar.visual_preset = preset;
                for mode in Notch::ALL {
                    st.cfg.menu.notch = *mode;
                    for active in [false, true] {
                        st.volume_until = active.then(|| std::time::Instant::now() + std::time::Duration::from_secs(20));
                        let row = islands(&st, &sh, &mut ctx, None);
                        let rail = row.iter().find(|p| p.0 == Island::Status).unwrap().1;
                        assert_eq!((rail.x, rail.right()), (120., width - 120.));
                        let notch = row.iter().find(|p| p.0 == Island::Pill).map(|p| p.1);
                        assert_eq!(notch.is_some(), *mode == Notch::Always || (*mode == Notch::ActiveOnly && active));
                        if let Some(r) = notch {
                            assert_eq!((r.cx(), r.y), (width / 2., 0.));
                            assert!(r.bottom() <= strip(&st, ctx.monitor, Edge::Top));
                            assert!(r.w <= st.cfg.menu.reserve(width));
                        }
                        let panel = popover(&st, ctx, rail, (450., 850.));
                        assert!(panel.y > strip(&st, ctx.monitor, Edge::Top) && panel.bottom() <= ctx.h - STRIP);
                        for owner in [Island::Status, Island::Pill] {
                            let row = islands(&st, &sh, &mut ctx, Some((owner, (560., 800.))));
                            let grown = row.iter().find(|p| p.0 == owner).unwrap().1;
                            assert!(grown.x >= rail.x && grown.right() <= rail.right() && grown.bottom() <= ctx.h - STRIP);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn hiding_the_idle_pill_reclaims_space_but_keeps_activities_and_panels() {
        let sh = shared();
        for dual in [false, true] {
            let (mut ctx, mut st) = screen(1366.0, 768.0);
            st.cfg.bar.dual = dual;
            let pill = |row: &[(Island, Rect)]| row.iter().find(|p| p.0 == Island::Pill).map(|p| p.1);
            let normal = islands(&st, &sh, &mut ctx, None);
            assert!(pill(&normal).is_some());
            st.cfg.bar.hide_idle_pill = true;
            let hidden = islands(&st, &sh, &mut ctx, None);
            assert!(pill(&hidden).is_none());
            assert!(bar::greeting(&st).is_none());
            assert_eq!(bar::size(&st, &sh, ctx, Island::Pill).0, 0.0);
            for pair in hidden.windows(2).filter(|p| st.cfg.bar.edge_for(p[0].0) == st.cfg.bar.edge_for(p[1].0)) {
                assert!((pair[1].1.x - pair[0].1.right() - GAP).abs() <= 1.0);
            }
            let panel = islands(&st, &sh, &mut ctx, Some((Island::Pill, (456.0, 500.0))));
            assert_eq!(pill(&panel).unwrap().w, 456.0);
            st.update.stage = crate::state::Stage::Fetching(0.4);
            assert!(pill(&islands(&st, &sh, &mut ctx, None)).is_some());
            st.update.stage = crate::state::Stage::Rest;
            assert_eq!(islands(&st, &sh, &mut ctx, None), hidden);
            st.cfg.bar.hide_idle_pill = false;
            assert!(bar::greeting(&st).is_some());
            assert_eq!(islands(&st, &sh, &mut ctx, None), normal);
        }
    }
    #[test]
    fn dual_rows_fit_independently_and_panels_clear_the_other_row() {
        let sh = shared();
        for (w, h) in [(800.0, 600.0), (1366.0, 768.0), (1920.0, 1080.0)] {
            let (mut ctx, mut st) = screen(w, h);
            st.cfg.bar.edge = Edge::Top;
            st.cfg.bar.dual = true;
            st.tasks = vec![Default::default(); 40];
            let row = islands(&st, &sh, &mut ctx, None);
            let dock = row.iter().find(|i| i.0 == Island::Apps).unwrap().1;
            assert_eq!(ctx.apps, fit_apps(40, 42.0, 52.0, w - 2.0 * MARGIN));
            assert!((dock.cx() - w / 2.0).abs() <= 0.5 && dock.y >= h - STRIP);
            for (i, from) in row {
                let bottom = i == Island::Apps;
                assert!(bottom || from.bottom() <= STRIP);
                assert!(from.x >= 0.0 && from.right() <= w);
                let menu = at(&st, ctx, from.cx(), from.cy(), (200.0, 160.0));
                let tip = above(&st, ctx, from, (120.0, 30.0), 9.0);
                for r in [menu, tip, popover(&st, ctx, from, (400.0, 120.0))] {
                    assert_eq!(r.cy() > h / 2.0, bottom);
                }
                let tall = popover(&st, ctx, from, (900.0, h));
                assert!(tall.y >= STRIP && tall.bottom() <= h - STRIP);
            }
            let grown = islands(&st, &sh, &mut ctx, Some((Island::Pill, (560.0, h))));
            assert!(grown.contains(&(Island::Apps, dock)));
            assert!(grown.iter().find(|i| i.0 == Island::Pill).unwrap().1.bottom() + GAP <= dock.y);
        }
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn the_button_for_the_desktop_goes_to_the_corner() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1536.4, 864.0);
        let before = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.order.push(Island::ShowDesktop);
        let mut after = islands(&st, &sh, &mut ctx, None);
        let (i, r) = after.pop().unwrap();
        assert_eq!((i, r.w, r.h), (Island::ShowDesktop, bar::H, bar::H));
        assert!((ctx.w - MARGIN - 1.0..=ctx.w - MARGIN).contains(&r.right()));
        assert_eq!(after, before, "the others do not make room for it");
        // It gives way to a panel that needs its place.
        for (w, stays) in [(300.0, true), (1500.0, false)] {
            let v = islands(&st, &sh, &mut ctx, Some((Island::Pill, (w, 500.0))));
            assert_eq!(v.iter().any(|(i, _)| *i == Island::ShowDesktop), stays);
        }
        // Anywhere else, and without room to stand apart, it is one of the row.
        st.cfg.bar.order.rotate_right(1);
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!((v[0].0, v[0].1.right() + GAP), (Island::ShowDesktop, v[1].1.x));
        st.cfg.bar.order.rotate_left(1);
        let w = before.last().unwrap().1.right() - before[0].1.x + 2.0 * MARGIN + GAP + bar::H;
        let v = islands(&st, &sh, &mut screen(w, 864.0).0, None);
        assert_eq!(v[v.len() - 2].1.right() + GAP, v[v.len() - 1].1.x);
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // One that may stand apart from the row has a test of its own.
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::ShowDesktop).collect();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
