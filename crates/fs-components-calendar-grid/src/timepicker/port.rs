//! The boundary of the time picker: what it tells the host.
//!
//! Pattern: Port + Adapter — [`TimeSink`] is the port to the host (the stored text of a time goes out, the same shape as the
//! `DateSink` of the date picker and the `on_change` of a `FieldInput`); a closure is its adapter.

/// Where a chosen time goes: the stored text `HH:MM` (24 hours, two digits each), or empty when the reader cleared the field.
/// A closure `Fn(&str)` is a sink.
pub trait TimeSink: Send + Sync {
    /// The time changed; `time` is its stored text, or empty for none.
    fn chosen(&self, time: &str);
}

impl<F: Fn(&str) + Send + Sync> TimeSink for F {
    fn chosen(&self, time: &str) {
        self(time);
    }
}
