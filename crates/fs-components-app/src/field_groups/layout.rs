//! How the tree is laid out: which short fields share a row, and about how high the tree is drawn.
//!
//! Pattern: Strategy by kind (`share`: the width a kind takes in a shared row); no toolkit element is made here.

use fs_components_form::ask::AskKind;

use super::state::{Node, is_hidden, lock};

/// How wide a field of this kind is when fields share a row (pixels), `None`: it wants a row of its own (Strategy by kind).
fn share(kind: &AskKind) -> Option<f32> {
    match kind {
        AskKind::DateTime => Some(240.0),
        AskKind::Date => Some(200.0),
        AskKind::Flag => Some(110.0),
        _ => None,
    }
}

/// The width of each node when `nodes` are two or more short fields (a start, an end, an all-day switch): they stand in ONE row.
pub(super) fn row_widths<'a>(nodes: impl IntoIterator<Item = &'a Node>) -> Option<Vec<f32>> {
    let widths: Option<Vec<f32>> = nodes
        .into_iter()
        .filter(|n| !is_hidden(n))
        .map(|n| match n {
            Node::Field(e) => share(&e.field.kind),
            Node::Group { .. } => None,
        })
        .collect();
    widths.filter(|w| w.len() > 1)
}

/// About how high the tree is drawn, in pixels, for a control of `control` pixels (the style's height): the dialog scrolls its body when
/// this is more than the window gives. A guess on the safe side; the values added later by "Add another" are counted when it is asked again.
pub(super) fn estimate(nodes: &[Node], control: f32) -> f32 {
    nodes
        .iter()
        .map(|n| match n {
            Node::Field(e) => {
                if e.field.hidden {
                    return 0.0;
                }
                let values = count(lock(&e.inputs).len());
                let tall = match e.field.kind {
                    AskKind::Multiline => 4.0 * control,
                    AskKind::Person => 2.0 * control,
                    _ => control,
                };
                let add = if e.field.repeats { control } else { 0.0 };
                30.0 + values * (tall + 18.0) + add + 16.0
            }
            Node::Group { nodes, .. } if row_widths(nodes.iter()).is_some() => {
                // one row: as high as the highest field
                70.0 + nodes
                    .iter()
                    .map(|n| estimate(std::slice::from_ref(n), control))
                    .fold(0.0, f32::max)
            }
            Node::Group { nodes, .. } => 70.0 + estimate(nodes, control),
        })
        .sum::<f32>()
        + 12.0 * count(nodes.len())
}

/// A small count as a number of pixels' worth (a dialog has a few dozen fields at most).
fn count(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}
