//! `tree`: what a person asked is told as a `TreeIntent` (select, toggle, activate, menu), `*` opens the closed siblings of the item
//! (APG), `on_pick` keeps working beside the intents, and a host that listens to nothing is left alone (`TreeEvents` defaults).
//!
//! Tests: the in-process keyboard on the handle (no window).

use std::sync::{Arc, Mutex};

use fs_components_widgets::tree::{Tree, TreeEvents, TreeIntent};
use fs_components_widgets::tree_view::TreeNode;
use fs_components_widgets::{Key, KeyEvent};

type Seen = Arc<Mutex<Vec<TreeIntent>>>;

fn nodes() -> Vec<TreeNode> {
    let parent = |k: &str, kid: &str| {
        let mut n = TreeNode::new(k, k);
        n.children = vec![TreeNode::new(kid, kid)];
        n
    };
    vec![
        parent("a", "a1"),
        TreeNode::new("leaf", "leaf"),
        parent("b", "b1"),
        parent("c", "c1"),
    ]
}

fn listening() -> (Tree, Seen) {
    let seen = Seen::default();
    let s = Arc::clone(&seen);
    let tree =
        Tree::new(&nodes()).on_intent(move |i: &TreeIntent| s.lock().unwrap().push(i.clone()));
    (tree, seen)
}

fn star(t: &Tree) -> bool {
    let mut e = KeyEvent::new(Key::Other(56));
    e.shift = true;
    t.press(e)
}

fn press(t: &Tree, key: Key) -> bool {
    t.press(KeyEvent::new(key))
}

#[test]
fn star_opens_every_closed_sibling_and_tells_each_one() {
    let (t, seen) = listening();
    t.set_open("c", true);
    assert!(star(&t), "Shift+8 is the star the window delivers");
    assert!(t.is_open("a") && t.is_open("b") && t.is_open("c"));
    assert!(!t.is_open("leaf"), "a leaf has nothing to open");
    let seen = seen.lock().unwrap();
    let key = |k: &str| TreeIntent::Toggle {
        key: k.to_owned(),
        open: true,
    };
    assert_eq!(
        *seen,
        [key("a"), key("b")],
        "c was open already: no intent for it"
    );
}

#[test]
fn star_is_shift_8_and_acts_on_the_level_of_the_cursor() {
    let (t, _) = listening();
    press(&t, Key::Right); // a opens
    press(&t, Key::Right); // cursor to a1
    let mut shifted = KeyEvent::new(Key::Other(56));
    shifted.shift = true;
    assert!(t.press(shifted));
    assert!(
        !t.is_open("b"),
        "a1 has no siblings that are parents; the top level is untouched"
    );
    assert!(
        !t.press(KeyEvent::new(Key::Other(56))),
        "8 without Shift is not a star"
    );
}

#[test]
fn select_toggle_activate_and_menu_are_told_and_on_pick_still_works() {
    let (t, seen) = listening();
    let picked = Arc::new(Mutex::new(Vec::new()));
    let p = Arc::clone(&picked);
    let t = t.on_pick(move |k| p.lock().unwrap().push(k.to_owned()));
    press(&t, Key::Right); // opens a
    press(&t, Key::Left); // closes a
    press(&t, Key::Space);
    press(&t, Key::Enter);
    press(&t, Key::Other(93));
    let said = |k: &str| k.to_owned();
    assert_eq!(
        *seen.lock().unwrap(),
        [
            TreeIntent::Toggle {
                key: said("a"),
                open: true
            },
            TreeIntent::Toggle {
                key: said("a"),
                open: false
            },
            TreeIntent::Select(said("a")),
            TreeIntent::Activate(said("a")),
            TreeIntent::Menu(said("a")),
        ]
    );
    assert_eq!(
        *picked.lock().unwrap(),
        ["a", "a"],
        "on_pick: Space and Enter, as before"
    );
}

#[test]
fn a_host_that_listens_to_nothing_and_never_moves() {
    struct Silent;
    impl TreeEvents for Silent {}
    assert!(!Silent.supports_move(), "moving is off by default");
    Silent.on_intent(&TreeIntent::Select("x".into()));
    let t = Tree::new(&nodes()).on_intent(Silent);
    assert!(press(&t, Key::Right));
}

#[test]
fn the_menu_key_and_shift_f10_ask_for_the_menu_and_ctrl_shift_8_is_no_star() {
    let (t, seen) = listening();
    press(&t, Key::Other(93));
    let mut f10 = KeyEvent::new(Key::Other(121));
    f10.shift = true;
    assert!(t.press(f10), "Shift+F10 is the menu too");
    assert_eq!(
        *seen.lock().unwrap(),
        [TreeIntent::Menu("a".into()), TreeIntent::Menu("a".into())]
    );
    let mut ctrl = KeyEvent::new(Key::Other(56));
    ctrl.shift = true;
    ctrl.ctrl = true;
    assert!(!t.press(ctrl), "Ctrl+Shift+8 is not a star");
}
