//! Themes as a stack: the names, bottom first; read once into one complete `Style`.
//!
//! Pattern: Chain of Responsibility – each layer answers only the tokens it sets, the rest goes to the layer below.
//! Deviation: the chain is not asked at every reading; Blinc's cascade (`Stylesheet::merge`, later rules win, variables included)
//! folds it once. Our code is only the order of the sources and the notes. `ThemeStack` is a Value Object (names), `Stacked` a second.
//! Colours stay with our reader (`Rgba::from_css`): Blinc's `resolve_color` gives float colours of another crate (`blinc_core`), not our `Rgba`.

use std::collections::BTreeSet;

use blinc_css::Stylesheet;

use crate::style::Style;
use crate::theme_builtin::builtin_registry;
use crate::theme_css::{CssThemeError, style_of, unknown_in};
use crate::theme_note::{Below, StackNote};
use crate::theme_registry::{ThemeError, ThemeFile, ThemeKind, ThemeRef, ThemeRegistry};
use crate::theme_tokens as tokens;

/// The theme that lies below when nothing complete does. The anchor in an emergency, not a setting.
pub const DEFAULT_BOTTOM: &str = "admin";

/// Pattern: Value Object – theme names, bottom first; one name is a list of one.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ThemeStack(Vec<String>);

impl ThemeStack {
    /// A stack of these names (not checked here; the reader notes a bad name).
    pub fn new<I: IntoIterator<Item = S>, S: Into<String>>(names: I) -> Self {
        Self(names.into_iter().map(Into::into).collect())
    }

    /// A stack from a raw text such as `admin,frost` (a setting, `--style`): split at `,` only, the edges of a name trimmed, empty names dropped.
    pub fn parse(text: &str) -> Self {
        Self::new(text.split(',').map(str::trim).filter(|n| !n.is_empty()))
    }

    /// The names, bottom first.
    pub fn names(&self) -> &[String] {
        &self.0
    }

    /// This stack with `top` laid over it (a program's overlay on the user's stack).
    #[must_use]
    pub fn over(&self, top: &ThemeStack) -> ThemeStack {
        Self::new(self.0.iter().chain(&top.0).cloned())
    }

    /// Is `name` a name that stays in its folder and in a list: not empty, no `,`, no `@` (it names the source: `soft@user`), no blank, no path, not hidden?
    pub fn is_valid_name(name: &str) -> bool {
        !name.is_empty()
            && !name.starts_with('.')
            && !name.contains(['/', '\\', ',', '@'])
            && !name.contains(char::is_whitespace)
    }
}

/// The result of reading a stack: always a complete style, and what was not taken as asked.
#[derive(Debug, Clone, PartialEq)]
pub struct Stacked {
    /// The style, complete.
    pub style: Style,
    /// The themes used, bottom first (the default included when it lies below).
    pub layers: Vec<String>,
    /// The common CSS text of each layer, in cascade order.
    pub common: Vec<String>,
    /// The light part of each layer (empty when the layer has none).
    pub light: Vec<String>,
    /// The dark part of each layer (empty when the layer has none).
    pub dark: Vec<String>,
    /// Never silent.
    pub notes: Vec<StackNote>,
}

/// One layer read: its name, the three texts, the three sheets.
#[derive(Clone)]
struct Layer {
    name: String,
    texts: [String; 3],
    sheets: [Stylesheet; 3],
}

impl Layer {
    /// The cascade of the layers' common part and one appearance (`1` light, `2` dark).
    fn cascade(layers: &[Layer], part: usize) -> Stylesheet {
        let mut out = Stylesheet::new();
        for l in layers {
            out.merge(l.sheets[0].clone());
            out.merge(l.sheets[part].clone());
        }
        out
    }
}

