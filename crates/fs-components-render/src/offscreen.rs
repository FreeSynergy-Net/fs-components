//! An element as a picture, drawn without a window.
//!
//! Pattern: Facade over Blinc's offscreen renderer; one function keeps the fixed order (runtime,
//! element, stylesheet, layout, draw, write) with two steps supplied by the caller.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use blinc_app::{BlincApp, BlincConfig};
use blinc_core::reactive::global_graph;
use blinc_core::{BlincContextState, HookState};
use blinc_layout::css_parser::Stylesheet;
use blinc_layout::prelude::{ElementBuilder, RenderTree};

use crate::error::RenderError;
use crate::setup::{bundle, register_fonts};

/// The size of a picture and the style sheet to draw it with.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canvas {
    /// Width in pixels (not 0).
    pub width: u32,
    /// Height in pixels (not 0).
    pub height: u32,
    /// The caller's style sheet (theme variables only).
    pub css: String,
    /// Also the default look of Blinc's own widgets (checkbox, button ...), which a window installs before its first frame.
    pub window_styles: bool,
    /// Blinc's motion promotion; on unless [`Canvas::without_motion_promotion`]. A window runs with Blinc's default, which is OFF
    /// (a window opens it only through `BLINC_MOTION_PROMOTION`), so [`Canvas::without_motion_promotion`] draws what a window shows.
    pub motion_promotion: bool,
}

impl Canvas {
    /// A canvas of `width` x `height` with the style sheet `css`.
    pub fn new(width: u32, height: u32, css: impl Into<String>) -> Self {
        Self {
            width,
            height,
            css: css.into(),
            window_styles: false,
            motion_promotion: true,
        }
    }

    /// The same canvas drawn WITHOUT the motion promotion, as a window is drawn with Blinc's default (off).
    /// Since Blinc d8a6e294 and 1bdb94fa nothing of the page shows through a dialog in either case.
    #[must_use]
    pub fn without_motion_promotion(mut self) -> Self {
        self.motion_promotion = false;
        self
    }

    /// The same canvas with the default look of Blinc's own widgets, as a window has it.
    #[must_use]
    pub fn with_window_styles(mut self) -> Self {
        self.window_styles = true;
        self
    }
}

/// Draw the element made by `build` to a PNG at `path`.
///
/// `build` gets the width and height and runs after the runtime and the text measurer are up, because
/// elements read theme and reactive state and measure their text. `after_layout` runs once the layout
/// is known and before drawing, for a direct change such as scroll physics; a change sent through a
/// signal is drawn only as far as the first frames after the layout go (areas that depend on the signal are built
/// again, up to three rounds). Not while a window of this process is open: it resets
/// that window's theme. The picture is on the light theme. Only one picture is drawn at a time: Blinc keeps its state in process-wide singletons.
///
/// # Errors
/// [`RenderError`] if the size is 0, there is no graphics adapter, the style sheet does not parse,
/// or the picture cannot be drawn or written.
pub fn draw_to_png<E, B, L>(
    canvas: &Canvas,
    build: B,
    after_layout: L,
    path: &Path,
) -> Result<(), RenderError>
where
    E: ElementBuilder + 'static,
    B: FnOnce(f32, f32) -> E,
    L: FnOnce(),
{
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let (width, height) = (canvas.width, canvas.height);
    if width == 0 || height == 0 {
        return Err(RenderError::EmptyCanvas);
    }
    init_runtime(&canvas.css);
    register_fonts();
    #[allow(clippy::cast_precision_loss)] // picture sizes are far below 2^23
    let (w, h) = (width as f32, height as f32);
    let mut app = BlincApp::with_config(BlincConfig {
        sample_count: 1,
        // the picture has the motion promotion on unless the canvas says not (a window runs with Blinc's default, off)
        motion_promotion: canvas.motion_promotion,
        ..Default::default()
    })
    .map_err(|e| RenderError::NoGraphics(e.to_string()))?;
    blinc_layout::init_text_measurer();
    let ui = build(w, h);
    let mut tree = RenderTree::from_element(&ui);
    let vars = blinc_theme::ThemeState::get().to_css_variable_map();
    let mut css = String::new();
    if canvas.window_styles {
        css.push_str(blinc_layout::ua_styles::UA_STYLES);
        css.push('\n');
    }
    for sheet in &bundle(&canvas.css).css_sources {
        css.push_str(sheet);
        css.push('\n');
    }
    let sheet = Stylesheet::parse_with_variables(&css, &vars)
        .map_err(|e| RenderError::Stylesheet(e.to_string()))?;
    tree.set_stylesheet(sheet);
    tree.apply_stylesheet_layout_overrides();
    tree.apply_stylesheet_base_styles();
    tree.compute_layout(w, h);
    // What a window does in its next frames: areas that depend on a signal the layout just changed (a text area that
    // learned its real width) are built again and laid out again. Bounded, like the window's own drain.
    for _ in 0..3 {
        let rebuilt = tree.process_pending_subtree_rebuilds();
        let updates = tree.take_pending_property_updates();
        let moved = !updates.is_empty();
        tree.apply_partial_property_updates(updates);
        if !rebuilt && !moved {
            break;
        }
        tree.compute_layout(w, h);
    }
    after_layout();
    let texture = offscreen_texture(&app, width, height);
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    app.render_tree(&tree, &view, width, height)
        .map_err(|e| RenderError::Draw(e.to_string()))?;
    let rgba = app
        .read_texture_to_rgba8(&texture, width, height)
        .map_err(|e| RenderError::Draw(e.to_string()))?;
    image::save_buffer(path, &rgba, width, height, image::ColorType::Rgba8)
        .map_err(|e| RenderError::Write(e.to_string()))
}

/// The scheme a picture is drawn with: `FS_RENDER_SCHEME` (`render`) wins over `FS_COLOR_SCHEME` (`color`); a value
/// other than `dark` or `light` (any case) says nothing and the next one decides; nothing at all is light. A picture
/// never asks the desktop: it has to be the same on every machine.
pub fn picture_scheme(render: Option<&str>, color: Option<&str>) -> blinc_theme::ColorScheme {
    for value in [render, color].into_iter().flatten() {
        match value.trim().to_ascii_lowercase().as_str() {
            "dark" => return blinc_theme::ColorScheme::Dark,
            "light" => return blinc_theme::ColorScheme::Light,
            _ => {}
        }
    }
    blinc_theme::ColorScheme::Light
}

/// What the window runner sets up before the first frame: theme and reactive state.
fn init_runtime(css: &str) {
    // `FS_RENDER_SCHEME=dark` draws with the dark scheme, to look at both without a window; the `--picture` mode
    // of a program is told the scheme with `FS_COLOR_SCHEME` (as its window is), which counts here too.
    let scheme = picture_scheme(
        std::env::var("FS_RENDER_SCHEME").ok().as_deref(),
        std::env::var("FS_COLOR_SCHEME").ok().as_deref(),
    );
    blinc_theme::ThemeState::init(bundle(css), scheme);
    // What the window runner installs: the notifier that tells stateful areas which signals changed.
    blinc_core::reactive::set_stateful_deps_notifier(|ids| {
        blinc_layout::check_stateful_deps(ids);
    });
    if !BlincContextState::is_initialized() {
        BlincContextState::init(
            global_graph(),
            Arc::new(Mutex::new(HookState::new())),
            Arc::new(std::sync::atomic::AtomicBool::new(false)),
        );
    }
}

/// A texture to draw into and read back from.
fn offscreen_texture(app: &BlincApp, width: u32, height: u32) -> wgpu::Texture {
    app.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("fs-components picture"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: app.texture_format(),
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}
