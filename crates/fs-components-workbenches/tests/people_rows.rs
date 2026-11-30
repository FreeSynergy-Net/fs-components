//! The two words of a row of the people list (`activate`, `menu`; block `contact-row`) from the real tree (click, Enter, right click) and the widget's own entry points (the keys of a menu):
//! click, Enter, right click,
//! Shift+F10 and the menu key tell the program; a row it refuses does nothing and says why.
//!
//! Mutants (each must turn a test red):
//! - a click does not tell `activate`                       -> `a_click_tells_activate_and_shows_the_row`
//! - Enter does not tell `activate`                         -> `enter_on_a_row_tells_activate`
//! - a right click does not tell `menu`                     -> `a_right_click_tells_menu`
//! - Shift+F10 / the menu key does not tell `menu`          -> `shift_f10_and_the_menu_key_tell_menu_at_the_row`
//! - a refused row still shows itself or opens its menu     -> `a_row_the_program_refuses_does_nothing_and_says_why`

#[path = "people_common/mod.rs"]
mod people_common;

use std::sync::{Arc, Mutex};

use fs_components_commands::{Area, Point, Trigger};
use fs_components_widgets::answer::Reason;
use fs_components_widgets::row_commands::RowEvents;
use fs_components_workbenches::people::{MenuFor, PeopleLabels, PeopleWidget};
use people_common::{Book, harness::Harness};

type Log = Arc<Mutex<Vec<String>>>;

struct Owner {
    log: Log,
    deny: Option<&'static str>,
}

impl RowEvents for Owner {
    fn allowed(&self, _trigger: &str, key: &str) -> Result<(), Reason> {
        if self.deny == Some(key) {
            Err(Reason::new("row-locked", "This person is locked."))
        } else {
            Ok(())
        }
    }
    fn activate(&self, key: &str) -> Result<(), Reason> {
        self.log.lock().unwrap().push(format!("activate {key}"));
        Ok(())
    }
    fn menu(&self, key: &str, at: (f32, f32)) -> Result<(), Reason> {
        self.log
            .lock()
            .unwrap()
            .push(format!("menu {key} {} {}", at.0, at.1));
        Ok(())
    }
    fn refused(&self, key: &str, reason: &Reason) {
        self.log
            .lock()
            .unwrap()
            .push(format!("refused {key} {}", reason.code));
    }
}

fn widget(deny: Option<&'static str>) -> (PeopleWidget, Log) {
    let log = Log::default();
    let owner = Arc::new(Owner {
        log: Arc::clone(&log),
        deny,
    });
    let w = PeopleWidget::new(
        Arc::new(Book::with(&["ada", "bob"])),
        PeopleLabels::default(),
    )
    .on_rows(owner);
    (w, log)
}

fn seen(log: &Log) -> Vec<String> {
    log.lock().unwrap().clone()
}

fn selected(w: &PeopleWidget) -> Option<String> {
    w.with_state(|s| s.selected().map(str::to_owned))
}

#[test]
fn a_click_tells_activate_and_shows_the_row() {
    let (w, log) = widget(None);
    let mut h = Harness::new(w.clone(), 900.0, 600.0);
    h.click("bob");
    assert_eq!(seen(&log), ["activate bob"]);
    assert_eq!(selected(&w).as_deref(), Some("bob"));
}

#[test]
fn enter_on_a_row_tells_activate() {
    let (w, log) = widget(None);
    let mut h = Harness::new(w, 900.0, 600.0);
    assert!(h.tab_to("bob"));
    h.press_key(13);
    assert_eq!(seen(&log), ["activate bob"]);
}

#[test]
fn a_right_click_tells_menu() {
    let (w, log) = widget(None);
    let mut h = Harness::new(w, 900.0, 600.0);
    h.right_click("bob");
    let log = seen(&log);
    assert_eq!(log.len(), 1, "{log:?}");
    assert!(log[0].starts_with("menu bob "), "{log:?}");
}

