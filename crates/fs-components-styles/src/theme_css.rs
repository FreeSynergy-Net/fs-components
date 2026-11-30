//! A theme file (CSS) read into a [`Style`].
//!
//! Pattern: Adapter (CSS variables of Blinc's `Stylesheet` to the value object `Style`). The parser is Blinc's (`Stylesheet::parse`,
//! `get_variable`), ours is only the mapping of names to fields (`theme_tokens.rs`). A theme is three texts: the common one
//! (`<name>.css`: measures), `<name>.light.css` and `<name>.dark.css` (colours, shadows). A theme is only CSS: it has no font and no icons;
//! `Style::fonts` and `Style::icons` are the base's, or a default without a base. A theme that sets only part (an overlay
//! such as Soft) names a `base` style: what the files leave out comes from it. Without a `base` every token is a must.

use std::borrow::Cow;

use blinc_css::Stylesheet;

use crate::color::Rgba;
use crate::effects::{Effects, FocusRing, Surface};
use crate::icons::{Cap, IconSet, Join};
use crate::style::{Provenance, Style};
use crate::theme_registry::{ThemeError, ThemeKind, ThemeRegistry};
use crate::theme_tokens as tokens;
use crate::theme_values::{colour, provenance, px, shadow};
use crate::tokens::{Heights, Palette, Radii, Spacing, Type};

/// Why a theme file could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CssThemeError {
    /// The text is not CSS.
    Parse(String),
    /// A token that is a must (no `base` given) is not set.
    Missing(String),
    /// A token is set to something that is not a value of its kind.
    Invalid {
        /// The variable.
        token: String,
        /// The text it has.
        value: String,
    },
    /// The registry could not give a part of the theme.
    Registry(ThemeError),
}

/// The font a theme without a base gets, and the icon line: not part of a theme (it is only CSS), a default outside it.
const DEFAULT_FONTS: &[&str] = &["Inter", "Noto Sans", "DejaVu Sans"];
const DEFAULT_ICONS: IconSet = IconSet {
    stroke: 1.2,
    cap: Cap::Butt,
    join: Join::Miter,
    size: 20.0,
};

/// The variables of one stylesheet.
pub(crate) struct Vars(pub(crate) Stylesheet);

impl Vars {
    pub(crate) fn parse(css: &str) -> Result<Self, CssThemeError> {
        Stylesheet::parse(css)
            .map(Self)
            .map_err(|e| CssThemeError::Parse(format!("{e:?}")))
    }

    pub(crate) fn raw(&self, token: &str) -> Option<&str> {
        self.0
            .get_variable(token.trim_start_matches("--"))
            .map(str::trim)
    }

    /// The value of `token` read by `parse`; `fallback` when the token is not set; a must without one.
    pub(crate) fn get<T>(
        &self,
        token: &str,
        parse: fn(&str) -> Option<T>,
        fallback: Option<T>,
    ) -> Result<T, CssThemeError> {
        match self.raw(token) {
            Some(v) => parse(v).ok_or_else(|| CssThemeError::Invalid {
                token: token.into(),
                value: v.into(),
            }),
            None => fallback.ok_or_else(|| CssThemeError::Missing(token.into())),
        }
    }
}

fn palette(v: &Vars, base: Option<&Palette>) -> Result<Palette, CssThemeError> {
    let c = |token: &str, pick: fn(&Palette) -> Rgba| v.get(token, colour, base.map(pick));
    let focus = c("--border-focus", |p| p.focus)?;
    Ok(Palette {
        ground: c("--background", |p| p.ground)?,
        panel: c("--surface", |p| p.panel)?,
        field: c("--input-bg", |p| p.field)?,
        text: c("--text-primary", |p| p.text)?,
        text_weak: c("--text-secondary", |p| p.text_weak)?,
        border: c("--border", |p| p.border)?,
        accent: c("--accent", |p| p.accent)?,
        accent_text: c("--text-link", |p| p.accent_text)?,
        on_accent: c("--text-inverse", |p| p.on_accent)?,
        focus,
        cursor: v.get(
            "--fs-cursor",
            colour,
            Some(base.map_or(focus, |p| p.cursor)),
        )?,
        hover: c("--accent-subtle", |p| p.hover)?,
        selected: c("--selection", |p| p.selected)?,
        error: c("--error", |p| p.error)?,
        success: c("--success", |p| p.success)?,
        content_tint: v.get(
            "--fs-content-tint",
            |s| s.parse().ok(),
            Some(base.map_or(250, |p| p.content_tint)),
        )?,
    })
}

fn effects(v: &Vars, base: Option<&Effects>) -> Result<Effects, CssThemeError> {
    let width = v.get("--fs-focus-width", px, base.map(|e| e.focus.width))?;
    let offset = v.get("--fs-focus-offset", px, base.map(|e| e.focus.offset))?;
    Ok(Effects {
        chrome: base.map_or(Surface::Solid, |e| e.chrome),
        overlay: base.map_or(Surface::Solid, |e| e.overlay),
        card_shadow: v.get("--shadow-sm", shadow, base.map(|e| e.card_shadow))?,
        overlay_shadow: v.get("--shadow-lg", shadow, base.map(|e| e.overlay_shadow))?,
        focus: FocusRing { width, offset },
    })
}

