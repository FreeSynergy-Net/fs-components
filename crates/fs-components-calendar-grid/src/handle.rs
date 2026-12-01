//! The handle of a calendar grid: shared state, data source, events, and the redraw.
//!
//! Pattern: Facade + Observer — one clonable handle over [`GridState`]; each call changes the
//! state, tells the host through [`GridEvents`], and asks the live area to draw again (only the
//! grid is built again, not the window). Every gesture, button and key goes through these methods.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use blinc_layout::selector::ScrollRef;

use fs_components_fields::{Look, Say};
use fs_components_mf2::NeutralDateNames;
use fs_components_widgets::Key;
use fs_components_widgets::live::Live;
use fs_components_words::{DateNames, Locale};

use crate::drag::{
    Carried, CreateIntent, Drag, DragIntent, MoveIntent, Moved, Outcome, ResizeIntent,
};
use crate::model::{Mode, Nav, Slot};
use crate::source::{GridEvents, GridSource, NoEvents};
use crate::state::{GridState, KeyOutcome};
use crate::texts::Chain;
use crate::view::preview::PreviewGeo;
use fs_components_core::answer::{Answer, Reason};

/// A calendar grid. Cheap to clone; clones share the state.
#[derive(Clone)]
pub struct CalendarGrid {
    pub(crate) state: Arc<Mutex<GridState>>,
    pub(crate) source: Arc<dyn GridSource>,
    events: Arc<dyn GridEvents>,
    host_say: Arc<dyn Say>,
    pub(crate) say: Arc<Chain>,
    pub(crate) dates: Arc<dyn DateNames>,
    pub(crate) look: Look,
    pub(crate) live: Live,
    /// The scroll of the time axis: one for the life of the handle, bound again at each build, so the offset of the reader stays.
    pub(crate) scroll: ScrollRef,
    /// The axis still has to be put at its start (first build, another range or mode); a refresh does not.
    pub(crate) start_due: Arc<AtomicBool>,
    /// The drag in progress (shared by clones, kept when the grid is built again over fresh rows).
    drag: Arc<Mutex<Drag>>,
    /// The redraw of the preview layer: a drag moves the pointer many times and builds only this, never the columns under it.
    pub(crate) drag_live: Live,
    /// The measures the preview layer draws with (written at each build of the grid).
    preview: Arc<Mutex<Option<PreviewGeo>>>,
    /// The `timeZone` the host shows its values in, handed back in the intents.
    time_zone: Option<String>,
}

impl CalendarGrid {
    /// A grid over `state`, with items from `source`, words from `say` (the catalog of the calendar components, English, where it has none, see [`Chain`]), in `look`.
    pub fn new(
        state: GridState,
        source: Arc<dyn GridSource>,
        say: Arc<dyn Say>,
        look: Look,
    ) -> Self {
        Self {
            state: Arc::new(Mutex::new(state)),
            source,
            events: Arc::new(NoEvents),
            say: Arc::new(Chain::new(Arc::clone(&say), &Locale::english())),
            host_say: say,
            dates: Arc::new(NeutralDateNames),
            look,
            live: Live::new(),
            scroll: fs_components_primitives::scroll_ref(),
            start_due: Arc::new(AtomicBool::new(true)),
            drag: Arc::new(Mutex::new(Drag::default())),
            drag_live: Live::new(),
            preview: Arc::new(Mutex::new(None)),
            time_zone: None,
        }
    }

    /// The `timeZone` (an IANA name) the values of the grid are in: the intents of a drag carry it, the grid itself knows no zone.
    #[must_use]
    pub fn with_time_zone(mut self, zone: impl Into<String>) -> Self {
        self.time_zone = Some(zone.into());
        self
    }

    /// The language of the reader: the catalog words in `locale`, the names of weekdays and months from `dates` (`DrawCtx.dates`).
    #[must_use]
    pub fn localised(mut self, locale: &Locale, dates: Arc<dyn DateNames>) -> Self {
        self.say = Arc::new(Chain::new(Arc::clone(&self.host_say), locale));
        self.dates = dates;
        self
    }

    /// Tell `events` of the reader's choices.
    #[must_use]
    pub fn events(mut self, events: Arc<dyn GridEvents>) -> Self {
        self.events = events;
        self
    }

    /// The scroll of the time axis of `old` (and whether it still has to find its start): a grid built again over fresh rows keeps where the
    /// reader scrolled to.
    #[must_use]
    pub fn keep_scroll_of(mut self, old: &CalendarGrid) -> Self {
        self.scroll = old.scroll.clone();
        self.start_due = Arc::clone(&old.start_due);
        self.drag = Arc::clone(&old.drag);
        self
    }

