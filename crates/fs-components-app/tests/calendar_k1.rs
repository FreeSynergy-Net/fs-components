//! K1: the calendar grid is a record owner of the write port. A click on a free day opens the dialog of the host with the day as the
//! start, a click on an item activates it, a right click on an item opens the menu of the host's lines (edit, delete); the keys that walk
//! the cursor and a right click on a free day open nothing. Pictures: `FS_COMP_SHOTS=<dir>` keeps them (scenes `cal-quick-add`, `cal-menu`).
//!
//! Tests: the real shell and overlays of the app, the real calendar view over fixed rows of November 2026 and a fake host.
//!
//! Mutants (each makes a test here red): `CalendarGrid::select_slot` does not tell `quick_add` (`a_click_on_a_free_day_asks_with_the_day`);
//! the click handlers drop the left-button guard (`a_right_click_on_a_free_day_opens_nothing`); `item_menu` is not wired
//! (`a_right_click_on_an_item_opens_the_menu_of_the_host`); `prefill` is not applied (`a_click_on_a_free_day_asks_with_the_day`).
#![allow(clippy::pedantic)]

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ask_common::menu_common::{Harness, composed};
use ask_common::{say, sheet};
use fs_components_app::{AppWidget, AskEnv, AskWords, BlincOverlays, Element, Screen, Surface};
use fs_components_calendar_grid::Day;
use fs_components_calendar_grid::form_view::View;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::states::Load;
use fs_components_fields::Look;
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_form::menu::{Asks, MenuLine};
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;
use fs_components_words::Locale;

type Log = Arc<Mutex<Vec<String>>>;

struct Host(Log, bool);

impl FormWrite for Host {
    fn can(&self, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Ok(WriteDone::default())
    }
    fn menu_lines(&self, record: Option<&str>) -> Vec<MenuLine> {
        let line = |entry: &str, label: &str| {
            let mut l = MenuLine::plain(entry.to_owned());
            label.clone_into(&mut l.label);
            l
        };
        record.map_or_else(Vec::new, |_| {
            vec![
                line("event.update", "Edit").asking(Asks::Fields),
                line("event.delete", "Delete").asking(Asks::Confirm { danger: true }),
            ]
        })
    }
    fn ask_of(&self, g: Gesture<'_>, _r: Option<&str>) -> Result<Option<CommandAsk>, WriteRefused> {
        let field = |n: &str, k: AskKind, l: &str| AskItem::Field(AskField::new(n, k, l));
        Ok(
            (g.trigger == "quick-add" && !g.answered).then(|| CommandAsk {
                title: "New event".to_owned(),
                items: if self.1 {
                    vec![field("label", AskKind::Text, "Title")]
                } else {
                    vec![
                        field("label", AskKind::Text, "Title"),
                        field("start", AskKind::Date, "Start"),
                        field("end", AskKind::Date, "End"),
                        field("all-day", AskKind::Flag, "All day"),
                    ]
                },
                confirm: None,
            }),
        )
    }
    fn fire(
        &self,
        g: Gesture<'_>,
        r: Option<&str>,
        a: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        let names: Vec<String> = a
            .iter()
            .map(|x| format!("{}={:?}", x.name, x.value))
            .collect();
        self.0.lock().unwrap().push(format!(
            "{} {} {} answered={} {names:?}",
            g.trigger,
            g.entry.unwrap_or("-"),
            r.unwrap_or("-"),
            g.answered
        ));
        Ok(WriteDone::default())
    }
}

fn input() -> FormInput {
    let row = |k: &str, l: &str, s: &str, e: &str| {
        FormRow::of(
            k,
            &[("label", l), ("start", s), ("end", e), ("all-day", "true")],
        )
    };
    FormInput {
        form: "bars-in-time@1.1.0".to_owned(),
        rows: vec![row("offsite", "Offsite", "2026-11-03", "2026-11-04")],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

struct Page(String, Arc<dyn BlincMounted>);

impl Surface for Page {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        Box::new(self.1.build(width, height))
    }
    fn styles(&self) -> String {
        format!("{}{}", fs_components_widgets::styles(), self.0)
    }
}

struct Rig {
    h: Harness,
    log: Log,
}

fn rig(style: StyleId, dark: bool) -> Rig {
    rig_with(style, dark, false)
}

/// `title_only`: the host asks for the title alone (no field for the day).
fn rig_with(style: StyleId, dark: bool, title_only: bool) -> Rig {
    let log = Log::default();
    let overlays = BlincOverlays::new(Arc::new(|k: &str| k.to_owned())).with_dialogs(
        AskEnv::new(Look::new(style, dark))
            .say(say())
            .words(AskWords::default()),
    );
    let ctx = DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (style, dark),
        Arc::new(|k: &str| k.to_owned()),
        Locale::english(),
        Arc::new(Host(Arc::clone(&log), title_only)),
        Arc::new(input),
    )
    .with_overlays(Arc::new(overlays));
    let mounted: Arc<dyn BlincMounted> =
        Arc::from(View.mount_on(&input(), ctx, Day::new(2026, 11, 10).unwrap()));
    let app = AppWidget::new(
        "Cal",
        vec![Screen::new("a", "A", Arc::new(Page(sheet(style), mounted)))],
    )
    .unwrap();
    Rig {
        h: Harness::new(app, 900.0, 640.0),
        log,
    }
}

