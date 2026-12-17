# Work package 35: EPUB layout font lookups

Planning baseline: December 16, 2026. Status: **implemented and locally
verified**.

## Problem

Opening a long EPUB chapter on Windows spent about a minute before the first
page appeared, and `ui_tests::epub_wheel_turns_pages_without_a_render_per_event`
never produced a frame within its 90-second wait. Measured on the 40-paragraph
fixture from the UI tests, through the adapter, in a debug build:

| Step | Time |
|---|---|
| `Book::open` | 11.9 ms |
| `prepare` — `Document::from_bytes` | 1.5–2.7 ms |
| `prepare` — `Document::layout(width, height, font_size)` | 1.5–2.8 ms |
| `prepare` — `Document::page_count()`, the first pagination | 56.9–65.4 s |
| any system font request (`load_system_font`) | ≈ 1.2 s |
| `Book::render`, 40-paragraph chapter, whole call | 53.4 s |

A probe loader that logged every `load_font` call showed where the pagination
time went: `Document::page_count()` itself only paginates, and the cost inside it
was **43 requests for the CSS default family `serif`, regular, non-italic**, each
costing about 1.2 s — 52.0 s of the 53.4 s render.

Two layers multiplied:

1. `mupdf`'s `SystemFontLoader` resolves a request by calling
   `font-kit`'s `select_by_postscript_name`. On DirectWrite (and the filesystem
   backend) that default implementation walks `all_families()`, loads every face
   of every family and compares its PostScript name. That is a full scan of the
   installed font collection for a single lookup, and it fails for `serif`
   anyway because `serif` is not a family name; the loader then strips
   `MT`/`PS`/`IdentityH` suffixes and tries again as a family title, which fails
   too. MuPDF then falls back to its HTML default font.
2. MuPDF's `fz_write_story` iterates HTML layout until the placed content is
   stable, and each iteration creates a fresh `fz_story` with a fresh
   `fz_html_font_set`. `fz_load_html_font` consults the font set, misses, and
   asks the system loader again. So the lookup repeats per styled block and per
   pass: 40 paragraphs × a couple of passes ≈ 43 requests.

The same mechanism explains the October 17 entry: `layout(396, 600)` for
two-page reading "never returned" on Windows, because the narrower column
divides the same 80-paragraph chapter into more pages, so the stabilisation loop
runs more passes and each pass paid the full scan again.

## Fix

`breeze-reflow` now owns system font resolution in `breeze_reflow::fonts`:

- `fonts::install()` registers a `mupdf::FontLoader` once per process. It is
  called from `breeze-app`'s `run()` before the PDF worker is created, and from
  `epub::Book::open` so tests and library callers get it too.
- The loader maps the CSS generic families (`serif`, `sans-serif`,
  `monospace`, `cursive`, `fantasy`) to `font-kit`'s own `FamilyName` generics,
  which resolve to the platform's installed equivalents, instead of treating
  them as family titles. That is the request MuPDF's HTML layout actually makes.
- Real family names are resolved with `select_best_match`, which looks the
  family up directly rather than scanning the collection. The candidate list
  also tries the PDF subset-prefix form (`ABCDEF+Arial-Bold`) and the
  `MT`/`PS`/`IdentityH` suffix forms MuPDF's own loader strips.
- A PostScript-name index (lower-cased name → handle) is built lazily, at most
  once, and only for names that look like PostScript names (mixed case, no
  whitespace). That keeps PDFs requesting exact PostScript faces working
  without paying for the index on every CSS family.
- Resolved face bytes and the request shape `(name, bold, italic, exact)` are
  cached, including misses, so repeat requests copy a cached face into MuPDF
  instead of touching the system source again.
- The workspace no longer enables MuPDF's `system-fonts` feature. Leaving it on
  would let every miss in this loader fall through to the scanning loader
  again. `breeze-reflow` depends on `font-kit` 0.14.3 directly (the version
  already in the lockfile), and the CJK hooks continue to come from the bundled
  `bundled-fonts-droid` / `bundled-fonts-noto` providers.

The source change is `crates/breeze-reflow/src/fonts.rs` plus its registration
points; the `mupdf` version and every other dependency are unchanged.

## Measurements after the fix

Same Windows machine, same fixtures, debug build with dependencies at
`opt-level = 2`:

| Work | Before | After |
|---|---|---|
| 40-paragraph chapter, `Book::render` | 53.4 s (52.0 s in font lookups) | **113 ms** |
| `breeze-reflow` `epub_reading` suite | 1394.99 s for 9 tests | 0.83 s for 10 tests |
| `breeze-reflow` library suite | 95.28 s for 25 tests | 0.96 s for 30 tests |
| `breeze-pdf` library suite | 115.66 s for 40 tests | 8.83 s for 40 tests |
| `breeze-pdf` `page_requests` suite | 87.82 s for 8 tests | 1.78 s for 8 tests |
| `breeze-app` unit and UI suite | 700.21 s; 296 passed, 1 failed, 3 ignored | 61.41 s; 298 passed, 0 failed, 2 ignored |
| `ui_tests::epub_wheel_turns_pages_without_a_render_per_event` (60 paragraphs) | no frame within 90 s | passes; all 5 EPUB UI tests in 0.50 s |
| `ui_tests::epub_two_page_reading_fills_the_content_area` (80 paragraphs, 396 px column) | never returned on Windows; ignored | passes in 0.54 s |
| CJK prose page, first render | 4.0–5.3 s on a hosted Windows runner | 54.6 ms first page, 48.9 ms page turn here |

The PDF suites were paying the same scan for non-embedded or non-base14 fonts;
they now resolve through the same loader. The two remaining app-suite ignores
are the subprocess entry point and the network release-redirect test, both
unchanged from before.

## Test changes

- `crates/breeze-reflow/tests/epub_reading.rs` gains
  `a_long_chapter_lays_out_without_rescanning_system_fonts`: a 40-paragraph
  chapter must render within 20 s, far above the sub-second cost of a working
  lookup and far below the ~53 s of the scanning one.
- `CJK_PAGE_BUDGET_MS` is now `Some(2000)` on Windows too, where it was `None`
  because the hosted runner needed 4.0–5.3 s; the page now costs about 50 ms
  locally.
- `ui_tests::epub_two_page_reading_fills_the_content_area` drops its Windows
  `ignore` attribute; the two-page column it exercises now lays out in half a
  second.

## Verification

Performed on Windows 11 (build 26300), Rust 1.100.1 `x86_64-pc-windows-msvc`,
MSVC 14.44 with Windows SDK 10.0.26100, LLVM 23.1.7, with `TEMP`/`TMP` under
`target/`:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked --no-fail-fast -- --test-threads=1`
- the built application starts with an isolated `BREEZE_DATA_DIR`, opens a
  responding window and writes no startup error.

macOS and Linux native runs remain unverified for this phase; the loader uses
`font-kit`'s platform sources (DirectWrite, CoreText, Fontconfig), which are the
same ones MuPDF's removed loader used.
