//! The style sheet of all widgets of this crate.
//!
//! Pattern: none — one pure function that joins the sheets of the single widgets.

use crate::{
    agent_tree, avatar_group, badge, banner, breadcrumb, card, carousel, checklist, chip,
    column_table, detail_page, dialogs, disclosure, drop_zone, feed, field_card, file_preview,
    file_tile, grid, head_bar, help, lightbox, list_view, listbox, message_composer, message_list,
    meter, name_dialog, participant, person_face, person_picker, plan, popover, progress, select,
    share_dialog, slider, sortable_list, splitter, states, table, tabs, task_card, text_view,
    tile_grid, toast, tool_call, toolbar, tooltip, transfer_list, tree, tree_view,
};

/// The CSS of all widgets in this crate; the shell adds it to the theme once.
pub fn styles() -> String {
    [
        fs_components_styles::styles::craft_sheet::SHEET,
        text_view::STYLES,
        tree_view::STYLES,
        list_view::STYLES,
        avatar_group::STYLES,
        badge::STYLES,
        card::STYLES,
        person_face::STYLES,
        head_bar::STYLES,
        field_card::STYLES,
        detail_page::STYLES,
        tile_grid::STYLES,
        fs_components_primitives::SEARCH_FIELD_STYLES,
        transfer_list::STYLES,
        sortable_list::STYLES,
        lightbox::STYLES,
        share_dialog::STYLES,
        person_picker::STYLES,
        name_dialog::STYLES,
        dialogs::STYLES,
        toast::STYLES,
        tooltip::STYLES,
        fs_components_overlays::disabled::STYLES,
        popover::STYLES,
        banner::STYLES,
        help::STYLES,
        drop_zone::STYLES,
        tabs::STYLES,
        toolbar::STYLES,
        disclosure::STYLES,
        carousel::STYLES,
        chip::STYLES,
        checklist::STYLES,
        select::STYLES,
        slider::STYLES,
        meter::STYLES,
        progress::STYLES,
        splitter::STYLES,
        listbox::STYLES,
        tree::STYLES,
        grid::STYLES,
        table::STYLES,
        feed::STYLES,
        states::STYLES,
        tool_call::STYLES,
        participant::STYLES,
        message_list::STYLES,
        message_composer::STYLES,
        agent_tree::STYLES,
        task_card::STYLES,
        plan::STYLES,
        column_table::STYLES,
        [breadcrumb::STYLES, file_tile::STYLES, file_preview::STYLES]
            .concat()
            .as_str(),
    ]
    .concat()
}
