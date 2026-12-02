//! The block `field-groups` as a [`FormView`] of the form `fields-in-groups@^1.0.0`: the fields of a module in titled groups.
//!
//! Pattern: Abstract Factory (`View`) – the name of the widget (`FieldGroups`) makes the mounted part, like every view in `views()`; the
//! mounted part is an Adapter: it reads the records as an `AskItem` tree ([`super::adapt`]) and hands them to the `FieldGroups` that
//! the command dialog draws too. It draws nothing itself.

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_view::prelude::*;
use fs_components_fields::Look;
use fs_components_form::form_read::FormInput;
use fs_components_widgets::disabled::Labels;
use fs_components_words::Localized;

use super::adapt::items;
use super::env::Env;
use super::groups::FieldGroups;

/// The widget this view is (`widget` of the block `field-groups`).
pub const WIDGET: &str = "FieldGroups";

/// The view of the block `field-groups`.
#[derive(Clone, Copy, Debug, Default)]
pub struct View;

impl FormView for View {
    fn widget(&self) -> &'static str {
        WIDGET
    }
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        Box::new(MountedFieldGroups {
            groups: Mutex::new(groups(&input, &ctx)),
            ctx,
        })
    }
}

/// The groups of `input`, in the look, words and language of the window.
fn groups(input: &FormInput, ctx: &DrawCtx) -> FieldGroups {
    let say = Arc::clone(&ctx.say);
    let looks = Look::new(ctx.look.0, ctx.look.1);
    let env = Env::new(looks)
        .say(Arc::new(move |key: &str| say(key)))
        .unsupported_words(Labels::for_locale(&ctx.locale));
    FieldGroups::new(&items(input, &*ctx.say, &*ctx.write), env)
}

struct MountedFieldGroups {
    groups: Mutex<FieldGroups>,
    ctx: DrawCtx,
}

impl BlincMounted for MountedFieldGroups {
    fn build(&self, width: f32, _height: f32) -> Div {
        let groups = self.groups.lock().unwrap_or_else(PoisonError::into_inner);
        div().w(width).child(groups.build())
    }
}

impl Mounted for MountedFieldGroups {
    fn refresh(&self, input: FormInput) {
        *self.groups.lock().unwrap_or_else(PoisonError::into_inner) = groups(&input, &self.ctx);
    }
}