/// The tokens of a text that a theme file may not use (names no table knows).
///
/// # Errors
/// [`CssThemeError::Parse`] when the text is not CSS.
pub fn unknown_tokens(css: &str) -> Result<Vec<String>, CssThemeError> {
    Ok(unknown_in(&Vars::parse(css)?.0))
}

/// The unknown tokens of an already read sheet, sorted.
pub(crate) fn unknown_in(sheet: &Stylesheet) -> Vec<String> {
    let mut out: Vec<String> = sheet
        .variable_names()
        .map(|n| format!("--{n}"))
        .filter(|n| !tokens::is_known(n))
        .collect();
    out.sort();
    out
}

/// Read a style from the three texts. `base`: what the files leave out comes from it (None: all must be set).
///
/// # Errors
/// [`CssThemeError`] when a text is not CSS, a must is missing, or a value is not of its kind.
pub fn read_style(
    name: &str,
    base: Option<&Style>,
    common: &str,
    light: &str,
    dark: &str,
) -> Result<Style, CssThemeError> {
    let l = Vars::parse(&format!("{common}\n{light}"))?;
    let d = Vars::parse(&format!("{common}\n{dark}"))?;
    style_from(name, base, &l, &d)
}

/// Read a style from two cascaded stylesheets (light and dark), without a base: every token is a must (the stack reader, `theme_stack.rs`).
///
/// # Errors
/// [`CssThemeError::Missing`] or [`CssThemeError::Invalid`], as [`read_style`].
pub fn style_of(name: &str, light: &Stylesheet, dark: &Stylesheet) -> Result<Style, CssThemeError> {
    style_from(name, None, &Vars(light.clone()), &Vars(dark.clone()))
}

fn style_from(
    name: &str,
    base: Option<&Style>,
    l: &Vars,
    d: &Vars,
) -> Result<Style, CssThemeError> {
    let m = |token: &str, pick: fn(&Style) -> f32| l.get(token, px, base.map(pick));
    Ok(Style {
        id: base.map_or(crate::style::StyleId::Admin, |b| b.id),
        name: Cow::Owned(name.to_owned()),
        provenance: l.get(
            "--fs-provenance",
            provenance,
            Some(base.map_or(Provenance::Partial, |b| b.provenance)),
        )?,
        spacing: Spacing {
            xs: m("--space-1", |s| s.spacing.xs)?,
            s: m("--space-2", |s| s.spacing.s)?,
            m: m("--space-3", |s| s.spacing.m)?,
            l: m("--space-4", |s| s.spacing.l)?,
            xl: m("--space-6", |s| s.spacing.xl)?,
        },
        heights: Heights {
            control: m("--fs-height-control", |s| s.heights.control)?,
            control_dense: m("--fs-height-control-dense", |s| s.heights.control_dense)?,
            row: m("--fs-height-row", |s| s.heights.row)?,
            row_dense: m("--fs-height-row-dense", |s| s.heights.row_dense)?,
            head: m("--fs-height-head", |s| s.heights.head)?,
        },
        text: Type {
            caption: m("--text-xs", |s| s.text.caption)?,
            body: m("--text-base", |s| s.text.body)?,
            body_line: m("--fs-line-body", |s| s.text.body_line)?,
            title: m("--text-xl", |s| s.text.title)?,
            headline: m("--text-2xl", |s| s.text.headline)?,
            label_weight: l.get(
                "--fs-label-weight",
                |s| s.parse().ok(),
                base.map(|b| b.text.label_weight),
            )?,
        },
        radii: Radii {
            control: m("--radius-default", |s| s.radii.control)?,
            card: m("--radius-lg", |s| s.radii.card)?,
            overlay: m("--radius-xl", |s| s.radii.overlay)?,
        },
        light: palette(l, base.map(|b| &b.light))?,
        dark: palette(d, base.map(|b| &b.dark))?,
        effects: effects(l, base.map(|b| &b.effects))?,
        effects_dark: effects(d, base.map(|b| &b.effects_dark))?,
        fonts: base.map_or(DEFAULT_FONTS, |b| b.fonts),
        icons: base.map_or(DEFAULT_ICONS, |b| b.icons),
    })
}

/// Read the style `name` from a registry: the texts `name`, `name.light` and `name.dark` (the folder reader maps them to
/// `<name>.css`, `<name>.light.css` and `<name>.dark.css`).
///
/// # Errors
/// [`CssThemeError`] as [`read_style`]; [`CssThemeError::Registry`] when a text is not in the registry.
pub fn read_from(
    registry: &dyn ThemeRegistry,
    name: &str,
    base: Option<&Style>,
) -> Result<Style, CssThemeError> {
    let text = |part: String| {
        registry
            .load(ThemeKind::Style, &part)
            .map(|f| f.text)
            .map_err(CssThemeError::Registry)
    };
    read_style(
        name,
        base,
        &text(name.to_owned())?,
        &text(format!("{name}.light"))?,
        &text(format!("{name}.dark"))?,
    )
}
