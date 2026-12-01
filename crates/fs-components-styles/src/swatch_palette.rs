//! The colours of the names `color-0` to `color-6`: the palette of a colour choice (the block `swatch`).
//!
//! Pattern: none - constants (the one place the colours of the palette stand; no component writes a colour literal). Stand-in values:
//! every style gets the same seven until the styles carry the palette themselves (the contract says the theme owns the colour).

/// Key and CSS colour (hex, so a value written into a `color` field is a valid RFC 8984 colour) of the seven colours.
pub const SWATCH_PALETTE: [(&str, &str); 7] = [
    ("color-0", "#d93025"),
    ("color-1", "#e8710a"),
    ("color-2", "#f9ab00"),
    ("color-3", "#188038"),
    ("color-4", "#1a73e8"),
    ("color-5", "#8430ce"),
    ("color-6", "#5f6368"),
];
