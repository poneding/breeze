//! Application identity: what this build is, where it comes from, and its update state.
use crate::*;
use gpui_kit::component::Icon;

const AUTHOR: &str = "Pone Ding<poneding@gmail.com>";
/// The tile is displayed at 64 logical pixels; decode once at a bounded size.
const LOGO_MAX_PIXELS: u32 = 160;
const LOGO_BYTES: &[u8] = include_bytes!("../../../assets/brand/breeze-icon.png");
/// The desktop icon the Windows taskbar and X11 window display. Wayland reads
/// the icon from the installed desktop entry instead of the window.
const WINDOW_ICON_BYTES: &[u8] = include_bytes!("../../../assets/brand/breeze-icon-256.png");
/// Keeps the two credit labels in one left-aligned column.
const CREDIT_LABEL_WIDTH: f32 = 64.;

/// Decode the bundled brand tile into a bounded BGRA texture.
///
/// GPUI presents `RenderImage` frames as straight BGRA, matching its own still-image
/// decoder. The 1024 px master is downscaled once so the atlas keeps one small tile.
pub(super) fn brand_logo() -> Option<Arc<RenderImage>> {
    let decoded = image::load_from_memory(LOGO_BYTES).ok()?;
    let resized = decoded
        .resize(
            LOGO_MAX_PIXELS,
            LOGO_MAX_PIXELS,
            image::imageops::FilterType::Lanczos3,
        )
        .to_rgba8();
    let (width, height) = resized.dimensions();
    let mut pixels = resized.into_raw();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let buffer = image::RgbaImage::from_raw(width, height, pixels)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// Decode the bundled desktop icon into straight RGBA for the platform window.
///
/// The X11 backend publishes it as `_NET_WM_ICON`; the Windows window class
/// loads the icon resource compiled from `assets/brand/breeze.ico` instead, so
/// this raster is only consulted where the platform asks for one.
pub(super) fn window_icon() -> Option<Arc<image::RgbaImage>> {
    image::load_from_memory(WINDOW_ICON_BYTES)
        .ok()
        .map(|icon| Arc::new(icon.to_rgba8()))
}

impl Breeze {
    /// About is a single centered column: identity, update state, then credits.
    pub(super) fn about_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.p(cx);
        let version = env!("CARGO_PKG_VERSION");
        let content = column()
            .w_full()
            .max_w(px(home::PAGE_MAX_WIDTH))
            .gap_5()
            .items_center()
            .child(self.brand_tile(p))
            .child(
                column()
                    .gap_1()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Breeze"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.muted)
                            .child(tf!("Version {}", version)),
                    ),
            )
            .child(
                column()
                    .gap_2()
                    .items_center()
                    .child(
                        row()
                            .gap_3()
                            .children(self.update_actions(cx))
                            .child(self.update_check_button(cx)),
                    )
                    // Only a real result earns a line here; long failures wrap
                    // inside a bounded width and stay centered under the button.
                    .when_some(self.updates.message(), |column, message| {
                        column.child(
                            div()
                                .id("update-status")
                                .test_support()
                                .w_full()
                                .max_w(px(360.))
                                .text_center()
                                .text_size(px(12.))
                                .text_color(p.muted)
                                .child(message),
                        )
                    }),
            )
            .child(
                column()
                    .gap_3()
                    .items_start()
                    .child(about_credit(
                        "about-credit-author",
                        tr!("Author"),
                        div()
                            .id("about-author")
                            .test_support()
                            .text_size(px(12.))
                            .child(AUTHOR.to_string()),
                        p,
                    ))
                    .child(about_credit(
                        "about-credit-source",
                        tr!("Source code"),
                        Button::new("open-repository")
                            .ghost()
                            .small()
                            .icon(IconName::ExternalLink)
                            .label(updates::REPOSITORY.trim_start_matches("https://"))
                            .accessibility_label(tr!("Open the GitHub repository"))
                            .tooltip(tr!("Open the GitHub repository"))
                            .on_click(|_, _, cx| cx.open_url(updates::REPOSITORY)),
                        p,
                    )),
            );
        column()
            .id("about-body")
            .test_support()
            .flex_1()
            .min_h_0()
            .w_full()
            .items_center()
            .justify_center()
            .child(content)
    }

    fn brand_tile(&self, p: Palette) -> impl IntoElement {
        div()
            .id("brand-tile")
            .test_support()
            .w(px(64.))
            .h(px(64.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .map(|tile| match self.brand_logo.as_ref() {
                Some(logo) => tile.child(
                    img(logo.clone())
                        .size(px(64.))
                        .object_fit(ObjectFit::Contain),
                ),
                None => tile.child(
                    Icon::new(IconName::BookOpen)
                        .size(px(32.))
                        .text_color(p.muted),
                ),
            })
    }
}

/// One credit row: a muted label and its value share a line and start at the
/// same left edge, so the two values line up in one column.
fn about_credit(
    id: &'static str,
    label: &str,
    value: impl IntoElement,
    p: Palette,
) -> impl IntoElement {
    row()
        .id(id)
        .test_support()
        .gap_3()
        .items_center()
        .child(
            div()
                .w(px(CREDIT_LABEL_WIDTH))
                .flex_shrink_0()
                .text_size(px(11.))
                .text_color(p.muted)
                .child(label.to_string()),
        )
        .child(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bundled raster is the only brand asset loaded at runtime, so a broken
    /// export would ship unnoticed: a rasterizer that composites onto an opaque
    /// background turns the icon into a tile on a white square. Check that the
    /// decoded tile keeps the clear corner of its canvas, its charcoal tile, and
    /// its ivory pages.
    #[test]
    fn bundled_logo_keeps_its_transparent_margin_and_colours() {
        let logo = brand_logo().expect("bundled brand logo decodes");
        assert_eq!(logo.frame_count(), 1);
        let size = logo.size(0);
        assert_eq!(
            (size.width.0, size.height.0),
            (LOGO_MAX_PIXELS as i32, LOGO_MAX_PIXELS as i32)
        );
        let pixels = logo.as_bytes(0).expect("decoded frame pixels");

        // GPUI frames are BGRA. Sample points sit on the decoded canvas: the clear
        // corner outside the tile's rounded corner, the charcoal tile between the
        // top edge and the pages, the ivory left page, and the narrow spine
        // between the two pages.
        let at = |x: usize, y: usize| {
            let i = (y * LOGO_MAX_PIXELS as usize + x) * 4;
            [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
        };
        assert_eq!(at(0, 0), [0, 0, 0, 0], "canvas corner stays transparent");
        assert_eq!(at(80, 34), [44, 44, 44, 255], "tile stays charcoal");
        assert_eq!(at(58, 80), [232, 241, 245, 255], "page stays ivory");
        let spine = at(80, 80);
        assert_eq!(spine[3], 255, "pages are opaque inside the tile");
        assert!(
            spine[..3].iter().all(|channel| *channel < 100),
            "spine stays dark, not page-coloured: {spine:?}"
        );
    }

    /// The Dock draws the macOS raster at its own size, so a generous margin makes
    /// the application look smaller than the apps beside it. Apple's grid keeps
    /// 824 of 1024 px for the tile, but many Dock neighbours fill about 90
    /// percent, so the bundled macOS raster keeps 900 of 1024 px instead of
    /// drifting back to the smaller tile.
    #[test]
    fn bundled_logo_fills_the_standard_icon_grid() {
        let logo = brand_logo().expect("bundled brand logo decodes");
        let pixels = logo.as_bytes(0).expect("decoded frame pixels");
        let span = LOGO_MAX_PIXELS as usize;

        // A 50% alpha threshold measures the tile's rounded square, which leaves
        // the canvas margin and the corners out of the span.
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (span, span, 0, 0);
        for y in 0..span {
            for x in 0..span {
                if pixels[(y * span + x) * 4 + 3] >= 128 {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }

        let expected = 900. / 1024. * span as f32;
        let (width, height) = ((max_x - min_x + 1) as f32, (max_y - min_y + 1) as f32);
        assert!(
            (width - expected).abs() <= 1.5 && (height - expected).abs() <= 1.5,
            "tile spans {width}x{height} px of {span}, expected {expected:.2} px"
        );
        assert_eq!(
            (min_x, min_y),
            (span - 1 - max_x, span - 1 - max_y),
            "the canvas keeps the tile centred"
        );
    }

    /// The desktop icon reaches the window through a different decoder than the
    /// About tile: the release packages install this 256 px raster for Linux and
    /// X11 needs its pixels kept straight. A premultiplied or opaque decode would
    /// put a square around the tile in the taskbar.
    #[test]
    fn window_icon_decodes_the_packaged_raster_unpremultiplied() {
        let icon = window_icon().expect("bundled window icon decodes");
        assert_eq!(icon.dimensions(), (256, 256));
        // The canvas corner outside the rounded tile stays transparent, the tile
        // reaches the edge to fill the target size, and the middle keeps its
        // authored charcoal without a white fringe.
        assert_eq!(
            icon.get_pixel(0, 0).0[3],
            0,
            "canvas corner stays transparent"
        );
        assert_eq!(
            icon.get_pixel(128, 0).0[3],
            255,
            "the tile fills the canvas edge to edge"
        );
        assert_eq!(icon.get_pixel(128, 128).0[3], 255, "the tile is opaque");
        assert_eq!(
            icon.get_pixel(4, 4).0[3],
            0,
            "the rounded corner stays clear"
        );
    }

    /// Windows renders taskbar and shell icons at the requested target size with
    /// no extra padding, and selects the exact frame when the ICO carries it.
    /// The container therefore has to keep every size from the titlebar and tray
    /// through the taskbar and Start, with the 256 px frame filling its canvas.
    #[test]
    fn windows_icon_contains_every_shell_and_taskbar_size() {
        let bytes = include_bytes!("../../../assets/brand/breeze.ico");
        assert_eq!(&bytes[..4], &[0, 0, 1, 0], "ICO header");
        let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
        let mut sizes = Vec::new();
        let mut frame_256 = None;
        for index in 0..count {
            let entry = &bytes[6 + index * 16..6 + (index + 1) * 16];
            let width = if entry[0] == 0 {
                256u16
            } else {
                u16::from(entry[0])
            };
            let height = if entry[1] == 0 {
                256u16
            } else {
                u16::from(entry[1])
            };
            assert_eq!(width, height, "ICO frames stay square");
            assert_eq!(u16::from_le_bytes([entry[4], entry[5]]), 1);
            assert_eq!(u16::from_le_bytes([entry[6], entry[7]]), 32);
            let length = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
            let offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
            let end = offset + length;
            assert!(end <= bytes.len(), "ICO frame lies inside the file");
            if width == 256 {
                frame_256 = Some(&bytes[offset..end]);
            }
            sizes.push(width);
        }
        assert_eq!(
            sizes,
            [256, 128, 96, 80, 72, 64, 60, 48, 40, 36, 32, 30, 24, 20, 16]
        );
        let frame = image::load_from_memory(frame_256.expect("256 px frame"))
            .expect("256 px frame decodes")
            .to_rgba8();
        assert_eq!(frame.dimensions(), (256, 256));
        assert_eq!(
            frame.get_pixel(128, 0).0[3],
            255,
            "256 px taskbar frame fills its canvas"
        );
        assert_eq!(frame.get_pixel(0, 0).0[3], 0, "corner stays transparent");
    }

    /// The macOS bundle carries the ICNS container rather than the PNG used by
    /// the About page. Every iconset slot has to be present at its declared size,
    /// whether iconutil encoded it as PNG or as a legacy ARGB frame.
    #[test]
    fn macos_icon_contains_every_iconset_representation() {
        let bytes: &[u8] = &include_bytes!("../../../assets/brand/Breeze.icns")[..];
        assert_eq!(&bytes[..4], b"icns");
        assert_eq!(
            u32::from_be_bytes(bytes[4..8].try_into().unwrap()) as usize,
            bytes.len()
        );
        let mut sizes = Vec::new();
        let mut offset = 8;
        while offset + 8 <= bytes.len() {
            let kind: [u8; 4] = bytes[offset..offset + 4].try_into().unwrap();
            let length =
                u32::from_be_bytes(bytes[offset + 4..offset + 8].try_into().unwrap()) as usize;
            assert!(length >= 8 && offset + length <= bytes.len());
            let body = &bytes[offset + 8..offset + length];
            let size = match &kind {
                b"icp4" | b"ic04" => Some(16),
                b"ic11" | b"icp5" | b"ic05" => Some(32),
                b"ic12" | b"icp6" => Some(64),
                b"ic07" => Some(128),
                b"ic13" | b"ic08" => Some(256),
                b"ic14" | b"ic09" => Some(512),
                b"ic10" => Some(1024),
                _ => None,
            };
            if let Some(size) = size {
                if body.starts_with(b"\x89PNG\r\n\x1a\n") {
                    let image = image::load_from_memory(body).expect("ICNS PNG frame decodes");
                    assert_eq!((image.width(), image.height()), (size, size));
                } else {
                    assert!(
                        matches!(&kind, b"ic04" | b"ic05") && body.starts_with(b"ARGB"),
                        "unexpected ICNS frame encoding: {kind:?}"
                    );
                }
                sizes.push(size);
            }
            offset += length;
        }
        assert_eq!(offset, bytes.len());
        sizes.sort_unstable();
        sizes.dedup();
        assert_eq!(sizes, [16, 32, 64, 128, 256, 512, 1024]);
    }

    /// A renderer that approximates the tile's rounded corners with straight
    /// segments cannot be told apart from a good one by any single pixel, but its
    /// corners look cut off instead of curved. Follow the tile edge's 50% alpha
    /// contour across the top-left corner and measure how much its slope jumps from
    /// row to row: a curve stays around a third of a pixel, while a polygonal
    /// approximation steps by nearly four at each vertex.
    #[test]
    fn bundled_logo_draws_the_tile_corner_as_a_curve() {
        let master = image::load_from_memory(LOGO_BYTES)
            .expect("bundled brand logo decodes")
            .to_rgba8();
        assert_eq!(master.dimensions(), (1024, 1024));

        let coverage = |x: u32, y: u32| f32::from(master.get_pixel(x, y).0[3]);

        // The macOS raster spans 900 px from (62, 62). These rows walk its
        // top-left corner arc from just below the top edge to the left edge; the
        // first few rows are skipped, because there the arc runs nearly parallel
        // to the top edge and even a true curve's slope changes quickly.
        let mut crossings = Vec::new();
        for y in 70..330 {
            let mut previous = coverage(62, y);
            for x in 63..360 {
                let current = coverage(x, y);
                if previous < 128. && current >= 128. {
                    crossings.push((x - 1) as f32 + (128. - previous) / (current - previous));
                    break;
                }
                previous = current;
            }
        }
        assert!(
            crossings.len() > 180,
            "the corner arc has to cross every row: {} rows crossed it",
            crossings.len()
        );

        let steepest = crossings
            .windows(3)
            .map(|rows| ((rows[2] - rows[1]) - (rows[1] - rows[0])).abs())
            .fold(0., f32::max);
        assert!(
            steepest < 1.5,
            "the tile corner is a curve, not a polygon: steepest slope jump {steepest:.2} px"
        );
    }
}
