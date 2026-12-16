//! LaTeX formulas are typeset by RaTeX and rasterized to a GPUI texture here.
//!
//! The formula pipeline is kept independent of the UI runtime: parses LaTeX,
//! lays it out, rasterizes it to PNG, and recolours the grayscale raster to the
//! host text colour on a transparent background. Ratex's `ratex-gpui` helper
//! crate is not used because it renders against the retired `gpui-pre`
//! snapshots, whose `RenderImage` and colour types do not interchange with the
//! official GPUI runtime the rest of the application uses.
use crate::*;
use ratex_layout::{LayoutOptions, layout, to_display_list};
use ratex_parser::parse;
use ratex_render::{RenderOptions, render_to_png};

/// Logical padding RaTeX leaves around the formula, in pixels.
const PAD: f32 = 8.0;

/// A typeset formula and its logical (device-independent) size.
pub(super) struct Formula {
    pub image: Arc<RenderImage>,
    pub width: f32,
    pub height: f32,
}

/// Render LaTeX to a texture, or `None` when it does not parse, lay out or
/// rasterize.
///
/// Glyphs are painted in `color` — the host's text colour — on a transparent
/// background so a formula blends into any theme. `dpr` is the device pixel
/// ratio the raster is produced at; `font_size` is in logical pixels.
pub(super) fn render_latex(
    latex: &str,
    font_size: f32,
    dpr: f32,
    color: gpui_kit::Hsla,
) -> Option<Formula> {
    let rgb = color.to_rgb();
    let rgb = [
        (rgb.r * 255.0).round() as u8,
        (rgb.g * 255.0).round() as u8,
        (rgb.b * 255.0).round() as u8,
    ];
    let (bgra, width, height) = rasterize(latex, font_size, dpr, rgb)?;
    let image = texture(Pixels {
        width,
        height,
        bgra,
    })
    .ok()?;
    Some(Formula {
        image,
        width: width as f32 / dpr,
        height: height as f32 / dpr,
    })
}

/// The GPUI-free half: LaTeX to straight (non-premultiplied) BGRA pixels.
fn rasterize(latex: &str, font_size: f32, dpr: f32, rgb: [u8; 3]) -> Option<(Vec<u8>, u32, u32)> {
    let nodes = parse(latex).ok()?;
    let lbox = layout(&nodes, &LayoutOptions::default());
    let display_list = to_display_list(&lbox);
    let options = RenderOptions {
        font_size,
        padding: PAD,
        device_pixel_ratio: dpr,
        ..Default::default()
    };
    let png = render_to_png(&display_list, &options).ok()?;
    let rgba = image::load_from_memory(&png).ok()?.into_rgba8();
    let (width, height) = rgba.dimensions();
    let mut bytes = rgba.into_raw();
    // RaTeX rasters black glyphs on opaque white. Recolour to `rgb` on a
    // transparent background: a pixel's darkness becomes the glyph's alpha
    // (white background becomes 0, black glyph becomes opaque), painting `rgb`
    // flat. GPUI textures hold straight BGRA, so the colour stays unpremultiplied.
    let [r, g, b] = rgb;
    for pixel in bytes.as_chunks_mut::<4>().0 {
        let alpha = 255 - pixel[0];
        pixel[0] = b;
        pixel[1] = g;
        pixel[2] = r;
        pixel[3] = alpha;
    }
    Some((bytes, width, height))
}
