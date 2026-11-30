//! A `dyn BlincMounted` upcasts to the neutral `dyn Mounted`: a host that only refreshes holds the root.
//!
//! Pattern: none (a test file names what it tests).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use blinc_layout::div::{Div, div};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::{BlincMounted, Mounted};
use fs_components_core::keys::Key;
use fs_components_core::states::Load;

struct Counting(Arc<AtomicUsize>);

impl Mounted for Counting {
    fn refresh(&self, _input: FormInput) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    fn key(&self, key: Key) -> bool {
        key == Key::Enter
    }
}

impl BlincMounted for Counting {
    fn build(&self, _width: f32, _height: f32) -> Div {
        div()
    }
}

#[test]
fn a_blinc_handle_is_held_as_the_neutral_root() {
    let seen = Arc::new(AtomicUsize::new(0));
    let blinc: Box<dyn BlincMounted> = Box::new(Counting(Arc::clone(&seen)));
    let root: Arc<dyn Mounted> = Arc::<dyn BlincMounted>::from(blinc);
    root.refresh(FormInput {
        form: String::new(),
        rows: Vec::new(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    });
    assert_eq!(seen.load(Ordering::SeqCst), 1);
    assert!(root.key(Key::Enter));
    assert!(!root.key(Key::Escape));
}
