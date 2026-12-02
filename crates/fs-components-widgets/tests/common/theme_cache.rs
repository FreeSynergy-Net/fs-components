//! Test support: what a page build repeats a thousand times (the bundle, the theme install, the parsed style sheet) is
//! made once and made again only when its input changed.
//!
//! Pattern: Memoization – the result is kept next to the input it was made from; a different input makes it again.
#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use blinc_layout::css_parser::Stylesheet;
use blinc_theme::{ColorScheme, ThemeBundle, ThemeState};

type Vars = HashMap<String, String>;

/// What `install` put into the theme state last: the scheme and the token variables it produced.
static INSTALLED: Mutex<Option<(ColorScheme, Vars)>> = Mutex::new(None);
/// The parsed sheet of the last call and what it was parsed from (extra rules, token variables).
static PARSED: Mutex<Option<(String, Vars, Stylesheet)>> = Mutex::new(None);

/// The bundle of the widgets, made once: `styles()` joins about fifty sheets.
fn bundle() -> ThemeBundle {
    static BUNDLE: OnceLock<ThemeBundle> = OnceLock::new();
    BUNDLE
        .get_or_init(|| blinc_cn::cn_bundle().with_css(fs_components_widgets::styles()))
        .clone()
}

/// Install the bundle in `scheme`, unless the theme state still is what this function installed last (other test code
/// that changed the theme in between makes it install again).
pub fn install(scheme: ColorScheme) {
    let current = ThemeState::try_get()
        .filter(|t| t.scheme() == scheme)
        .map(ThemeState::to_css_variable_map);
    let mut installed = INSTALLED.lock().unwrap_or_else(PoisonError::into_inner);
    if !matches!((&*installed, &current), (Some((s, v)), Some(c)) if *s == scheme && v == c) {
        ThemeState::init(bundle(), scheme);
        *installed = Some((scheme, ThemeState::get().to_css_variable_map()));
    }
}

/// The style sheet of the bundle with `extra` rules in front, parsed with `vars`; parsed once per (extra, vars).
pub fn sheet(extra: &str, vars: &Vars) -> Stylesheet {
    let mut parsed = PARSED.lock().unwrap_or_else(PoisonError::into_inner);
    if !matches!(&*parsed, Some((e, v, _)) if e == extra && v == vars) {
        let mut css = String::from(extra);
        for sheet in &bundle().css_sources {
            css.push_str(sheet);
            css.push('\n');
        }
        let sheet = Stylesheet::parse_with_variables(&css, vars).expect("stylesheet");
        *parsed = Some((extra.to_string(), vars.clone(), sheet));
    }
    parsed.as_ref().map(|(_, _, s)| s.clone()).expect("parsed")
}
