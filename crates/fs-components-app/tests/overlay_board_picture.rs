//! The text of a real board lies under an open dialog: nowhere inside the dialog surface a pixel of the page shows through.
//!
//! Tests: Pixel test - the dialog "Edit" (the ask of a task) is opened over a page with the kanban board (three columns, cards with a
//! date fact, "+ Add card") and over an empty page of the same ground; inside the surface of the dialog both pictures must be
//! equal pixel by pixel. Skipped (with a message) where there is no graphics adapter. `FS_COMP_SHOTS=<dir>` keeps the pictures
//! (`overlay-board-board.png`, `overlay-board-empty.png`).
//!
//! Pattern: none (tests). Finding (30.11.2026): the real window showed the page text above the dialog because nothing switched Blinc's
//! motion promotion on (`BERICHT-overlay-struct.md`); the pictures always had it on. So the board is drawn twice here: WITH the promotion
//! (what `launch` insists on: nothing of the page shows) and WITHOUT (`Canvas::without_motion_promotion`: the defect of the window,
//! page text over the dialog). The second test is the proof that this picture path can see the defect that `launch` now refuses to run into.

#![allow(clippy::cast_precision_loss)]

#[path = "row_common/mod.rs"]
mod row_common;

use std::path::PathBuf;
use std::sync::Arc;

use blinc_layout::div::div;
use fs_components_app::{AppWidget, AskEnv, AskWords, BlincOverlays, Element, Screen, Surface};
use fs_components_fields::Look;
use fs_components_form::overlays::{AskRequest, Overlays};
use fs_components_kanban::{BoardBench, Card, Column, FieldSlot, Labels, MemoryBoard};
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;
use row_common::ask_common::menu_common::{Harness, composed};
use row_common::ask_common::{say, sheet};
use row_common::task_ask;

const SIZE: (u32, u32) = (1300, 760);

/// The page of the program "Tasks": a board of three columns with dated cards, or nothing.
struct Page(bool);

fn card(key: &str, title: &str, day: &str) -> Card {
    Card::new(key, title)
        .fact(FieldSlot::new("field-date", "due", day))
        .expect("room")
}

fn board() -> BoardBench {
    let col = |key: &str, title: &str, cards: Vec<Card>| {
        let mut c = Column::new(key, title);
        c.cards = cards;
        c
    };
    let host = Arc::new(MemoryBoard::new(vec![
        col(
            "todo",
            "To do",
            vec![
                card("a", "Write the picture report", "2026-11-29T12:00:00Z"),
                card("b", "Order the wall paint", "2026-11-30T09:00:00Z"),
                card("c", "Book the print shop", "2026-12-02T09:00:00Z"),
            ],
        ),
        col(
            "doing",
            "In progress",
            vec![
                card("d", "Review the sample pages", "2026-11-25T17:00:00Z"),
                card("e", "Fix the print settings", "2026-11-27T10:00:00Z"),
            ],
        ),
        col(
            "done",
            "Done",
            vec![card("f", "Choose the new logo", "2026-11-20T08:00:00Z")],
        ),
    ]));
    BoardBench::new(host.clone(), Labels::default())
        .events(host)
        .id("B")
        .look(Look::new(StyleId::Admin, false))
}

impl Surface for Page {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        let page = div().id("page").w(width).h(height).p(24.0);
        Box::new(if self.0 {
            page.child(board().build(width - 48.0, height - 48.0))
        } else {
            page
        })
    }
    fn styles(&self) -> String {
        format!(
            "{}{}{}",
            fs_components_widgets::styles(),
            fs_components_kanban::styles(),
            sheet(StyleId::Admin)
        )
    }
}

