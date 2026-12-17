# Implementation Roadmap

Implementation was authorized on September 29, 2026, after acceptance of the compact UI direction. On October 14, 2026, the user selected MuPDF via `mupdf-rs` and accepted AGPL-compatible source distribution. This authorizes that engine migration, not weaker fidelity/performance requirements.

The November 13, 2026 reader menu and Markdown/PDF conversion request is tracked
in [work package 33](33-document-export.md). The December 16, 2026 dependency
upgrade to GPUI Kit 1.0.0 is tracked in [work package 34](34-gpui-kit-1.0-upgrade.md),
and the EPUB layout font lookup fix that followed it in
[work package 35](35-epub-layout-font-lookup.md).

## Delivery order

| Stage | Plan | Outcome |
|---|---|---|
| 1 | [Local reader and persistence](01-local-reader.md) | A usable local application with durable library/settings, restoration, and search |
| 2 | [Annotations and document integrity](02-annotations.md) | Actual page annotations, undo/redo, and fingerprinted sidecars |
| 3 | [Platform and release acceptance](04-release.md) | Native three-platform validation, packaging, and performance gates |

Stages are independently testable, not a promise that every PDF can be read with full fidelity. Current implementation status is maintained in [delivery status](STATUS.md). Completed and verified phases are committed locally as required by [AGENTS.md](../../AGENTS.md); remote pushes and publication still require separate authorization.

## Invariants

EPUB and Markdown reading are authorized in [work package 24](24-reflowable-reading.md).
Markdown live editing was requested with research first on October 16, 2026;
[technical design 14](../specs/14-markdown-editor-design.md) defines the source,
input, rendering and persistence contracts. [Work package 25](25-markdown-live-editing.md)
maps them to seven implementation phases with dependencies and acceptance gates.
On October 20, 2026 the user directed a complete rebuild on markdown-rs;
[specification 15](../specs/15-markdown-rs-parser.md) and
[work package 27](27-markdown-rs-rebuild.md) own that parser replacement.
Research, design and planning are complete; editor implementation is unstarted.

- Preserve the accepted compact layout and GPUI Kit components.
- Do not write to the original PDF while drawing annotations.
- Do not silently discard corrupted state or overwrite changed source/sidecar files.
- Keep file I/O and document work outside the UI thread; bound pending work.
- Keep unavailable functionality visibly unavailable rather than simulating success.
- Earlier font-substitution and raster-tail-latency risks remain release blockers. No engine replacement or budget relaxation has been approved.

## Next executable work packages

1. [05 — Annotation export](05-annotation-export.md): implement and validate a restricted standard-annotation exporter that leaves source page content unchanged.
2. [06 — Opening-window policies](06-window-policy.md): implement the currently preview-only window-size settings.
3. [07 — Detailed remaining backlog](07-remaining-work.md): concrete renderer, layout, localization, release, and recovery tasks with explicit dependencies/gates.

These work-package documents were written before the corresponding code changes. Earlier broad stages remain the roadmap; STATUS records actual acceptance.

1. [08 — Reading layouts and library refinement](08-reading-layout-and-library.md): user-requested density, tabs, categories, full thumbnails, and real reading layouts.

2. [09 — Pixel-accurate display](09-pixel-accurate-display.md): device-resolution rendering and true viewport tiles, with an engine feasibility gate and a reproducible resolution-cost probe. This is a proposal, not a shipped rendering policy.

3. [10 — Library presentation and categories](10-library-presentation.md): seven separately committed improvements to navigation, rows, covers, Open controls, and category memberships/colors.

4. [11 — Reader continuity](11-reader-continuity.md): bounded lookahead, retained pixels during replacement, stable sidebar/zoom caches, and scroll-anchor preservation; native verification is pending.

5. [14 — Reader tools and document details](14-reader-tools-and-details.md): filled favorites, an optional information/annotation sidebar, and interactive tool settings with a shared eight-color vocabulary.

6. [15 — Direct annotation editing](15-direct-annotation-editing.md): native numeric controls, text input at the clicked page position, and selection/editing/deletion of sidecar annotations.

7. [17 — Interface languages and release checks](17-language-and-updates.md): three persisted interface languages and bounded stable-release checks for the user-designated GitHub repository.

8. [19 — Automatic language detection](19-language-detection.md): detection above a divided list of explicit languages, and English as the catalog key and code default.

9. [21 — Manual annotation saving](21-manual-annotation-save.md): sidecars are written only when the user saves, with close/quit/tab/library guards for pending work.

10. [16 — Page-turn presentation](16-page-turn-presentation.md): one device region per viewport and two predicted pages ahead, replacing the per-cell arrival that made page turns assemble block by block. Proposal, implementation, and measurements; the retained display list and native visual check remain open.

11. [23 — File associations and Open With](23-file-associations.md): PDF, EPUB and Markdown viewer registration in every installer plus open-url delivery.

12. [22 — MuPDF migration](22-mupdf-migration.md): publish the AGPL source/notice path, replace the PDF adapter while preserving app boundaries, add clipped device-region rendering, then verify fidelity and performance on all release platforms.

13. [26 — Draggable tabs and split reading](26-split-reading.md): one horizontal
    split with independent reader panes and movable document tabs.

14. [27 — Markdown parser rebuild on markdown-rs](27-markdown-rs-rebuild.md):
    replace pulldown-cmark with one mdast parse that drives reading, live
    editing and the source view, with a 2 MiB whole-file parse ceiling.

15. [28 — Markdown source editor](28-markdown-source-editor.md): GPUI Kit's
    code editor with tree-sitter Markdown highlighting, with the reading view
    as the rendered preview, replacing the home-grown live-preview surface.

16. [29 — Markdown reading constructs](29-markdown-reading-constructs.md):
    front matter, TOC, rules, sup/sub, emoji, aligned tables, task checks,
    formulas, Mermaid and remote/SVG images in the reading surface.

17. [31 — Single Markdown TextView](31-markdown-text-view-unification.md):
    remove Breeze's Markdown HTML and block renderers, use one scrollable GPUI
    Kit TextView, and retain TOC/formula/Mermaid as Kit Markdown plugins.