#[test]
fn shift_f10_and_the_menu_key_tell_menu_at_the_row() {
    let (w, log) = widget(None);
    let area = Area {
        x: 10.0,
        y: 20.0,
        width: 200.0,
        height: 40.0,
    };
    w.open_menu(
        &MenuFor::Row("bob".into()),
        Trigger::ShiftF10 { element: area },
    );
    w.open_menu(
        &MenuFor::Row("bob".into()),
        Trigger::MenuKey { element: area },
    );
    let at = Trigger::MenuKey { element: area }.point();
    let want = format!("menu bob {} {}", at.x, at.y);
    assert_eq!(seen(&log), [want.clone(), want]);
    // a hung-under-the-row point, never the origin
    assert!(at.x >= 10.0 && at.y >= 20.0);
}

#[test]
fn a_row_the_program_refuses_does_nothing_and_says_why() {
    let (w, log) = widget(Some("bob"));
    let hooked = Arc::new(Mutex::new(0u32));
    let count = Arc::clone(&hooked);
    let w = w.on_context(Arc::new(move |_, _, _| *count.lock().unwrap() += 1));
    let mut h = Harness::new(w.clone(), 900.0, 600.0);
    h.click("bob");
    h.right_click("bob");
    w.open_menu(
        &MenuFor::Row("bob".into()),
        Trigger::Pointer {
            at: Point { x: 1.0, y: 1.0 },
            shift: false,
        },
    );
    assert_eq!(seen(&log), ["refused bob row-locked"; 3]);
    assert_eq!(
        selected(&w).as_deref(),
        Some("ada"),
        "a refused row is not shown"
    );
    assert_eq!(*hooked.lock().unwrap(), 0, "no menu opened");
}

// ---- the real owner (`FireRow`) against a host like the gate of `fs-forms-run` ----------------------------------------------------

use fs_components_core::form_write::{
    FormWrite, Gesture, WriteArg, WriteDone, WriteRefused, trigger,
};
use fs_components_widgets::row_commands::FireRow;

/// Two menu actions: `menu` without an entry is ambiguous; the record `locked` may fire nothing.
struct Gate;

impl FormWrite for Gate {
    fn can(&self, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Ok(WriteDone::default())
    }
    fn may_fire(&self, g: Gesture<'_>, record: Option<&str>) -> Result<(), WriteRefused> {
        if record == Some("bob") {
            return Err(WriteRefused::new("locked"));
        }
        match (g.trigger, g.entry) {
            (trigger::MENU, None) => Err(WriteRefused::ambiguous(trigger::MENU)),
            _ => Ok(()),
        }
    }
    fn fire(
        &self,
        g: Gesture<'_>,
        r: Option<&str>,
        _a: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.may_fire(g, r).map(|()| WriteDone::default())
    }
}

#[test]
fn with_two_menu_actions_the_own_context_menu_is_not_blocked_and_a_locked_person_says_why() {
    let hooked = Arc::new(Mutex::new(0u32));
    let count = Arc::clone(&hooked);
    let w = PeopleWidget::new(
        Arc::new(Book::with(&["ada", "bob"])),
        PeopleLabels::default(),
    )
    .on_context(Arc::new(move |_, _, _| *count.lock().unwrap() += 1))
    .on_rows(Arc::new(FireRow::new(
        Arc::new(Gate),
        Arc::new(|c: &str| format!("said {c}")),
    )));
    let at = Trigger::Pointer {
        at: Point { x: 1.0, y: 1.0 },
        shift: false,
    };
    w.open_menu(&MenuFor::Row("ada".into()), at);
    assert_eq!(
        *hooked.lock().unwrap(),
        1,
        "gesture-ambiguous is no lock: the menu opens"
    );
    // a locked person: no menu, and the reason is the notice of the detail area
    w.open_menu(&MenuFor::Row("bob".into()), at);
    assert_eq!(*hooked.lock().unwrap(), 1);
    assert_eq!(
        w.with_state(|s| s.notice().map(str::to_owned)).as_deref(),
        Some("said locked")
    );
}
