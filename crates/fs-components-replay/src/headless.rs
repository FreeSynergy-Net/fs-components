//! The Adapter over Blinc's `Headless`: a real UI built, driven and drawn offscreen (needs a graphics adapter).
//!
//! Pattern: Adapter - `blinc_recorder::Headless` behind [`Driver`]. Holes of `Headless`, each caught here and named in an error:
//! no key release (`caps().key_up` is false; Shift is a state kept here), modifiers only Shift, only the left button, and
//! `Headless::centre` panics for a missing element (this Adapter asks `find` first), and no element registry: a window gives the one
//! of its tree to the context (`selector::query` reads it, e.g. the measured drop places of the card component), `Headless` does not,
//! so this Adapter hands the registry of the tree as it is now over before every input and every frame.

use std::cell::RefCell;
use std::path::Path;

use blinc_core::BlincContextState;
use blinc_recorder::Headless;

use crate::driver::{Caps, Driver};
use crate::error::{Code, ReplayError};
use crate::step::{Button, Key, Named};

/// Windows key codes as the window of Blinc sends them (`blinc_app` keyboard input).
const fn code(key: Named) -> Option<u32> {
    Some(match key {
        Named::Backspace => 8,
        Named::Tab => 9,
        Named::Enter => 13,
        Named::Escape => 27,
        Named::Space => 32,
        Named::PageUp => 33,
        Named::PageDown => 34,
        Named::End => 35,
        Named::Home => 36,
        Named::Left => 37,
        Named::Up => 38,
        Named::Right => 39,
        Named::Down => 40,
        Named::Delete => 127,
        Named::F10 => 121,
        Named::Menu => 93,
        Named::Shift | Named::Control | Named::Alt | Named::Meta => return None,
    })
}

/// Plays a plan on a [`Headless`] surface the caller built and mounted.
pub struct HeadlessDriver<'a> {
    ui: &'a mut Headless,
    pointer: (f32, f32),
    shift: bool,
    /// The element whose centre `centre` last gave and that point: a right click needs the element, `Headless` takes no point.
    aimed: RefCell<Option<(String, (f32, f32))>>,
}

impl<'a> HeadlessDriver<'a> {
    /// Take the surface. The pointer is taken to be at the top left, where `Headless` starts it.
    pub fn new(ui: &'a mut Headless) -> Self {
        Self {
            ui,
            pointer: (0.0, 0.0),
            shift: false,
            aimed: RefCell::new(None),
        }
    }
}

impl HeadlessDriver<'_> {
    /// A right click: `Headless` gives it as one press and release on the CENTRE of an element, so the pointer must stand on the centre
    /// of the element the last `centre` named (a move with `origin` = that element). The click is made on the press; the release is
    /// then nothing.
    fn right_click(&mut self, down: bool) -> Result<(), ReplayError> {
        if !down {
            return Ok(());
        }
        let aimed = self.aimed.borrow().clone();
        match aimed {
            Some((id, (x, y)))
                if (x - self.pointer.0).abs() < 0.5 && (y - self.pointer.1).abs() < 0.5 =>
            {
                self.ui.right_click(&format!("#{id}"));
                Ok(())
            }
            _ => Err(ReplayError::new(
                Code::Unsupported,
                "right button: Headless clicks the centre of an element; move onto it with an element origin first",
            )),
        }
    }

    /// The registry of the tree now (a rebuild makes a new tree) is the one `selector::query` reads, as in a window.
    fn share_registry(&self) {
        if BlincContextState::is_initialized() {
            BlincContextState::get()
                .set_element_registry(std::sync::Arc::clone(self.ui.tree().element_registry())
                    as blinc_core::AnyElementRegistry);
        }
    }
}

impl Driver for HeadlessDriver<'_> {
    fn caps(&self) -> Caps {
        Caps {
            key_up: false,
            modifiers: false,
            extra_buttons: true,
            wheel: true,
        }
    }

    fn pointer(&self) -> (f32, f32) {
        self.pointer
    }

    fn centre(&self, id: &str) -> Result<(f32, f32), ReplayError> {
        let selector = format!("#{id}");
        // `Headless::centre` panics for a missing element or one without bounds: ask first.
        let present = self
            .ui
            .find(&selector)
            .and_then(|node| self.ui.tree().get_absolute_bounds(node))
            .is_some();
        if present {
            let at = self.ui.centre(&selector);
            *self.aimed.borrow_mut() = Some((id.to_owned(), at));
            Ok(at)
        } else {
            Err(ReplayError::new(
                Code::ElementMissing,
                format!("no element with id {id}"),
            ))
        }
    }

    fn move_to(&mut self, x: f32, y: f32) -> Result<(), ReplayError> {
        self.share_registry();
        self.ui.move_to(x, y);
        self.pointer = (x, y);
        Ok(())
    }

    fn button(&mut self, button: Button, down: bool) -> Result<(), ReplayError> {
        self.share_registry();
        if button == Button::Right {
            return self.right_click(down);
        }
        if button != Button::Left {
            return Err(ReplayError::new(
                Code::Unsupported,
                format!("{button:?} button: Headless presses the left and the right button only"),
            ));
        }
        if down {
            self.ui.mouse_down();
        } else {
            self.ui.mouse_up();
        }
        Ok(())
    }

    fn key_down(&mut self, key: &Key) -> Result<(), ReplayError> {
        match key {
            Key::Char(c) => {
                self.ui.type_text(&c.to_string());
            }
            Key::Named(Named::Shift) => self.shift = true,
            Key::Named(m @ (Named::Control | Named::Alt | Named::Meta)) => {
                return Err(ReplayError::new(
                    Code::Modifier,
                    format!("{m:?}: Headless holds only Shift"),
                ));
            }
            Key::Named(n) => {
                if let Some(c) = code(*n) {
                    self.ui.key_with_shift(c, self.shift);
                }
            }
        }
        Ok(())
    }

    fn key_up(&mut self, key: &Key) -> Result<(), ReplayError> {
        if matches!(key, Key::Named(Named::Shift)) {
            self.shift = false;
            return Ok(());
        }
        Err(ReplayError::new(
            Code::KeyUp,
            format!("keyUp of {key:?}: Headless cannot release a key"),
        ))
    }

    fn wheel(&mut self, dx: f32, dy: f32) -> Result<(), ReplayError> {
        // W3C: positive = right and down; Blinc's wheel counts the other way (negative = towards the end of the content).
        self.ui.scroll(-dx, -dy);
        Ok(())
    }

    fn advance(&mut self, ms: u32) {
        self.ui.advance(ms);
        self.share_registry();
    }

    fn snapshot(&mut self, path: &Path) -> Result<(), ReplayError> {
        let driver = |e: String| ReplayError::new(Code::Driver, e);
        let frame = self
            .ui
            .snapshot()
            .map_err(|e| driver(format!("cannot draw the surface: {e}")))?;
        blinc_recorder::ScreenshotExporter::save_png(&frame, path)
            .map_err(|e| driver(format!("cannot write {}: {e}", path.display())))
    }
}
