# Work package 34: GPUI Kit 1.0 and dependency refresh

Planning baseline: December 16, 2026. Status: **implemented and locally
verified; native visual inspection and non-Windows runtime checks pending**.

## Scope

Upgrade the pinned native UI stack from GPUI Kit 0.10.0 to 1.0.0 — the release
that makes the Kit's own API stable and moves the default backend from the
Kit-maintained `gpui-pre` snapshots to the official standalone GPUI 0.3.0
crates — and refresh the other pinned dependencies that had newer releases:

| Dependency | Before | After |
|---|---|---|
| `gpui-kit` (with `gpui-base`, `gpui-component`, `gpui-kit-assets`, GPUI) | 0.10.0 | 1.0.0 (GPUI 0.3.0) |
| `lopdf` | 0.46.0 | 0.48.0 |
| `docx-rs` | 0.4.21 | 0.4.22 |
| `rbook` | 0.7.12 | 0.7.13 |
| `ureq` | 3.5.0 | 3.6.0 |
| `zip` | 9.2.2 | 9.9.0 |
| `unicode-segmentation` | 1.13.3 | 1.14.0 |
| `base64` | 0.22.1 | 0.23.1 |
| `url` | 2.5.8 | 2.5.9 |

Pins that follow a dependency's own pin were kept: `lyon_path` 1.0.19 and
`resvg` 0.49.0 are the releases GPUI 0.3.0 links, so Breeze's stroke types and
SVG rasterizer stay on the same versions; `mupdf` 0.8.0, `ropey`
2.0.0-beta.1, `quick-xml` 0.42.0, `percent-encoding` 2.3.2, `sys-locale`
0.3.2, `semver` 1.0.28, `markdown` 1.0.0, `mermaid-rs-renderer` 0.3.1 and
`embed-resource` 3.0.12 were already the newest releases.

## Compatibility changes

Skipping 0.11, 0.12 and 0.13 in one step brings their breaking changes with the
1.0 series' own. Each item below is the migration Breeze needed.

- **Official GPUI backend.** `gpui_kit::*` now re-exports official GPUI 0.3.0
  instead of the `gpui-pre` snapshots. Breeze depends only on the facade, so no
  import changed; the `gpui-pre` Cargo feature keeps its name and selects the
  official crates.
- **Opaque, non-generic `Path`.** `gpui::Path` lost its `Pixels` parameter,
  its public `vertices`/`bounds` fields, `Path::new`, and the tessellation
  tolerance on `StrokeOptions`/`FillOptions`. Stroke options are plain fields
  now. Annotation polylines build one `PathBuilder` for the whole stroke and
  paint it once, which also removes the workaround for the retired 16-bit mesh
  index limit. GPUI bins curves into tiles itself, at its own fixed tolerance,
  after the page-to-window transform.
- **Asynchronous window opening.** `gpui_kit::open_window` returns
  `Task<Result<(AnyWindowHandle, Entity<V>)>>` with a `'static` builder.
  `main` opens its first window from a task and reports a failure through the
  existing startup log before quitting. The `Breeze` test fixture uses the
  harness's synchronous window opener, which keeps `app(cx)` usable from the
  first assertion.
- **`Window::paint_layer` lost its bounds argument.** The Markdown scrollbar
  cover paints inside `paint_layer(|window| …)` and fills its own bounds.
