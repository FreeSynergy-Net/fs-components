//! The elements of the time picker: the field, the list.
//!
//! Pattern: Adapter over Blinc's `text_input` (as the fields of `fs-components-fields` do: our font, our heights; `fs-components-fields`
//! has no type for a time of day alone, only `dateTime` with a date part, so the text is read here by [`super::model::read_typed`])
//! and over the option classes of the listbox of `fs-components-lists` (its styles, its marks); the list itself is built here because
//! the listbox picks when the cursor moves, and here Enter chooses.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use blinc_layout::widgets::scroll::scroll;
use blinc_layout::widgets::text_input::text_input;
use fs_components_fields::Look;

use super::core::{Core, LIST, ROW};
use super::model::{ENTRIES, entry, format};
use crate::view::bind_keys;

/// The field: the text of the picker, drawn again from it (so the keyboard is never taken by a redraw while typing, only by a choice).
pub(super) fn field(core: &Arc<Core>, look: Look, hint: &str, width: f32) -> Div {
    let (s, pal) = (look.style, look.palette());
    let (on, step, keys) = (Arc::clone(core), Arc::clone(core), Arc::clone(core));
    let open = core.popover.is_open();
    let input = fs_components_primitives::with_field_font(text_input(&core.data))
        .id(&core.field_id)
        .h(s.heights.control)
        .text_size(s.text.body)
        .rounded(s.radii.control)
        .border(1.0, Look::color(pal.border))
        .idle_bg_color(Look::color(pal.field))
        .text_color(Look::color(pal.text))
        .placeholder_color(Look::color(pal.text_weak))
        .cursor_color(Look::color(pal.accent_text))
        .selection_color(Look::color(pal.selected))
        .placeholder(hint)
        .w_full()
        .on_step(move |delta| step.step(-delta))
        .on_change(move |_| {
            let text = on.text();
            on.typed(&text);
        });
    // the arrows step the list (up = the earlier time, so the direction of the number field is turned); Enter chooses the marked
    // entry while the list is open, Escape closes it
    div()
        .w(width)
        .attr("role", "combobox")
        .attr("aria-haspopup", "listbox")
        .attr("aria-expanded", if open { "true" } else { "false" })
        .attr("aria-controls", core.list_id.clone())
        .on_key_down(move |ctx| {
            if keys.popover.is_open() {
                match ctx.key_code {
                    13 => keys.choose_cursor(),
                    27 => {
                        keys.popover.close();
                    }
                    _ => {}
                }
            }
        })
        .child(input)
}

/// The list in the popover: 96 entries in a scroll, the marked one and the chosen one told by class.
pub(super) fn panel(core: &Arc<Core>, name: &str) -> Div {
    core.prepare();
    let (rows, keys) = (Arc::clone(core), Arc::clone(core));
    let list = bind_keys(
        div()
            .id(core.list_id.clone())
            .class("fs-listbox")
            .attr("role", "listbox")
            .attr("aria-label", name)
            .child(core.list.region("times", move || rows_of(&rows))),
        Arc::new(move |key| {
            use fs_components_widgets::Key;
            match key {
                Key::Up => keys.step(-1),
                Key::Down => keys.step(1),
                Key::Home => keys.jump(false),
                Key::End => keys.jump(true),
                Key::Enter | Key::Activate => keys.choose_cursor(),
                _ => return false,
            }
            true
        }),
    );
    div().child(
        scroll()
            .id(format!("{}-scroll", core.id))
            .w(120.0)
            .h(LIST)
            .bind(&core.scroll)
            .content(list),
    )
}

fn rows_of(core: &Arc<Core>) -> Div {
    let (cursor, value) = (core.cursor(), core.value());
    let mut column = div().flex_col();
    for i in 0..ENTRIES {
        let minute = entry(i);
        let label = format(minute);
        let mut one = div()
            .id(format!("{}-opt-{}", core.id, label.replace(':', "")))
            .class("fs-option")
            .attr("role", "option")
            .attr(
                "aria-selected",
                if value == Some(minute) {
                    "true"
                } else {
                    "false"
                },
            )
            .h(ROW);
        if value == Some(minute) {
            one = one.class("fs-option-picked");
        }
        if cursor == Some(i) {
            one = one.class("fs-option-current");
        }
        let this = Arc::clone(core);
        column = column.child(
            one.on_click(move |_| this.choose(i))
                .child(text(label).class("fs-option-label")),
        );
    }
    column
}