    /// The axis starts again at its first minute at the next build (another range or mode).
    fn restart_axis(&self) {
        self.start_due.store(true, Ordering::Relaxed);
    }

    /// How far the time axis is scrolled down, in pixels (0 = midnight at the top).
    pub fn scroll_y(&self) -> f32 {
        self.scroll.scroll_y()
    }

    /// Scroll the time axis to `y` pixels from midnight (a host that wants to show a time).
    pub fn set_scroll_y(&self, y: f32) {
        self.start_due.store(false, Ordering::Relaxed);
        self.scroll
            .set_scroll_offset(0.0, if y.is_finite() { y.max(0.0) } else { 0.0 });
    }

    /// A copy of the state.
    pub fn snapshot(&self) -> GridState {
        self.lock().clone()
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, GridState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Previous, next or today.
    pub fn navigate(&self, nav: Nav) {
        let anchor = {
            let mut s = self.lock();
            s.navigate(nav);
            s.anchor
        };
        self.restart_axis();
        self.events.navigated(nav, anchor);
        self.live.refresh();
    }

    /// Switch to month, week or day.
    pub fn set_mode(&self, mode: Mode) {
        self.lock().set_mode(mode);
        self.restart_axis();
        self.live.refresh();
    }

    /// The reader chose a slot (a click that ends a drag is no choice: the drag already said what it meant).
    pub fn select_slot(&self, slot: Slot) {
        if self.drag_lock().take_click_suppression() {
            return;
        }
        self.lock().select_slot(slot);
        self.events.select_slot(slot);
        self.events.quick_add(slot);
        self.live.refresh();
    }

    /// The reader chose an item.
    pub fn select_item(&self, key: &str) {
        if self.drag_lock().take_click_suppression() {
            return;
        }
        self.lock().select_item(key);
        self.events.select_item(key);
        self.events.activate_item(key);
        self.live.refresh();
    }

    /// The reader asked for the menu of the item `key` at `at` (a right click on it).
    pub fn item_menu(&self, key: &str, at: (f32, f32)) {
        self.events.item_menu(key, at);
    }

    /// A key press; true when the grid used it.
    pub fn key(&self, key: Key) -> bool {
        if key == Key::Escape && self.drag_cancel() {
            return true;
        }
        if is_menu_key(key) {
            // the keyboard way to the menu of the chosen item (WCAG 2.1.1: what a right click does, a key does)
            let chosen = self.lock().item.clone();
            return chosen.is_some_and(|item| {
                self.events.item_menu_key(&item);
                true
            });
        }
        let (outcome, before, after) = {
            let mut s = self.lock();
            let before = (s.anchor, s.days()[0]);
            let outcome = s.key(key);
            (outcome, before, (s.anchor, s.days()[0]))
        };
        if let KeyOutcome::Chosen(slot) = outcome {
            self.events.select_slot(slot);
        }
        // Tell the host of a new range as the buttons do: Page keys and Home always, arrows when they
        // carried the cursor into another range.
        let paged = matches!(key, Key::PageUp | Key::PageDown | Key::Home);
        if after.0 != before.0 && (paged || after.1 != before.1) {
            let nav = match key {
                Key::Home => Nav::Today,
                _ if after.0 < before.0 => Nav::Previous,
                _ => Nav::Next,
            };
            self.events.navigated(nav, after.0);
        }
        if after.1 != before.1 {
            self.restart_axis();
        }
        if outcome != KeyOutcome::Ignored {
            self.live.refresh();
        }
        outcome != KeyOutcome::Ignored
    }
}

impl CalendarGrid {
    pub(crate) fn drag_lock(&self) -> MutexGuard<'_, Drag> {
        self.drag.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn preview_geo(&self) -> Option<PreviewGeo> {
        self.preview
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn set_preview_geo(&self, geo: PreviewGeo) {
        *self.preview.lock().unwrap_or_else(PoisonError::into_inner) = Some(geo);
    }

    /// The pointer went down on `at` (a time slot, an all-day cell or a day cell): a drag that creates an item may start. Nothing is
    /// drawn, asked or told yet; a click without a move stays a click.
    pub fn drag_begin(&self, at: Slot) {
        if self.lock().is_mini() {
            return;
        }
        self.drag_lock().begin(at);
    }

    /// The pointer is over `at` now. When it first leaves the slot it went down on, the host is asked once whether it takes the
    /// gesture ([`GridEvents::may_drag`]); a refusal ends the drag at once and is said. Then the preview follows the pointer.
    pub fn drag_point(&self, at: Slot) {
        let moved = self.drag_lock().point(at);
        match moved {
            Moved::Same => {}
            Moved::First => {
                let gesture = self
                    .drag_lock()
                    .gesture()
                    .map(|(k, key)| (k, key.map(str::to_owned)));
                let asked = gesture.map_or(Ok(()), |(kind, key)| {
                    self.events.may_drag(kind, key.as_deref())
                });
                if let Err(reason) = asked {
                    self.drag_lock().cancel();
                    self.say_refused(&reason);
                }
                self.drag_live.refresh();
            }
            Moved::Changed => self.drag_live.refresh(),
        }
    }

    /// The pointer went up: when it moved, the host hears what the reader meant ([`GridEvents::drag`]); the preview goes either way.
    /// A refusal is said, the preview does not come back.
    pub fn drag_end(&self) {
        let snap = self.lock().slot_minutes;
        let outcome = self.drag_lock().release(snap);
        self.drag_live.refresh();
        let Some(outcome) = outcome else {
            return;
        };
        let zone = self.time_zone.clone();
        let intent = match outcome {
            Outcome::Create(span) => DragIntent::Create(CreateIntent::new(span, zone)),
            Outcome::Move {
                key,
                start,
                end,
                all_day,
            } => DragIntent::Move(MoveIntent::new(key, start, end, all_day, zone)),
            Outcome::Resize {
                key,
                start,
                end,
                all_day,
            } => DragIntent::Resize(ResizeIntent::new(key, start, end, all_day, zone)),
        };
        match self.events.drag(&intent) {
            Answer::Accepted => self.live.refresh(),
            Answer::Refused(reason) => self.say_refused(&reason),
            // The grid has no dialog of its own: a host that asks first does it through its overlays and answers `Accepted`.
            Answer::Ask(question) => {
                self.say_refused(&Reason::new("calendar-drag-question", question.text));
            }
        }
    }

    /// The pointer went down on the item `key` at `at` (a time slot, an all-day cell or a day cell): a drag that carries it to another
    /// place may start. A press without a move stays a click (activate). An item the source no longer has starts nothing.
    pub fn drag_begin_item(&self, key: &str, at: Slot) {
        self.begin_item(key, at, Drag::begin_move);
    }

    /// The pointer went down on the grip at the end of the item `key` at `at`: a drag that moves its end may start (same rules).
    pub fn drag_begin_grip(&self, key: &str, at: Slot) {
        self.begin_item(key, at, Drag::begin_resize);
    }

    fn begin_item(&self, key: &str, at: Slot, begin: fn(&mut Drag, Carried, Slot)) {
        let state = self.snapshot();
        if state.is_mini() {
            return;
        }
        let days = state.days();
        let (Some(&first), Some(&last)) = (days.first(), days.last()) else {
            return;
        };
        let item = self
            .source
            .items(first, last)
            .into_iter()
            .find(|i| i.key == key);
        if let Some(i) = item {
            let carried = Carried {
                key: i.key,
                start: i.start,
                end: i.end,
                all_day: i.all_day,
            };
            begin(&mut self.drag_lock(), carried, at);
        }
    }

    /// Give a drag in progress up (Escape): the preview goes, nothing is told. True when there was one.
    pub fn drag_cancel(&self) -> bool {
        let given_up = self.drag_lock().cancel();
        if given_up {
            self.drag_live.refresh();
        }
        given_up
    }

    /// Tell the host why a drag did nothing, with a sentence (the grid's catalog words a code the host left without one).
    fn say_refused(&self, reason: &Reason) {
        let worded = if reason.text.is_empty() {
            Reason::new(reason.code.clone(), self.say.say(&reason.code))
        } else {
            reason.clone()
        };
        self.events.drag_refused(&worded);
    }
}

/// The Menu key (code 93) and Shift+F10 (code 121: `view::keys::bind_keys` lets F10 through only with Shift; F10 alone is no context
/// menu, as `fs_components_core::keys::is_menu` and the shell say).
fn is_menu_key(key: Key) -> bool {
    matches!(key, Key::Other(93 | 121))
}

impl CalendarGrid {
    /// The element of `width` x `height` pixels. The keyboard binding sits on a stable outer box;
    /// inside it a live area is built again after each change, nothing else.
    pub fn build(
        &self,
        width: f32,
        height: f32,
    ) -> impl blinc_layout::prelude::ElementBuilder + use<> {
        let me = self.clone();
        let keys = self.clone();
        let inner = self
            .live
            .region("grid", move || crate::view::grid(&me, width, height));
        crate::view::bind_keys(
            blinc_layout::div::div().id("cal-root").w(width).h(height),
            Arc::new(move |k| keys.key(k)),
        )
        .child(inner)
    }
}