fn load_part(
    reg: &dyn ThemeRegistry,
    key: &ThemeRef,
    suffix: &str,
) -> Result<Option<ThemeFile>, ThemeError> {
    match reg.load_from(
        ThemeKind::Style,
        &key.with_name(format!("{}{suffix}", key.name)),
    ) {
        Ok(f) => Ok(Some(f)),
        Err(ThemeError::NotFound(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// The three parts of one theme from one registry; a missing `.light` or `.dark` is empty, a missing common part is `NotFound`.
fn read_layer(
    reg: &dyn ThemeRegistry,
    name: &str,
    notes: &mut Vec<StackNote>,
) -> Result<Layer, StackNote> {
    // `soft` or `soft@user`: the source is part of the key, the layer keeps the whole text as its name.
    let key = ThemeRef::parse(name);
    if !ThemeStack::is_valid_name(&key.name) {
        return Err(StackNote::BadName { name: name.into() });
    }
    let refused = |e: CssThemeError| StackNote::Refused {
        theme: name.into(),
        error: e,
    };
    let mut texts = [String::new(), String::new(), String::new()];
    let mut origin = None;
    for (i, suffix) in ["", ".light", ".dark"].into_iter().enumerate() {
        match load_part(reg, &key, suffix) {
            // All parts come from the layer of the common part: a part of another folder (a user file over a system file) is not taken.
            Ok(Some(f)) if i == 0 || origin == Some(f.origin) => {
                origin = Some(f.origin);
                texts[i] = f.text;
            }
            Ok(None) if i == 0 => return Err(StackNote::NotFound { name: name.into() }),
            // Told, not dropped in silence: the part of another folder is not used (the system's own part is not used either).
            Ok(Some(_)) => notes.push(StackNote::PartElsewhere {
                theme: name.into(),
                part: suffix.trim_start_matches('.').to_owned(),
            }),
            Ok(None) => {}
            Err(e) => return Err(refused(CssThemeError::Registry(e))),
        }
    }
    let parse =
        |t: &str| Stylesheet::parse(t).map_err(|e| refused(CssThemeError::Parse(format!("{e:?}"))));
    let sheets = [parse(&texts[0])?, parse(&texts[1])?, parse(&texts[2])?];
    Ok(Layer {
        name: name.into(),
        texts,
        sheets,
    })
}

/// The tokens a cascade does not set (both appearances), sorted.
fn missing_in(light: &Stylesheet, dark: &Stylesheet) -> Vec<String> {
    let set = |s: &Stylesheet, t: &str| s.get_variable(t.trim_start_matches("--")).is_some();
    let all = [tokens::COLOURS, tokens::MEASURES, tokens::EFFECTS].concat();
    let out: BTreeSet<String> = all
        .into_iter()
        .filter(|t| !set(light, t) || !set(dark, t))
        .map(str::to_owned)
        .collect();
    out.into_iter().collect()
}

/// Read a stack. Total: it always gives a complete style; what does not fit is in `notes`.
///
/// Each name gives its three parts from the same registry. A name not found, badly written or not readable is skipped with a
/// note. When the layers together leave a token unset, the default theme is read from the built-in registry and put below.
pub fn read_stack(registry: &dyn ThemeRegistry, stack: &ThemeStack) -> Stacked {
    let mut notes = Vec::new();
    let mut layers: Vec<Layer> = Vec::new();
    for name in stack.names() {
        match read_layer(registry, name, &mut notes) {
            Ok(layer) => layers.push(layer),
            Err(note) => notes.push(note),
        }
    }
    let mut below = None;
    loop {
        let (light, dark) = (Layer::cascade(&layers, 1), Layer::cascade(&layers, 2));
        let name = layers
            .iter()
            .map(|l| l.name.as_str())
            .collect::<Vec<_>>()
            .join("+");
        match style_of(&name, &light, &dark) {
            Ok(style) => return finish(style, &layers, notes, below),
            Err(CssThemeError::Invalid { token, value }) => {
                // The topmost layer that sets this value is the one refused.
                let pos = layers.iter().rposition(|l| {
                    l.sheets.iter().any(|s| {
                        s.get_variable(token.trim_start_matches("--"))
                            .map(str::trim)
                            == Some(value.as_str())
                    })
                });
                let at = pos.unwrap_or(layers.len().saturating_sub(1));
                let gone = layers.remove(at);
                notes.push(StackNote::Refused {
                    theme: gone.name,
                    error: CssThemeError::Invalid { token, value },
                });
            }
            Err(_) if below.is_none() => {
                let why = layers.first().map_or(Below::Empty, |l| Below::Incomplete {
                    theme: l.name.clone(),
                    missing: missing_in(&light, &dark),
                });
                let base = read_layer(&builtin_registry(), DEFAULT_BOTTOM, &mut Vec::new())
                    .unwrap_or_else(|_| unreachable!("the default theme is built in"));
                layers.insert(0, base);
                below = Some(why);
            }
            Err(_) => unreachable!("the default theme is complete"),
        }
    }
}

fn finish(
    style: Style,
    layers: &[Layer],
    mut notes: Vec<StackNote>,
    below: Option<Below>,
) -> Stacked {
    if let Some(why) = below {
        notes.push(StackNote::DefaultBelow {
            default: DEFAULT_BOTTOM,
            why,
        });
    }
    for l in layers {
        let unknown: BTreeSet<String> = l.sheets.iter().flat_map(unknown_in).collect();
        if !unknown.is_empty() {
            notes.push(StackNote::UnknownTokens {
                theme: l.name.clone(),
                tokens: unknown.into_iter().collect(),
            });
        }
    }
    Stacked {
        style,
        layers: layers.iter().map(|l| l.name.clone()).collect(),
        common: layers.iter().map(|l| l.texts[0].clone()).collect(),
        light: layers.iter().map(|l| l.texts[1].clone()).collect(),
        dark: layers.iter().map(|l| l.texts[2].clone()).collect(),
        notes,
    }
}
