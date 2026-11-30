//! The window insists on Blinc's motion promotion.
//!
//! Pattern: Guard Clause - a window refuses to open (with a message that says what to do) instead of drawing wrong; the
//! check asks Blinc itself (`BlincConfig::default`, what a window reads when it starts), so it cannot disagree with Blinc.
//!
//! Why: Blinc `fs-blinc-3.2` has the promotion OFF unless `BLINC_MOTION_PROMOTION` is `1` or `true`. The windowed runner of
//! Blinc builds its `BlincConfig` itself (`BlincApp::with_window(window, None)`, `blinc_app/src/windowed/event_loop/lifecycle.rs:62`)
//! and `WindowConfig` has no field for it, so the variable is the only way (`blinc_app/src/app.rs:42`). Off, the page text is
//! drawn ABOVE a dialog or menu. The pictures (`draw_to_png`) always switched it on, so no picture test saw the defect.

use std::fmt;

use blinc_app::BlincConfig;

/// The motion promotion is off, so a window would draw page text above its dialogs and menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionPromotionOff;

impl fmt::Display for MotionPromotionOff {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "Blinc's motion promotion is off: a window would draw page text above its dialogs and menus. \
             The program must call `unsafe { fs_components_app::enable_motion_promotion() }` as the first line of `main` \
             (or start with BLINC_MOTION_PROMOTION=1)",
        )
    }
}

impl std::error::Error for MotionPromotionOff {}

/// Say whether a window would start with the motion promotion on, as Blinc reads it now.
///
/// # Errors
/// [`MotionPromotionOff`] if it is off.
pub fn require_motion_promotion() -> Result<(), MotionPromotionOff> {
    require(BlincConfig::default().motion_promotion)
}

/// Pattern: Guard Clause - the decision without the environment, so a test can ask it both ways.
fn require(on: bool) -> Result<(), MotionPromotionOff> {
    if on { Ok(()) } else { Err(MotionPromotionOff) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_is_refused_and_on_is_let_through() {
        assert_eq!(require(false), Err(MotionPromotionOff));
        assert_eq!(require(true), Ok(()));
        assert!(
            MotionPromotionOff
                .to_string()
                .contains("enable_motion_promotion")
        );
    }
}
