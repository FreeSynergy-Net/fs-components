//! Support of `select_form_view`: the places of the description (`tests/data/select_forms.json`), a recording host and window, the rig.
//!
//! Pattern: Test double.
#![allow(dead_code, clippy::pedantic)]

use std::sync::{Arc, Mutex};

use fs_components_core::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{
    FormWrite, Gesture, WriteArg, WriteDone, WriteRefused, WriteValue,
};
use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_core::page_scope::MemoryScope;
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_widgets::select::form_view::View;
use fs_components_words::Locale;
use serde_json::Value;

const FIXTURE: &str = include_str!("../data/select_forms.json");

/// One place of the description: the scope, the word of the kind and the command that creates.
pub struct Place {
    pub scope: String,
    pub what: String,
    pub create: String,
    pub record: String,
}

pub fn places() -> Vec<Place> {
    let doc: Value = serde_json::from_str(FIXTURE).unwrap();
    doc["places"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            // the form of the place exists in the forms of the module and says which channel is the label
            let src = &p["source"];
            let form = doc["forms"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| {
                    f["module"] == src["module"]
                        && format!(
                            "{}@{}",
                            f["name"].as_str().unwrap(),
                            f["version"].as_str().unwrap()
                        ) == src["form"].as_str().unwrap()
                })
                .expect("the form of the place is declared by its module");
            assert_eq!(form["map"]["label"], "label");
            Place {
                scope: src["scope"].as_str().unwrap().to_owned(),
                what: p["what"].as_str().unwrap().to_owned(),
                create: p["create"].as_str().unwrap().to_owned(),
                record: format!("urn:{}:new", src["scope"].as_str().unwrap()),
            }
        })
        .collect()
}

pub type Asked = Arc<Mutex<Vec<AskRequest>>>;

/// A window that keeps the questions.
pub struct Window(Asked);

impl Overlays for Window {
    fn open_menu(&self, _req: MenuRequest) {}

    fn ask(&self, req: AskRequest) {
        self.0.lock().unwrap().push(req);
    }

    fn toast(&self, _text: &str, _undo: bool) {}
}

/// A host that binds `create`: it asks for a name and (for planning) the board, records what it was sent.
pub struct Host {
    place: Arc<Place>,
    sent: Arc<Mutex<Vec<String>>>,
    may: bool,
}

impl FormWrite for Host {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        false
    }

    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("unsupported"))
    }

    fn may_fire(&self, gesture: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        if self.may && gesture.trigger == "create" {
            Ok(())
        } else {
            Err(WriteRefused::unbound(gesture.trigger))
        }
    }

    fn ask_of(
        &self,
        _g: Gesture<'_>,
        _r: Option<&str>,
    ) -> Result<Option<CommandAsk>, WriteRefused> {
        let mut name = AskField::new("name", AskKind::Text, "Name");
        name.required = true;
        let mut owner = AskField::new("scope-of", AskKind::Text, "Scope");
        owner.context = Some(self.place.scope.clone());
        Ok(Some(CommandAsk {
            title: self.place.create.clone(),
            items: vec![AskItem::Field(name), AskItem::Field(owner)],
            confirm: None,
        }))
    }

    fn fire(
        &self,
        g: Gesture<'_>,
        _r: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        assert!(g.answered && g.trigger == "create");
        let name = match args
            .iter()
            .find(|a| a.name == "name")
            .map(|a| a.value.clone())
        {
            Some(WriteValue::Text(t)) if !t.is_empty() => t,
            _ => return Err(WriteRefused::at_field("required", "name")),
        };
        self.sent
            .lock()
            .unwrap()
            .push(format!("{} {name}", self.place.create));
        Ok(WriteDone {
            record: Some(self.place.record.clone()),
            text: None,
        })
    }
}

pub fn input(rows: &[(&str, &str)]) -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: rows
            .iter()
            .map(|(k, l)| FormRow::of(k, &[("label", l)]))
            .collect(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

/// The context of a place: the host, the window and the data the reread gives (the new record shows up after a create).
pub struct Rig {
    pub mounted: Box<dyn BlincMounted>,
    pub scope: MemoryScope,
    pub asked: Asked,
    pub sent: Arc<Mutex<Vec<String>>>,
}

pub fn rig(place: &Place, may: bool, rows: &[(&str, &str)]) -> Rig {
    let (asked, sent): (Asked, _) = Default::default();
    let place = Arc::new(Place {
        scope: place.scope.clone(),
        what: place.what.clone(),
        create: place.create.clone(),
        record: place.record.clone(),
    });
    let after = input(&[(&place.record, "Made")]);
    let ctx = DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default()
            .with_option("scope", place.scope.clone()),
        (StyleId::Admin, false),
        Arc::new({
            let what = place.what.clone();
            move |k| {
                if k == "select.what" {
                    what.clone()
                } else {
                    k.to_owned()
                }
            }
        }),
        Locale::english(),
        Arc::new(Host {
            place: Arc::clone(&place),
            sent: Arc::clone(&sent),
            may,
        }),
        Arc::new(move || after.clone()),
    )
    .with_overlays(Arc::new(Window(Arc::clone(&asked))));
    let scope = MemoryScope::default();
    let mounted = View::with_scope(Arc::new(scope.clone())).mount(input(rows), ctx);
    Rig {
        mounted,
        scope,
        asked,
        sent,
    }
}
