//! The slots `activate` and `menu` of the blocks `tile-grid` and `detail-page` through the real window input: a click on a tile, a right
//! click on a tile, a right click on a page; a grid or a page without an owner does nothing.
//!
//! Tests: the router and hit test of a window, fed by the test (`common::Input`); the owner is a recording `RowEvents`.
//!
//! Mutants (each must turn a test red):
//! - `TileGrid::rows` is not handed to the cards            -> `a_click_and_a_right_click_on_a_tile_reach_its_owner`
//! - the page does not bind the right click                 -> `a_right_click_on_the_page_tells_menu_for_its_record`

mod common;

use std::sync::{Arc, Mutex};

use common::{Input, layout, serial};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::states::Load;
use fs_components_widgets::answer::Reason;
use fs_components_widgets::detail_page::form_view::View as PageView;
use fs_components_widgets::row_commands::RowEvents;
use fs_components_widgets::tile_grid::{Tile, TileGrid};

type Log = Arc<Mutex<Vec<String>>>;

struct Owner(Log);

impl RowEvents for Owner {
    fn activate(&self, key: &str) -> Result<(), Reason> {
        self.0.lock().unwrap().push(format!("activate {key}"));
        Ok(())
    }
    fn menu(&self, key: &str, _at: (f32, f32)) -> Result<(), Reason> {
        self.0.lock().unwrap().push(format!("menu {key}"));
        Ok(())
    }
}

#[test]
fn a_click_and_a_right_click_on_a_tile_reach_its_owner() {
    let _g = serial();
    let log = Log::default();
    let grid = TileGrid::new(vec![Tile::new("k0", "Ada"), Tile::new("k1", "Grace")])
        .rows(Arc::new(Owner(Arc::clone(&log))));
    let mut tree = layout(grid.build(800.0), 800.0, 400.0);
    let mut input = Input::new();
    input.click(&mut tree, "tiles-tile-k1");
    input.right_click(&mut tree, "tiles-tile-k0");
    assert_eq!(
        *log.lock().unwrap(),
        ["activate k1".to_owned(), "menu k0".to_owned()]
    );
}

#[test]
fn a_tile_grid_without_an_owner_does_nothing() {
    let _g = serial();
    let grid = TileGrid::new(vec![Tile::new("k0", "Ada")]);
    let mut tree = layout(grid.build(800.0), 800.0, 400.0);
    let mut input = Input::new();
    input.click(&mut tree, "tiles-tile-k0");
    input.right_click(&mut tree, "tiles-tile-k0");
}

fn page_input() -> FormInput {
    FormInput {
        form: "single-record@1.2.0".to_owned(),
        rows: vec![FormRow::of("p1", &[("label", "Ada Lovelace")])],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

/// A write port whose menu lines are one plain line, so the page's menu has something to open (the overlays of the window are the
/// null ones here: the click is what is looked at, the question is `row_menu_flow` of the app).
struct Lines(Log);

impl fs_components_core::form_write::FormWrite for Lines {
    fn can(&self, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn send(
        &self,
        _c: &str,
        _r: Option<&str>,
        _a: &[fs_components_core::form_write::WriteArg],
    ) -> Result<
        fs_components_core::form_write::WriteDone,
        fs_components_core::form_write::WriteRefused,
    > {
        Ok(fs_components_core::form_write::WriteDone::default())
    }
    fn menu_lines(&self, record: Option<&str>) -> Vec<fs_components_core::menu::MenuLine> {
        self.0
            .lock()
            .unwrap()
            .push(format!("lines {}", record.unwrap_or("-")));
        vec![fs_components_core::menu::MenuLine::plain(
            "person.edit".to_owned(),
        )]
    }
}

#[test]
fn a_right_click_on_the_page_tells_menu_for_its_record() {
    let _g = serial();
    let log = Log::default();
    let ctx = DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (fs_components_styles::StyleId::Admin, false),
        Arc::new(str::to_owned),
        fs_components_words::Locale::english(),
        Arc::new(Lines(Arc::clone(&log))),
        Arc::new(page_input),
    );
    let mounted = PageView.mount(page_input(), ctx);
    let mut tree = layout(mounted.build(600.0, 400.0), 600.0, 400.0);
    Input::new().right_click(&mut tree, "detail-page");
    assert_eq!(*log.lock().unwrap(), ["lines p1".to_owned()]);
}