fn shoot(r: &Rig, scene: &str, style: StyleId, dark: bool) {
    let Some(dir) = std::env::var_os("FS_COMP_SHOTS").map(PathBuf::from) else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    let tone = if dark { "dark" } else { "light" };
    let path = dir.join(format!("{scene}-{}-{tone}.png", style.name()));
    let canvas = Canvas::new(900, 640, r.h.app.styles());
    match draw_to_png(&canvas, |w, h| composed(&r.h.app, w, h), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
        other => other.unwrap(),
    }
}

#[test]
fn a_click_on_a_free_day_asks_with_the_day() {
    let mut r = rig(StyleId::Admin, false);
    // the month of 10 November opens on 26 October: cell 18 is the 13th
    r.h.click("cal-cell-18");
    r.h.settle();
    assert!(r.h.has("ask"), "the dialog of the host is open");
    assert!(
        r.log.lock().unwrap().is_empty(),
        "nothing fired before the answer"
    );
    shoot(&r, "cal-quick-add", StyleId::Admin, false);
    r.h.click("ask-f-label-0");
    for ch in "Dentist".chars() {
        r.h.tree
            .broadcast_text_input_event(ch, false, false, false, false);
        r.h.frame();
    }
    r.h.click("ask-ok");
    assert_eq!(
        *r.log.lock().unwrap(),
        [sent_by_quick_add("2026-11-13")],
        "the day clicked went out as start and end (the SAME day: the last day, as the reader takes it) with the title"
    );
}

/// What the host must hear after "Dentist" was typed on Friday 13 November.
fn sent_by_quick_add(stamp: &str) -> String {
    format!(
        "quick-add - - answered=true {:?}",
        [
            "label=Text(\"Dentist\")".to_owned(),
            format!("start=Time(\"{stamp}\")"),
            format!("end=Time(\"{stamp}\")"),
            "all-day=Flag(true)".to_owned()
        ]
    )
}

#[test]
fn the_day_clicked_goes_out_even_when_the_host_asks_for_the_title_alone() {
    let mut r = rig_with(StyleId::Admin, false, true);
    r.h.click("cal-cell-18");
    r.h.settle();
    r.h.click("ask-f-label-0");
    for ch in "Dentist".chars() {
        r.h.tree
            .broadcast_text_input_event(ch, false, false, false, false);
        r.h.frame();
    }
    r.h.click("ask-ok");
    assert_eq!(
        *r.log.lock().unwrap(),
        [sent_by_quick_add("2026-11-13T00:00:00")]
    );
}
#[test]
fn a_click_on_an_item_activates_it_and_a_right_click_opens_the_menu_of_the_host() {
    let mut r = rig(StyleId::Admin, false);
    r.h.click("cal-item-offsite");
    assert_eq!(
        *r.log.lock().unwrap(),
        ["activate - offsite answered=false []".to_owned()]
    );
    r.h.right_click("cal-item-offsite");
    r.h.settle();
    assert!(r.h.has("fs-app-menu-entry-event.update") && r.h.has("fs-app-menu-entry-event.delete"));
    shoot(&r, "cal-menu", StyleId::Admin, false);
}

#[test]
fn a_right_click_on_an_item_opens_the_menu_of_the_host() {
    let mut r = rig(StyleId::Simple, true);
    r.h.right_click("cal-item-offsite");
    r.h.settle();
    assert!(r.h.has("fs-app-menu-entry-event.delete"));
    assert!(
        r.log.lock().unwrap().is_empty(),
        "a right click fires nothing"
    );
}

#[test]
fn a_right_click_on_a_free_day_opens_nothing() {
    let mut r = rig(StyleId::Admin, false);
    r.h.right_click("cal-cell-18");
    r.h.settle();
    assert!(!r.h.has("ask") && r.log.lock().unwrap().is_empty());
}

/// The keyboard way to the menu of the chosen item (WCAG 2.1.1): the Menu key and Shift+F10 open it, F10 alone does not (the rule of
/// `fs_components_core::keys::is_menu` and of the shell).
#[test]
fn the_menu_key_and_shift_f10_open_the_menu_but_plain_f10_does_not() {
    let mut r = rig(StyleId::Admin, false);
    r.h.click("cal-item-offsite");
    r.h.settle();
    let press = |r: &mut Rig, code: u32, shift: bool| {
        let down = blinc_core::events::event_types::KEY_DOWN;
        r.h.tree
            .broadcast_key_event(down, code, shift, false, false, false);
        r.h.settle();
        r.h.has("fs-app-menu-entry-event.delete")
    };
    let mut keyed = false;
    for _ in 0..12 {
        r.h.key(9); // the keyboard walks until it is on the grid
        assert!(!press(&mut r, 121, false), "plain F10 opened a menu");
        if press(&mut r, 93, false) {
            keyed = true;
            r.h.key(27); // Escape closes it
            r.h.settle();
            break;
        }
    }
    assert!(keyed, "the Menu key opened nothing");
    assert!(press(&mut r, 121, true), "Shift+F10 opened nothing");
}