/// The picture of the page with the dialog "Edit" open, or `None` without a graphics adapter.
fn shot(with_board: bool, promotion: bool, name: &str) -> Option<image::RgbaImage> {
    let app = AppWidget::new(
        "Tasks",
        vec![Screen::new("a", "A", Arc::new(Page(with_board)))],
    )
    .unwrap();
    let mut h = Harness::new(app, SIZE.0 as f32, SIZE.1 as f32);
    let overlays = BlincOverlays::new(Arc::new(|k: &str| k.to_owned())).with_dialogs(
        AskEnv::new(Look::new(StyleId::Admin, false))
            .say(say())
            .words(AskWords::default()),
    );
    if std::env::var_os("NODLG").is_none() {
        overlays.ask(AskRequest {
            origin: "x".to_owned(),
            ask: task_ask("Edit", true),
            on_submit: Arc::new(|_| Ok(())),
            on_cancel: Arc::new(|| {}),
        });
    }
    h.rebuild();
    h.settle();
    let kept = std::env::var_os("FS_COMP_SHOTS").map(PathBuf::from);
    let dir = kept.clone().unwrap_or_else(|| {
        std::env::temp_dir().join(format!("fs-app-overlay-board-{}", std::process::id()))
    });
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    let mut canvas = Canvas::new(SIZE.0, SIZE.1, h.app.styles());
    if !promotion {
        canvas = canvas.without_motion_promotion();
    }
    match draw_to_png(&canvas, |w, hh| composed(&h.app, w, hh), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => {
            eprintln!("skipped: {why}");
            return None;
        }
        other => other.unwrap(),
    }
    overlays.close();
    let picture = image::open(&path).unwrap().to_rgba8();
    if kept.is_none() {
        std::fs::remove_file(&path).unwrap();
    }
    Some(picture)
}

fn lum(p: [u8; 4]) -> i32 {
    (i32::from(p[0]) + i32::from(p[1]) + i32::from(p[2])) / 3
}

/// How many pixels inside the surface of the dialog differ from the dialog over an empty page (and the strongest difference), or
/// `None` without a graphics adapter. The surface: 700 wide in the middle of the window, taller than this strip (inset against
/// shadow and edge): x 330..970, y 200..560.
fn leak(promotion: bool, tag: &str) -> Option<(usize, i32)> {
    let board = shot(true, promotion, &format!("overlay-board-{tag}.png"))?;
    let empty = shot(false, promotion, &format!("overlay-empty-{tag}.png"))?;
    let (x0, x1) = (SIZE.0 / 2 - 320, SIZE.0 / 2 + 320);
    let (mut worst, mut count) = (0, 0);
    for y in 200..560 {
        for x in x0..x1 {
            let d = (lum(board.get_pixel(x, y).0) - lum(empty.get_pixel(x, y).0)).abs();
            worst = worst.max(d);
            count += usize::from(d > 24);
        }
    }
    eprintln!(
        "{tag}: inside the dialog {count} pixels differ from the empty page by more than 24 (strongest {worst})"
    );
    Some((count, worst))
}

/// What `launch` insists on: nothing of the page shows inside the dialog.
#[test]
fn with_the_promotion_the_text_of_the_board_does_not_show_through_the_open_dialog() {
    let Some((count, worst)) = leak(true, "on") else {
        return;
    };
    assert!(
        count == 0,
        "the page shows through the dialog: {count} pixels inside the surface of the dialog differ from the dialog over an empty page (strongest {worst})"
    );
}

/// The defect of the window that never switched the promotion on, seen in a picture: "Dialog over board without promotion". This is the
/// reason `launch` refuses to open without it; if this ever stops showing the defect, the guard may go (Blinc fixed its default).
#[test]
fn without_the_promotion_the_text_of_the_board_shows_over_the_open_dialog() {
    let Some((count, worst)) = leak(false, "off") else {
        return;
    };
    assert!(
        count > 100,
        "without the promotion the page text must lie over the dialog (as in the window): only {count} pixels differ (strongest {worst}); Blinc may have fixed its default - then `require_motion_promotion` is not needed any more"
    );
}
