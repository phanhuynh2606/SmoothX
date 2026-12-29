use super::*;
use smooth_core::color::rgb;

pub fn app(st: &State, id: &str, name: String) -> Drawn {
    let styled = st.cfg.bar.mac() && !st.cfg.bar.icons.contains_key(id);
    match st.app_icon(id) {
        Some(icon) if styled => Drawn::Tile(icon),
        Some(icon) => Drawn::Icon(icon, 1.),
        None => Drawn::Letter(name),
    }
}

pub(super) fn plate(p: &Painter, r: Rect, tint: Color) {
    let radius = r.w * 0.24;
    p.fill_gradient(r, radius, &[(0., tint.mix(Color::WHITE, 0.38)), (0.52, tint), (1., tint.mix(Color::BLACK, 0.12))], false);
    p.stroke(r, radius, 1., Color::WHITE.alpha(0.48));
}

pub fn tile(p: &Painter, r: Rect, b: &Bitmap) {
    let mut samples = [0; 8 * 8 * 4];
    for (i, s) in samples.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let y = (i / 8 * 2 + 1) * b.h as usize / 16;
        let x = (i % 8 * 2 + 1) * b.w as usize / 16;
        let n = (y * b.w as usize + x) * 4;
        if let Some(pixel) = b.bgra.get(n..n + 4) {
            s.copy_from_slice(pixel);
            s.swap(0, 2);
        }
    }
    let tint = smooth_core::color::accent(&samples).unwrap_or(rgb(0x636777));
    plate(p, r, tint.mix(Color::WHITE, 0.64));
    p.image_fit(b, r.inset(r.w * 0.09, r.h * 0.09), 1.);
}

pub fn folder(p: &Painter, r: Rect) {
    let s = r.w;
    let back = rect(r.x, r.y + s * 0.17, s, s * 0.75);
    p.fill(rect(r.x, r.y + s * 0.095, s * 0.47, s * 0.32), s * 0.08, rgb(0x258be6));
    p.fill(back, s * 0.1, rgb(0x258be6));
    p.fill(back.inset(s * 0.055, s * 0.066), s * 0.04, rgb(0xeafaff));
    let front = rect(r.x, r.y + s * 0.3, s, s * 0.63);
    p.fill_gradient(front, s * 0.09, &[(0., rgb(0x88d9ff)), (1., rgb(0x279cf7))], false);
    p.stroke(front, s * 0.09, s * 0.022, Color::WHITE.alpha(0.56));
}

pub fn document(p: &Painter, r: Rect, path: &str) -> bool {
    let Some(ext) = std::path::Path::new(path).extension().and_then(|s| s.to_str()) else { return false };
    let ext = ext.to_ascii_uppercase();
    let color = match ext.as_str() {
        "PDF" => 0xe44743,
        "XLS" | "XLSX" | "CSV" => 0x199b68,
        "DOC" | "DOCX" | "TXT" | "RTF" | "MD" => 0x3182de,
        "PPT" | "PPTX" => 0xf17832,
        "ZIP" | "7Z" | "RAR" => 0x686f80,
        "JS" | "TS" | "RS" | "PY" | "CSS" | "JSON" | "HTML" => 0x8658d4,
        _ => return false,
    };
    let doc = r.center(r.h * 0.76, r.h * 0.96);
    p.fill_gradient(doc, r.h * 0.12, &[(0., Color::WHITE), (1., rgb(0xe0e5ed))], false);
    p.stroke(doc, r.h * 0.12, 0.8, Color::BLACK.alpha(0.15));
    for i in 0..3 {
        p.fill(rect(doc.x + r.h * 0.12, doc.y + r.h * (0.16 + i as f32 * 0.12), r.h * 0.49, r.h * 0.043), 1., rgb(0xc0c9d6));
    }
    let tag = rect(doc.x - r.h * 0.09, doc.cy(), doc.w + r.h * 0.09, r.h * 0.36);
    p.fill(tag, r.h * 0.055, rgb(color));
    p.text(&ext, tag, Ui::style(r.h * if ext.len() > 3 { 0.24 } else { 0.29 }, 700, Color::WHITE, Align::Center));
    true
}

pub fn bin(p: &Painter, r: Rect) {
    let s = r.w;
    let can = r.inset(s * 0.154, s * 0.075);
    p.fill_gradient(can, s * 0.15, &[(0., rgb(0xb8c2cd)), (0.28, Color::WHITE), (1., rgb(0xabb3c0))], true);
    for x in [-1., 0., 1.] {
        p.fill(rect(can.cx() + s * (x * 0.15 - 0.034), can.y + s * 0.25, s * 0.068, s * 0.45), s * 0.034, Color::BLACK.alpha(0.21));
    }
    let lip = rect(r.x + s * 0.10, can.y, s * 0.8, s * 0.16);
    p.fill(lip, s * 0.08, Color::WHITE);
    p.fill(lip.inset(s * 0.055, s * 0.033), s * 0.05, rgb(0x808fa0));
}
