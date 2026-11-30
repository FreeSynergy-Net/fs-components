//! What the tests of the row menu share: a window with a page of task rows (or the empty state), a fake host (`menu_lines`, `ask_of`,
//! `fire`) and a row whose commands go through `BlincOverlays`.
//!
//! Tests: Test fixture.

#![allow(dead_code)]

#[path = "../ask_common/mod.rs"]
pub mod ask_common;

use std::sync::{Arc, Mutex};

use ask_common::menu_common::Harness;
use ask_common::{delete_person, edit_person, say, sheet};
use blinc_layout::div::div;
use blinc_layout::text::text;
use fs_components_app::{AppWidget, AskEnv, AskWords, BlincOverlays, Element, Screen, Surface};
use fs_components_fields::Look;
use fs_components_form::ask::CommandAsk;
use fs_components_form::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_form::menu::{Asks, MenuLine};
use fs_components_styles::StyleId;
use fs_components_widgets::row_commands::{FireRow, Outcome, RowCommands};

pub type Log = Arc<Mutex<Vec<String>>>;

pub struct Page(pub String, pub bool);

impl Surface for Page {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        let mut page = div()
            .id("page")
            .w(width)
            .h(height)
            .p(24.0)
            .flex_col()
            .gap(8.0);
        if self.1 {
            page = page
                .child(text("No tasks yet").id("empty-title"))
                .child(text("New task\u{2026}").id("new-task"));
        } else {
            for (key, title) in [
                ("t1", "Buy milk"),
                ("t2", "Call the garage"),
                ("t3", "Plan the week"),
            ] {
                page = page.child(div().id(format!("row-{key}")).h(32.0).child(text(title)));
            }
        }
        Box::new(page)
    }
    fn styles(&self) -> String {
        format!("{}{}", fs_components_widgets::styles(), self.0)
    }
}

/// A host that knows three tasks: `t1` (delete asks), `t2` (delete can be taken back), `t3` (delete locked).
pub struct Host {
    pub log: Log,
    pub refuse: Mutex<bool>,
}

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
        let delete = line("task.delete", "Delete");
        vec![
            line("task.edit", "Edit").asking(Asks::Fields),
            match record {
                Some("t2") => delete.asking(Asks::Undoable),
                Some("t3") => delete.locked(WriteRefused::new("no-right")),
                _ => delete.asking(Asks::Confirm { danger: true }),
            },
        ]
    }
    fn ask_of(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
    ) -> Result<Option<CommandAsk>, WriteRefused> {
        Ok(match gesture.entry {
            // a delete that can be taken back (`t2`) asks nothing
            Some("task.delete") if record == Some("t2") => None,
            Some("task.edit") => Some(edit_person()),
            Some("task.delete") if !gesture.answered => Some(delete_person()),
            _ => None,
        })
    }
    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        if gesture.answered && *self.refuse.lock().unwrap() {
            let mut refused = WriteRefused::new("name-taken");
            refused.params.push(("field".to_owned(), "name".to_owned()));
            return Err(refused);
        }
        let names: Vec<String> = args.iter().map(|a| a.name.clone()).collect();
        self.log.lock().unwrap().push(format!(
            "{} {} answered={} {names:?}",
            gesture.entry.unwrap_or("-"),
            record.unwrap_or("-"),
            gesture.answered
        ));
        Ok(WriteDone::default())
    }
}

pub struct Rig {
    pub h: Harness,
    pub row: RowCommands,
    pub log: Log,
    pub host: Arc<Host>,
    pub undone: Arc<Mutex<u32>>,
    pub focused: Arc<Mutex<Vec<String>>>,
}

pub fn rig(record: &str) -> Rig {
    rig_with(record, StyleId::Admin, false, false)
}

/// The same in `style`, light or dark, with the empty state instead of rows when `empty`.
pub fn rig_with(record: &str, style: StyleId, dark: bool, empty: bool) -> Rig {
    let app = AppWidget::new(
        "Rows",
        vec![Screen::new("a", "A", Arc::new(Page(sheet(style), empty)))],
    )
    .unwrap();
    let h = Harness::new(app, 700.0, 800.0);
    let log = Log::default();
    let host = Arc::new(Host {
        log: Arc::clone(&log),
        refuse: Mutex::new(false),
    });
    let (undone, focused) = (Arc::new(Mutex::new(0)), Arc::new(Mutex::new(Vec::new())));
    let (u, f) = (Arc::clone(&undone), Arc::clone(&focused));
    let overlays = BlincOverlays::new(Arc::new(|k: &str| k.to_owned()))
        .with_dialogs(
            AskEnv::new(Look::new(style, dark))
                .say(say())
                .words(AskWords::default()),
        )
        .with_undo(Arc::new(move || *u.lock().unwrap() += 1))
        .with_focus(Arc::new(move |id| f.lock().unwrap().push(id.to_owned())));
    let fire = FireRow::new(host.clone(), Arc::new(|c: &str| c.to_owned()))
        .with_overlays(Arc::new(overlays));
    let row = RowCommands::new(format!("row-{record}"), record, Arc::new(fire));
    Rig {
        h,
        row,
        log,
        host,
        undone,
        focused,
    }
}

impl Rig {
    pub fn open_menu(&mut self) {
        assert_eq!(self.row.menu_at((300.0, 160.0)), Outcome::Menu);
        self.h.rebuild();
        self.h.settle();
    }
    pub fn logged(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }
}
