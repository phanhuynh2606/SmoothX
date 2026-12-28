//! Personal notes are separate from the notification history in Home.
use super::home::ago;
use crate::state::*;
use crate::ui::*;
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const ROW: f32 = 76.0;
const FONT: f32 = 15.0;

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut head = a.cut_top(34.0);
    a.cut_top(12.0);
    let cancel = Act::MemoView(MemoView::List);
    match st.memo_view {
        MemoView::List => {
            let label = tr("New note");
            let add = head.cut_right(ui.p.measure(label, 13.0, 600) + 48.0);
            ui.button(add, Some(g::ADD), label, Kind::Primary, Act::MemoView(MemoView::Write(None)));
            ui.text(&format!("{}  ·  {}", tr("Notes"), st.memos.len()), head, 17.0, 600, c.text);
            if st.memos.is_empty() {
                ui.empty(a, g::EDIT, tr("Nothing here yet"), tr("Write down what you must not forget"));
            } else {
                ui.out.body = Some((a, ROW * st.memos.len() as f32));
            }
        }
        MemoView::Write(i) => {
            ui.text(if i.is_some() { tr("Edit note") } else { tr("New note") }, head, 17.0, 600, c.text);
            let text = st.draft(Field::Memo);
            ui.right(&format!("{} / {}", text.chars().count(), TextBox::LIMIT), head, 12.0, 400, c.dim);
            let mut foot = a.cut_bottom(36.0);
            a.cut_bottom(12.0);
            let save = foot.cut_right(126.0);
            foot.cut_right(8.0);
            ui.button(foot.cut_right(126.0), None, tr("Cancel"), Kind::Normal, cancel);
            if !text.trim().is_empty() {
                ui.button(save, Some(g::CHECK), tr("Save"), Kind::Primary, Act::Submit(Field::Memo));
            } else {
                ui.center(tr("Save"), save, 13.0, 600, c.faint);
            }
            ui.text("Ctrl+Enter", foot, 12.0, 400, c.dim);
            ui.p.fill(a, super::panel_pad(st) - 4., c.well);
            let area = a.inset(5.0, 5.0);
            let shown = st.drafts.get(&Field::Memo).map(TextBox::display_text).unwrap_or_default();
            let height = ui.p.height(&shown, FONT, 400, area.w - 20.0) + 20.0;
            ui.out.body = Some((area, height.max(area.h)));
        }
        MemoView::Delete(i) => {
            ui.text(tr("Delete this note?"), head, 17.0, 600, c.text);
            let mut foot = a.cut_bottom(36.0);
            a.cut_bottom(12.0);
            let delete = foot.cut_right(126.0);
            foot.cut_right(8.0);
            ui.button(foot.cut_right(126.0), None, tr("Cancel"), Kind::Normal, cancel);
            ui.button(delete, Some(g::DELETE), tr("Delete"), Kind::Normal, Act::MemoDelete);
            if let Some(m) = st.memos.get(i) {
                ui.out.body = Some((a, ui.p.height(&m.text, FONT, 400, a.w - 20.0) + 20.0));
            }
        }
    }
}

pub fn body(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    match st.memo_view {
        MemoView::List => {
            for (i, m) in st.memos.iter().enumerate() {
                let row = a.cut_top(ROW).inset(0.0, 3.0);
                ui.p.fill(row, super::panel_pad(st) - 2., c.card);
                let mut r = row.inset(12.0, 9.0);
                let delete = r.cut_right(32.0).center(30.0, 30.0);
                let copy = r.cut_right(32.0).center(30.0, 30.0);
                r.cut_right(8.0);
                let mut lines = m.text.lines().filter(|s| !s.trim().is_empty());
                let first = lines.next().unwrap_or("");
                let mut top = r.cut_top(23.0);
                ui.right(&ago(st, m.at), top.cut_right(72.0), 11.5, 400, c.dim);
                ui.text(first, top, 14.0, 600, c.text);
                ui.text(lines.next().unwrap_or(""), r, 13.0, 400, c.dim);
                ui.spot(row, first, 16.0, Act::MemoView(MemoView::Write(Some(i))));
                ui.icon_button(copy, g::COPY, tr("Copy"), Act::MemoCopy(i));
                ui.icon_button(delete, g::DELETE, tr("Delete"), Act::MemoView(MemoView::Delete(i)));
            }
        }
        MemoView::Delete(i) => {
            if let Some(m) = st.memos.get(i) {
                ui.para(&m.text, a.inset(10.0, 10.0), FONT, c.text);
            }
        }
        MemoView::Write(_) => {
            let Some(t) = st.drafts.get(&Field::Memo) else { return };
            let r = a.inset(10.0, 10.0);
            let spot = ui.spot(a, tr("Notes"), 0.0, Act::Field(Field::Memo));
            spot.role = Role::Field;
            spot.glow = None;
            ui.out.edits.push((Field::Memo, r, FONT));
            let text = t.display_text();
            if st.field == Some(Field::Memo) {
                let sh = ui.p.shared();
                let composition = t.preedit_range();
                let range = composition.unwrap_or_else(|| t.selection());
                if range.0 != range.1 {
                    for hit in sh.text_range(&text, FONT, r.w, range) {
                        let b = hit.offset(r.x, r.y);
                        if composition.is_some() {
                            ui.p.fill(rect(b.x, b.bottom() - 2.0, b.w, 1.5), 0.75, c.accent);
                        } else {
                            ui.p.fill(b, 3.0, c.accent.alpha(0.35));
                        }
                    }
                }
                ui.out.caret = Some(sh.text_caret(&text, FONT, r.w, t.display_caret()).offset(r.x, r.y));
            }
            if text.is_empty() {
                ui.para(tr("Write down what you must not forget"), r, FONT, c.faint);
            } else {
                ui.para(&text, r, FONT, c.text);
            }
        }
    }
}
