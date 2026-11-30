//! Keys, as the widgets understand them: the neutral names, without any toolkit type.
//!
//! Pattern: Adapter – [`Key`] is our neutral name for a key (the platform's key codes stay inside this file); the binding to a
//! toolkit element (`bind_keys`) lives in `keys.rs` of `fs-components-core`.

/// A key a widget may act on.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Arrow up.
    Up,
    /// Arrow down.
    Down,
    /// Arrow left.
    Left,
    /// Arrow right.
    Right,
    /// Home.
    Home,
    /// End.
    End,
    /// Page up.
    PageUp,
    /// Page down.
    PageDown,
    /// Enter / Return.
    Enter,
    /// The space bar.
    Space,
    /// Escape.
    Escape,
    /// Delete.
    Delete,
    /// Backspace.
    Backspace,
    /// Enter or Space, not told apart. `bind_keys` no longer reports it (it reports [`Key::Enter`] or [`Key::Space`] on the
    /// release of the key); it stays for a frontend that cannot tell the two apart and for the bindings that name it.
    Activate,
    /// Any other key, by the platform's code (a widget ignores it).
    Other(u32),
}

impl Key {
    /// The key for a platform key code (the DOM-style codes Blinc delivers).
    pub fn from_code(code: u32) -> Self {
        match code {
            8 => Self::Backspace,
            13 => Self::Enter,
            27 => Self::Escape,
            32 => Self::Space,
            33 => Self::PageUp,
            34 => Self::PageDown,
            35 => Self::End,
            36 => Self::Home,
            37 => Self::Left,
            38 => Self::Up,
            39 => Self::Right,
            40 => Self::Down,
            46 => Self::Delete,
            other => Self::Other(other),
        }
    }
}

/// A key press with the modifiers held.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    /// The key.
    pub key: Key,
    /// Shift held.
    pub shift: bool,
    /// Control held.
    pub ctrl: bool,
    /// Alt held.
    pub alt: bool,
}

impl KeyEvent {
    /// A press of `key` without modifiers.
    pub fn new(key: Key) -> Self {
        Self {
            key,
            shift: false,
            ctrl: false,
            alt: false,
        }
    }
}

/// What a key handler did with the press (the caller may use it to stop it travelling on).
pub type Handled = bool;