- **RaTeX no longer drives a GPUI runtime.** `ratex-gpui` 0.4.x renders
  against `gpui-pre`, so its `Hsla` and `RenderImage` do not interchange with
  the official runtime, and keeping it would link a second GPUI. Breeze now
  calls `ratex-parser`, `ratex-layout` and `ratex-render` directly in
  `math_render`, reproducing the published render-and-recolour step (black on
  white to the theme's text colour on transparent straight BGRA) and wrapping
  the result in its own texture. `ratex-gpui` is no longer a dependency.
- **`lopdf` 0.48 numbers.** `Object::Real` holds `f64`, so the annotation
  appearance writer converts the `f32` geometry it already stores.

Behaviour changes that compile unchanged but affect presentation are recorded
here rather than fixed: GPUI Kit now scrolls a focused control into view when
Tab, Shift+Tab, the arrow keys, Home/End or Page Up/Down move focus; inline
images in `TextView` sit on the text baseline instead of being centered on the
line; pasting multiple lines into a single-line input converts each line break
to one space; and a read-only input no longer records undo history. Breeze's
own single-line inputs already prevented multiline paste, and it has no
read-only `Input` that keeps history.

## Component metrics and view fixes

Three places needed a real change rather than a mechanical edit:

- **Icon-only tabs are rem-sized.** Kit 1.0 sizes a small icon button — and a
  small tab's height — from 1.5 rem, where 0.10 used fixed pixels. With Breeze's
  15 px base font that is 22.5 logical pixels, so the old 24 px width pin left
  the tab 24 × 22.5. `style::icon_tab` states the width in rems, which keeps the
  tab square and the same size as the icon buttons beside it at any theme font
  size. The regression test now derives the expected square from the window's
  rem size instead of a fixed 24 px.
- **The UI test fixture opens a real window.** Kit's 1.0 root view owns the
  dialog, sheet and popup state; a window opened straight from
  `TestAppContext` has no `Root`, so every dialog test panicked with “component
  window state is missing”. The `app(cx)` fixture now drives Kit's asynchronous
  opener to completion, which also means `TitleBar::window_options()` and the
  theme's rem size apply to tests as they do in the application.
- **EPUB documents are not laid out before the reader is measured.** The reader
  used to request a layout as soon as the worker existed, at a 600 × 800
  placeholder viewport, and then again once the reading surface reported its
  real bounds. MuPDF paginates the whole chapter for each request, so the first
  result was pure waste — measured here at 65 s for a 40-paragraph chapter. The
  request is now skipped until `on_prepaint` reports a real viewport.

Two tests also changed to match the new runtime rather than Breeze behavior:
image atlas entries are dropped while a frame is drawn, so the atlas regression
renders a frame before asserting they are gone; and `TestAppContext::condition`
now gives up after three seconds, which a cold six-visible-plus-twelve-lookahead
tile pass can exceed, so that regression waits on a 60-second budget and reports
what it never reached.

## Theme gallery

The bundled gallery is refreshed to the published `gpui-component 1.0.0`
source commit `9c586e3a6ee147841a75aed97a33dcc8f47a870f`. Four files changed
upstream since 0.10.0 — `aurora`, `flexoki`, `kibble`, `macos-classic` — and
are byte-identical to the upstream blobs again. The other seventeen are
unchanged from the earlier pin. The gallery still defines 21 files, 36 named
themes (11 light, 25 dark), so persisted theme names need no migration.

## Toolchain note

On Windows, `mupdf-sys` 0.8.0's bindgen output omits the C11 `max_align_t`
type when libclang is left on its default C standard, and the `mupdf` crate
then fails to compile. `BINDGEN_EXTRA_CLANG_ARGS=-std=c11` (with
`LIBCLANG_PATH` pointing at the LLVM installation) restores the binding. This
is a build-environment requirement of the pinned engine revision, not a change
to Breeze's code or dependency set.

## Verification

Performed on Windows 11 (build 26300), Rust 1.100.1 `x86_64-pc-windows-msvc`,
MSVC 14.44 with Windows SDK 10.0.26100, LLVM 23.1.7, with `TEMP`/`TMP` under
`target/`:

- `cargo fmt --all -- --check`
- `cargo check --workspace --all-targets --locked`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked --no-fail-fast -- --test-threads=1`:
  296 application tests passed, 1 failed and 3 ignored in 700 s, and every
  other workspace suite passed (20 + 40 + 1 + 1 + 8 + 5 + 0 + 25 tests, 7
  ignored).

The single failure is `ui_tests::epub_wheel_turns_pages_without_a_render_per_event`,
which is the failure already recorded on November 25; it still produces no frame
within its unchanged 90-second wait, now for a 60-paragraph chapter. The engine
cost behind it is measured and reported in the plan's measurements:
MuPDF's HTML pagination for the EPUB fixtures runs at roughly 1.6 s per
paragraph on this machine, against milliseconds for PDF pages, which is far
above what the engine should need and is independent of the UI upgrade. The
sibling EPUB regression that only crossed one page now passes, because it no
longer pays for a discarded placeholder layout. Work package 35 later resolved
this failure.

The built binary was launched with an isolated `BREEZE_DATA_DIR` under
`target/smoke/`: it opened a responding `Breeze · local reading workspace`
window, wrote no startup error, and was stopped cleanly. macOS and Linux native
runs remain unverified for this phase, as does a native visual inspection of the
theme gallery, annotation overlay and formula rendering on Windows.

## Measurements

EPUB layout cost, measured on the fixtures the tests use (Windows, debug build
with dependencies at `opt-level = 2`, 8 logical cores):

| Work | Time |
|---|---|
| `Document::from_bytes` for one chapter (EPUB) | 1.5–2.7 ms |
| `Document::layout(width, height, font_size)` | 1.5–2.8 ms |
| `Document::page_count()` — MuPDF HTML pagination | 56.9–65.4 s |
| 40-paragraph chapter, full `prepare()` | 56.9–65.4 s |
| 60-paragraph chapter, first frame the test waits for | > 90 s (budget) |

The pagination step is where the cost sits, and it scales with paragraph count,
which points at the system-font lookup path (`mupdf` with `system-fonts` through
`font-kit`/DirectWrite) rather than at Breeze. PDF pages in the same run render
in milliseconds. This is the reported performance problem: it makes opening a
long EPUB chapter take a minute on Windows, and it is what keeps
`epub_wheel_turns_pages_without_a_render_per_event` beyond its wait. Options —
in preference order — are an upstream fix or pin for the Windows system-font
lookup, caching the font match per family/style for the life of the document,
or a bounded per-chapter layout that reports progress. None is attempted here.

[Work package 35](35-epub-layout-font-lookup.md) later pinned the cost to 43
repeated `serif` lookups per chapter through that scanning loader, replaced it
with `breeze_reflow::fonts`, and turned the failing test green.
