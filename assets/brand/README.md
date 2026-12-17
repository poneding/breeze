# Breeze identity

## Concept

One open book on a charcoal rounded tile. Two ivory pages with a narrow gap at the
spine read as a single book rather than two loose leaves, and the silhouette stays
recognizable down to 16 px. No wordmark is embedded, so the icon remains usable at
small sizes and across interface languages.

The tile is flat charcoal (`#2C2C2C`) with rounded corners. The pages are ivory
(`#F5F1E8`). The tile edge is the icon's only antialiased boundary: the page paths
are drawn *over* the tile rather than knocked out of it, because a knockout would
antialias the hole edge and the page edge against each other and leave a
translucent seam around each page. The standalone monochrome mark is the book
alone, without the tile, in `#2C2C2C`. The logo does not change document colors or
UI palette preferences.

The master draws the tile alone, filling a 1024 px canvas, because platforms frame
app icons differently. macOS places app icons inside a clear margin; Apple's grid
keeps 824 of the 1024 px canvas for the tile, but many third-party Dock icons fill
about 90 percent, so the macOS rasters keep **900 of 1024 px** for the tile and sit
at the visual size of their neighbours without touching the canvas edge. Windows
displays taskbar and shell icons at the requested target size without adding tile
padding, and Linux draws hicolor icons the same way, so their rasters fill the
canvas edge to edge. Each raster therefore carries the canvas its consumer expects
rather than one shared composition.

## Files

- `breeze-icon.svg`: editable 1024 × 1024 master. The tile fills the canvas; the
  platform canvases are added while rasterizing.
- `breeze-mark.svg`: single-color symbol on transparency. For dark backgrounds,
  change its root fill to ivory; preserve the two page paths and their spacing.
- `breeze-icon.png`: 1024 × 1024 RGBA icon on the macOS canvas, so the tile covers
  900 px. Supplies the About page tile, general use, and installer artwork.
- `breeze-icon-256.png`: 256 × 256 RGBA icon drawn edge to edge for Linux desktop
  integration (`hicolor` themes and the AppImage), and the X11 window icon. Wayland
  has no window icon property and resolves `breeze.png` through the window's
  `app_id` and the installed desktop entry instead. Installers cannot resize it
  themselves because the release tool is standard-library-only.
- `Breeze.icns`: macOS icon with 16, 32, 128, 256 and 512 point representations at
  1× and 2×, all on the 900 px macOS canvas. Used by `scripts/bundle-macos.sh` and
  `scripts/release.py`.
- `breeze.ico`: Windows icon with 16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80,
  96, 128 and 256 pixel images, drawn edge to edge so the tile fills the target
  size Windows uses for the titlebar, tray, taskbar and Start. The smaller frames
  are stored as 32 bpp BGRA and the 256 px frame as PNG so the tile keeps its
  antialiased edges and rounded corners. The Windows installer resources reference
  it, and `crates/breeze-app/build.rs` embeds it as executable icon resource 1.
  That resource is what GPUI loads for the window class (taskbar and Alt-Tab) and
  what Explorer shows for the executable, its shortcuts, and the PDF association.

## Regenerating the rasters

`scripts/brand-icons.sh` reproduces every raster above from the master SVG. It
needs macOS (QuickLook and `iconutil`) and ImageMagick 7, and is not part of the
application build:

```sh
scripts/brand-icons.sh
```

Each raster is the master rendered at its target size with the platform's own
viewBox: Windows and Linux use the master's full-bleed viewBox, while macOS widens
the viewBox around the tile so it covers 900 of 1024 px. The system SVG renderer
draws the artwork; ImageMagick never does. ImageMagick's own SVG renderer flattens
each rounded corner into straight segments — up to 3.8 px of deviation on a
1024 px arc — which makes the corner look cut off instead of curved, so it is kept
to the channel arithmetic and the ICO container only.

QuickLook composites onto an opaque background, so the transparent margin survives
only as the difference between two renders of the same size, one over white and one
over black: `alpha = 255 - (white - black)`, and dividing the black render by that
alpha un-premultiplies it, which recovers charcoal and ivory at their authored
values and leaves every transparent pixel at zero. That needs a graphical session,
so this script runs on a logged-in Mac rather than over plain SSH. `iconutil`
assembles the ICNS container. These are asset-authoring tools, not application
dependencies. Intermediates stay beneath `target/`.

Do not stretch, outline, add text to, or rearrange the mark. Leave generous clear
space around the standalone symbol. Keep the platform margins: the macOS raster
belongs on the 900 px canvas with the frame left transparent, while the Windows
ICO and Linux raster fill their canvas; no second rounded tile, shadow, or inner
margin belongs around the icon.

## Verification scope

The script prints the canvas and the measured artwork span of every raster and
fails when the artwork no longer covers the share its platform expects, which is
what keeps an icon from quietly shrinking again. `crates/breeze-app` repeats that
check for the embedded macOS and Linux rasters, verifies the Windows ICO directory
and PNG frame, and follows the tile edge's 50% alpha contour across a corner: it
fails when the artwork leaves its expected share, when an ICO frame is missing,
or when the contour's slope jumps by more than a pixel and a half between rows,
which is what a renderer that flattens the corner into straight segments does. A
re-export therefore reaches a failing test instead of a release. On macOS,
IconServices caches an application icon against the bundle's own modification
date, so a review bundle rebuilt in place can keep showing the previous artwork in
the Dock; `scripts/bundle-macos.sh` touches the bundle for that reason.

Rasterization is otherwise checked by reading back pixel values: the canvas corner
stays transparent, the page interiors stay opaque, and the tile and page colors
stay at their authored values on antialiased edges, at 16, 32, 48, 64, 128, 256,
512, and 1024 px. The ICNS and ICO containers are re-extracted and sampled. This is
not native Dock, Windows taskbar, or Linux desktop acceptance, and no in-reader
branding area is added.
