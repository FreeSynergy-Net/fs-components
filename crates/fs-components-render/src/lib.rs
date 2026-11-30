//! `fs-components-render`: what a window and a picture have in common, and the picture itself.
//!
//! [`bundle`] and [`register_fonts`] set up theme and fonts; [`draw_to_png`] draws an element
//! without a window. It knows no workbench and no app, so both may depend on it (ADR 0043 §4).
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

mod error;
mod mono;
mod offscreen;
mod promotion;
mod setup;
mod style_follows;
mod style_theme;

pub use error::RenderError;
pub use mono::{MonoFace, installed_mono_face};
pub use offscreen::{Canvas, draw_to_png, picture_scheme};
pub use promotion::{MotionPromotionOff, require_motion_promotion};
pub use setup::{bundle, register_fonts};
pub use style_follows::StyleFollows;
pub use style_theme::{
    StyleTheme, chosen_style, set_style, style_bundle, style_bundle_of, use_style,
};
