//! What the tests of the command dialog share: a window with the real overlay stack, a host that records what it was given, and
//! the asks (create a person, edit with a locked field, delete).
//!
//! Tests: Test fixture.

#![allow(dead_code)]

#[path = "../menu_common/mod.rs"]
pub mod menu_common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use blinc_layout::div::div;
use fs_components_app::{AppWidget, AskEnv, AskSlot, AskWords, Element, Screen, Surface, open_ask};
use fs_components_fields::{Look, Say};
use fs_components_form::ask::{AskRefused, CommandAsk};
use fs_components_form::choice_source::ChoiceSource;
use fs_components_form::form_write::WriteArg;
use fs_components_form::overlays::AskRequest;
use fs_components_styles::StyleId;
mod asks;
#[allow(unused_imports)]
pub use asks::{create_person, create_person_filled, delete_person, edit_person, nested, not_yet};
pub use menu_common::Harness;

/// A page with the sheet of the style (the tokens of the dialog come from there).
struct Page(String);

impl Surface for Page {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        Box::new(div().id("page").w(width).h(height))
    }

    fn styles(&self) -> String {
        format!(
            "{}{}{}",
            fs_components_widgets::styles(),
            fs_components_fields::field_styles(),
            self.0
        )
    }
}

/// The host's answers and what it saw.
#[derive(Default)]
pub struct Host {
    pub submitted: Mutex<Vec<Vec<WriteArg>>>,
    pub refuse: Mutex<Option<AskRefused>>,
    pub cancelled: AtomicUsize,
    pub focused: Mutex<Vec<String>>,
}

pub struct Rig {
    pub h: Harness,
    pub host: Arc<Host>,
    pub slot: AskSlot,
    /// Where the options of a field with a source come from.
    pub choices: Option<Arc<dyn ChoiceSource>>,
    /// The environment the dialog was opened with (a host keeps a clone to call `refresh`).
    pub env: Option<AskEnv>,
}

pub fn say() -> Arc<dyn Say> {
    Arc::new(|key: &str| {
        if let Some(rest) = key.strip_prefix("hint.") {
            let last = rest.rsplit('.').next().unwrap_or(rest);
            let mut c = last.chars();
            return c
                .next()
                .map_or_else(String::new, |f| f.to_uppercase().chain(c).collect());
        }
        match key {
            "reason.name-taken" => "A person with this name exists already.".to_owned(),
            "reason.no-right" => "You may not change this.".to_owned(),
            "reason.stored" => "Kept by the account.".to_owned(),
            k if k.starts_with("problem.") => format!("Not a valid value ({k})."),
            k => k.to_owned(),
        }
    })
}

pub fn sheet(style: StyleId) -> String {
    fs_components_styles::styles::block_tokens::sheet(fs_components_styles::style(style))
}

/// A window of `size` with the sheet of `style`; the dialog is opened with `ask`.
pub fn rig(ask: CommandAsk, style: StyleId, dark: bool, size: (f32, f32)) -> Rig {
    rig_with(ask, style, dark, size, None)
}

/// The same with a source of people for the person fields.
pub fn rig_with(
    ask: CommandAsk,
    style: StyleId,
    dark: bool,
    size: (f32, f32),
    people: Option<Arc<dyn fs_components_widgets::person_picker::CandidateSource>>,
) -> Rig {
    rig_all(ask, style, dark, size, people, None)
}

/// The same with a source of options for the fields with a source.
pub fn rig_choices(ask: CommandAsk, size: (f32, f32), choices: Arc<dyn ChoiceSource>) -> Rig {
    rig_all(ask, StyleId::Admin, false, size, None, Some(choices))
}

fn rig_all(
    ask: CommandAsk,
    style: StyleId,
    dark: bool,
    size: (f32, f32),
    people: Option<Arc<dyn fs_components_widgets::person_picker::CandidateSource>>,
    choices: Option<Arc<dyn ChoiceSource>>,
) -> Rig {
    let app = AppWidget::new(
        "Ask",
        vec![Screen::new("a", "A", Arc::new(Page(sheet(style))))],
    )
    .unwrap();
    let h = Harness::new(app, size.0, size.1);
    let host = Arc::new(Host::default());
    let mut r = Rig {
        h,
        host,
        slot: AskSlot::default(),
        choices,
        env: None,
    };
    r.open(ask, style, dark, people);
    r
}

impl Rig {
    pub fn open(
        &mut self,
        ask: CommandAsk,
        style: StyleId,
        dark: bool,
        people: Option<Arc<dyn fs_components_widgets::person_picker::CandidateSource>>,
    ) {
        let host = Arc::clone(&self.host);
        let (on_submit, on_cancel) = (Arc::clone(&host), Arc::clone(&host));
        let req = AskRequest {
            origin: "row-1".to_owned(),
            ask,
            on_submit: Arc::new(move |args| {
                if let Some(refused) = host.refuse.lock().unwrap().clone() {
                    return Err(refused);
                }
                on_submit.submitted.lock().unwrap().push(args);
                Ok(())
            }),
            on_cancel: Arc::new(move || {
                on_cancel.cancelled.fetch_add(1, Ordering::SeqCst);
            }),
        };
        let focus_host = Arc::clone(&self.host);
        let mut env = AskEnv::new(Look::new(style, dark))
            .say(say())
            .words(AskWords::default());
        if let Some(source) = people {
            env = env.people(source);
        }
        if let Some(source) = &self.choices {
            env = env.choices(Arc::clone(source));
        }
        let focus: fs_components_widgets::focus::FocusTo =
            Arc::new(move |id: &str| focus_host.focused.lock().unwrap().push(id.to_owned()));
        self.env = Some(env.clone());
        open_ask(&req, &env, &focus, &self.slot);
        self.h.rebuild();
        self.h.settle();
    }

    /// Click into the part `id` and type `text`, one character per frame, as a keyboard does.
    pub fn type_into(&mut self, id: &str, text: &str) {
        self.h.click(id);
        for ch in text.chars() {
            self.h
                .tree
                .broadcast_text_input_event(ch, false, false, false, false);
            self.h.frame();
        }
    }

    /// A key down as the window broadcasts it to the elements that listen (the frame of a dialog), then a frame.
    pub fn press(&mut self, code: u32) {
        self.h.tree.broadcast_key_event(
            blinc_core::events::event_types::KEY_DOWN,
            code,
            false,
            false,
            false,
            false,
        );
        self.h.frame();
    }

    pub fn submitted(&self) -> Vec<Vec<WriteArg>> {
        self.host.submitted.lock().unwrap().clone()
    }

    pub fn cancelled(&self) -> usize {
        self.host.cancelled.load(Ordering::SeqCst)
    }

    pub fn focused(&self) -> Vec<String> {
        self.host.focused.lock().unwrap().clone()
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.slot.close();
    }
}
