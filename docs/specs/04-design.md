# Compact UI Design

## Accepted direction

The user accepted the compact prototype's general layout on September 29, 2026. Preserve its content-first direction rather than the superseded promotional layout.

- No application branding block, welcome poster, decorative sidebar footer, or redundant document-information card.
- Document tabs occupy the native GPUI Kit TitleBar; do not stack a second title bar beneath OS chrome.
- Home, Open, Settings, and other global commands use icon buttons with accessibility labels and tooltips.
- Home owns every global page. Library, About, Shortcuts, and Settings share one compact sidebar and one content area.
- Keep necessary text on document tabs and navigation tabs. The Reading/Annotate switch is two
  icon-only tabs, `pointer` and `feather`, with accessible labels and shortcut tooltips.
- Use restrained separators, small radii, a 4-pixel spacing system, and no decorative glass/gradient effects.

## Layout and density

```text
Native title bar: window controls | Home | document tabs | divider | Plus
+---------------------------+---------------------------------------------------+
| Outline / Thumbnails tabs | Reading / Annotate + contextual tools              |
|                           +---------------------------------------------------+
| Embedded outline or       | Document viewport              | optional         |
| scrollable thumbnails         |                                | properties       |
|                           +---------------------------------------------------+
|                           | Page navigation | layout | fit mode | zoom        |
+---------------------------+---------------------------------------------------+
```

Current logical dimensions:

| Element | Size |
| --- | --- |
| Title bar | 34 px, with Kit-managed native controls |
| Reader toolbar | 34 px |
| Status bar | 32 px |
| Page margin | 12 px |
| Navigation panel | Default 208 px; resize range 192–360 px |
| Main reader split | Minimum 430 px |
| Root UI text / Kit base font | 13 px / 15 px |

Use Kit's resizable panels and centered, icon-only segmented Outline/Thumbnails tabs (`table-of-contents` / `images`) with accessible labels. The 34 px navigation header pins the navigation toggle to its left edge, centers the tabs between two equal-width slots, and keeps the Outline-only search and fold controls at its right edge. The navigation toggle leaves the reader toolbar while this panel is open and returns to the toolbar's left edge when it is collapsed. Remember the sidebar's session width when collapsed. Fit calculations follow the measured panel width, not a hard-coded value. Center thumbnails horizontally; constrain long outline labels to their available width. Existing saved widths below 192 px are raised to the new minimum without rejecting the saved session.

Let the Kit splitter draw the navigation boundary as a single 1 px line in the same color as the other chrome borders; the navigation panel must not add a second border. Center its 4 px drag indicator on that line, retaining the Kit hover/press/drag transitions and hit area.

Show the Outline tab only when the current document has outline entries. Otherwise, show Thumbnails automatically while retaining the user's navigation-view preference for documents with an outline. Keep known document outlines available during page loading. Thumbnails use a responsive grid of compact cards: one column at 192/208 px, two at 280 px, and three at 360 px, with a maximum card width of 144 px. Preserve page aspect ratios, page numbers, the current-page border, and empty slots in the final row. Virtualize rows and map them to page ranges for loading and navigation; retain the top visible page when the sidebar is resized.

In Outline view, the header's right edge contains title search when entries exist. Nested outlines also show an `ellipsis-vertical` dropdown with Expand All (`list-chevrons-up-down`) and Collapse All (`list-chevrons-down-up`); these actions do not navigate. A flat outline reserves no disclosure-icon column. In a nested outline, titles navigate and chevrons independently fold descendants. The active section uses the nearest resolved preceding destination, with deeper headings preferred on page ties, and promotes its highlight to a visible collapsed ancestor.

Title search opens a separate 34 px row below the unchanged 34 px header. It shares the document search row's bottom border, horizontal padding, control gap, and vertically centered Kit Small input/close button. The header supplies the top divider; both rows keep equal vertical breathing room around their controls. Match titles case-insensitively, retain matching ancestors, and reveal matches inside previously collapsed branches. Search uses temporary folding choices; clearing the query or closing search restores the original folds, and closing also restores the outline scroll position. Escape closes search after the input's native handling. Search and fold controls are absent from Thumbnails view; search state resets with the loaded source/fingerprint. Show an explicit empty result when no title matches.

The page itself retains the document's font and colors. UI density changes do not edit PDF content.

## Home and reader behavior

Home is the single global navigation surface. Its fixed-width sidebar keeps the
library filters and categories in a scrollable region and stacks three full-width
entries at the bottom edge in this order: Shortcuts (`keyboard`, Primary+K), About
(`info`, Primary+I), and Settings (`settings`, Primary+,). Each entry is a real
command, so its tooltip shows the bound shortcut, with Control replacing Command on
Windows and Linux. Exactly one of the four Home pages is visible at a time and the
active entry is highlighted. Selecting a library filter or category returns to the
library page, so filters stay usable from any page. The titlebar Home button selects
the library page; the titlebar Settings button selects the Settings page. Nothing
outside Home duplicates these pages.

Shortcuts, About, and Settings share one bounded reading column: at most 720 logical
pixels wide, centered once the window is wider, with a small inset before the scroll
clip so an active control border is not cut off. About is vertically centered as
well. Its logo, name, version, update row, and credits are center-aligned rather than
left-aligned; each credit stacks its muted label above its value so the two share a
center line. The author is shown as `Pone Ding<poneding@gmail.com>`.

About shows the bundled Breeze logo, the application name, the installed version,
the update check with its localized status, the author, and the public repository
address. The brand tile is decoded once from `assets/brand/breeze-icon.png` into a
bounded BGRA texture; it is never fetched over the network. An available release
offers Update now (or Restart now after installation), the release page, and the
checksum-verified platform package; manual and automatic checks share the same
state. The window-level update banner is suppressed while a non-library Home page
already shows that state.

Installed application identity uses each platform's own icon channel rather than a
second in-window logo: the Windows executable embeds `breeze.ico` as icon resource 1,
which GPUI loads for its window class and Explorer reads for the file or shortcut;
the macOS bundle declares `Breeze.icns`; and the Linux packages install `breeze.png`
while the window carries `app_id=breeze` and `StartupWMClass=breeze`, so Wayland and
X11 can group it with the launcher and resolve that icon. The 256 px Linux raster is
also the X11 `_NET_WM_ICON`, because X11 has no desktop-entry lookup. The macOS
rasters keep the tile at 900 of 1024 px so the Dock matches neighbouring app
icons; the Windows ICO and Linux raster fill their canvas because those platforms
render target-size icons without tile padding.

Shortcuts lists the registered bindings through `Kbd::binding_for_action` and
`Kbd::global_binding_for_action`, so the page cannot invent or drift from a real
binding. Rows whose action has no registered binding are omitted, and one muted line
states that custom shortcuts are not supported yet. Settings keeps a title and one
control per row; explanatory subtitles are not added for their own sake. The update
*policy* stays in Settings, now limited to Manual and Automatic, while the *check*
action and its result live in About. Version-8 state maps the retired "Never" policy
to Manual on read; older snapshots carrying it still validate.

Home provides compact list and cover-grid views with recent/favorite/category filters. Library entries refer to original files; do not silently import copies. New libraries are empty. Legacy sample entries remain ordinary removable entries to preserve reading state and annotations. Both views use real first-page thumbnails, loaded only for visible entries, and share the same document actions. Grid metadata is centered and action icons appear only on card hover. Empty results use a minimal Kit Empty with an icon and “暂无文档”, without descriptions or extra actions.

The reader has independent one/two-page and continuous-scrolling choices, defaulting to continuous single-page reading. Its status menu places Single (`file`) and Two pages (`columns-2`) above a separator, with Continuous (`gallery-vertical`) below it. The trigger shows an icon and 单页 / 双页 / 连续单页 / 连续双页. Continuous two-page reading virtualizes spreads and retains a lone final page for odd page counts. Outline and thumbnail navigation are virtualized across the document; raster requests cover visible ranges, not every page. Cancellable search and reading-order text selection/copy are implemented: dragging between two carets selects the run of reading order, each selected row is drawn as one highlight fill, and a paragraph break keeps its visual gap. Every displayed surface carries its page identity, including annotation gestures. State must never label an old rendered page as a newly requested page.

Fit Page, Fit Width, Actual Size, and Custom Ratio share one status dropdown that displays only the mode icon/label. A separate percentage between Zoom Out/In shows the calculated display scale, updating when the viewport, page geometry, or fit mode changes; clicking that percentage opens the preset levels. Actual Size and Custom Ratio at 100% remain distinct modes. Primary+0 selects Actual Size; modified-wheel events zoom without also scrolling the document. Percentage zoom is bounded to 25–500%, with presets at 25–200% in 25-point steps, 250–400% in 50-point steps, and 500% as the final 100-point step. Zoom buttons, keyboard zoom, discrete mouse-wheel steps, and the preset menu share this sequence: 167% goes to 175% or 150%, while 200% goes to 250% or 175%. Smooth trackpad zoom remains continuous within the same bounds and switches to Custom Ratio. Keyboard zoom does not consume Input editing keys.

The status bar's page position starts as compact `current / total` text. Clicking it replaces that text with an integer-only input initialized to the current page and a muted Enter icon inside the field's trailing edge. The submit control follows the title-bar tab Close density: an 18.5 px hit target with an XSmall icon, roughly 6 px after the text and 2 px before the input border. Enter or the icon validates the page against the document and returns to the text form. Invalid or out-of-range input stays editable with the existing status error. Primary+G opens the same input and selects its value.

PDF and reflowable status bars use the muted foreground for values and controls at rest. Hovering one control restores the normal foreground for that control only, including its icon and dropdown affordance; selected view toggles and the active page input remain normally legible.

View rotation is per document and view-only: Rotate Left / Rotate Right sit immediately left of the layout menu and advance the displayed orientation by one clockwise or counterclockwise quarter turn. Rotated pages keep their own `/Rotate` and are never rewritten in the source file; annotation geometry stays in unrotated PDF user space and is mapped through the combined rotation for display and gestures. Raster tiles and navigation thumbnails are rendered in the rotated space, so a quarter turn exchanges the displayed width and height while text selection remains valid. Page text, outlines, and annotation coordinates are unaffected.

Fullscreen reading is the rightmost status-bar control. It requests native window fullscreen and renders only the document: the title bar, navigation panel, document sidebar, reader toolbar, and status bar are absent, and the page area uses the entire window. The per-document layout, zoom, and rotation are preserved, and fit modes refit to the larger area. Escape leaves fullscreen when no text annotation is being edited; F11 toggles it in both directions. macOS's green traffic light is the separate window control: it enters native fullscreen in a new Space and keeps the Breeze title bar, whose document tabs remain reachable. The status-bar Fullscreen control is the only control that hides that row for immersive reading, and toggling it inside an existing native Space does not create or consume another Space. This is an immersive reader mode, not hidden document content: nothing is erased, rasterized, or replaced.

Layout and zoom persist per document independently of the reading-position switch. State version 5 remembers the mode and custom percentage per document and as defaults for new documents. Legacy 100% values migrate to Actual Size, matching their previous mode label; version-5 custom 100% remains Custom Ratio. Other explicit document layout/zoom choices survive migration, and missing new-document preferences default to continuous single-page / Fit Page.

The prototype raster is fixed at 144 DPI; zoom currently changes display size. Do not claim adaptive high-DPI rendering. Actual Size uses 72 document points to 96 logical pixels, not physical-centimeter calibration.

## Appearance

Use three GPUI Kit Select rows, as requested on November 12, 2026:

- Theme has exactly three options: Follow System (the default), Light, and Dark.
- Light Theme and Dark Theme are independent searchable selectors. Populate each from the registry's matching appearance: 12 light themes and 26 dark themes. Keep the default theme first, followed by case-insensitive name order; retain upstream theme names.
- Bundle the complete official GPUI Kit gallery from the pinned dependency's source; see [theme provenance](../../assets/themes/README.md). Core Kit initialization provides two defaults, and Breeze registers 36 additional definitions from compiled-in assets.
- Persist the mode and both registry names independently. Default the names to Default Light and Default Dark. Follow System subscribes to window appearance events and applies the saved name for that appearance; fixed Light/Dark modes ignore system changes.
- Confirming a theme choice saves its own appearance without changing the selected mode. An inactive appearance's theme can be configured without changing the current chrome.
- Apply the selected `ThemeConfig` through Kit. Preserve upstream colors/gradients, compact typography and control radii.
- The titlebar command and Primary+Shift+T cycle Follow System / Light / Dark and keep the settings selection synchronized.
- Arrow keys in the active appearance's theme selector preview the highlighted theme, including filtered search results. Confirmation commits it; Escape, an outside click, focus loss, leaving Settings, or a system-appearance change restores the committed theme. The trigger and row checkmark continue to show the committed name during preview.

PDF pages are not inverted, tinted, or rerendered by theme selection. Theme preference, library state, and restoration switches persist locally. Legacy states retain Follow System or explicit Light/Dark modes. A previously selected named theme migrates to its declared mode and corresponding theme field, leaving the other field at its default. Retired Breeze palette fields are accepted on read but omitted from new snapshots. The language dropdown applies English, Simplified Chinese, or Traditional Chinese to application chrome immediately and persists the choice; user names, paths, document content, and official theme names are preserved. Update checks use the user-designated `poneding/breeze` stable GitHub Releases source. Automatic is the default and checks once on every startup; Manual skips the automatic request. Explicit checks remain available in every policy. A newer release shows a full-width banner tinted with the theme's base blue and offers Update now: the application downloads the platform package over HTTPS, verifies its published SHA-256 checksum, and installs it on macOS and a running AppImage; on Windows it stages the matching setup package for the restart. That phase ends with a modal restart prompt. Package-manager `.deb` installs only reveal the downloaded file because installation needs root. The dialog is shown once per install, and restarting keeps the normal state-save and unsaved-work checks. See [work package 32](../plans/32-in-app-updates.md). Opening-window policies are implemented separately from page zoom and applied once for new/restored active documents.

## Annotation modes

All twelve requested annotation tools operate on the independent sidecar layer. Reading and Annotate are icon-only segmented tabs (`pointer` / `feather`); the same 34 px toolbar centers the annotation tool group and leaves that group empty in Reading. In Annotate, the leftmost tool is Select (`mouse-pointer-2`), followed by the eleven drawing tools. Existing sidecar annotations can be selected, moved, resized, restyled, edited, or deleted only while Select is active. Choosing a drawing tool clears the selection and permits only creation, including when a gesture starts over an existing annotation. Reading never selects an annotation element; its page pointer is reserved for text selection. The page shows a pointer (hand) cursor while Reading. The reader toolbar ends with Search and Favorite; the document-sidebar toggle stays at the toolbar's right edge only while the sidebar is closed. Search is available in every mode. The optional 256 px right sidebar starts closed and is independent of Reading/Annotate mode. It is a sibling of the reader content below the title bar, so its 34 px header aligns with the reader toolbar instead of starting below it. Its header uses separate Information and Annotations icon buttons with the same spacing on the left and pins the selected document-sidebar toggle to its right edge; the active header button is selected for the current view. While document search is open, its input and close action replace those two header buttons in the same row, and the toggle remains at the right edge.

Information shows the current document's name, format, page count, current page dimensions, categories, annotation count, and file/sidecar locations. Annotations lists the current document's sidecar items across all pages in page order, with an all-types/type filter and an optional current-page filter. Rows show type, color, page, and note text when present; clicking navigates to the page. Deletion affects the chosen sidecar item and supports undo/redo. The list is virtualized. Existing embedded PDF annotations are not imported into editable history. Document text search opens the same right sidebar automatically and shows its results below the toolbar; it never replaces the left Outline/Thumbnails navigation. Opening search records whether the right sidebar was already open. Closing search with its close button, Search command, or Escape restores that state, so a temporarily opened sidebar closes while an already open sidebar remains visible.

Annotation tools open Kit hover cards after a short pointer dwell. The pointer can enter the card and adjust its controls; leaving both trigger and card closes it after a short grace period. Keyboard activation opens a focusable Kit popover dismissed by Escape. Hovering alone never selects a different tool. Colors, line widths, and opacity are remembered independently for each annotation tool for the current application session. Line width uses a decimal Kit NumberInput (0.25–100 pt, 0.25 pt steps); opacity uses a continuous 0–100% Kit Slider. Annotation deletion uses the selection controls or annotation list; there is no eraser tool.

The Type text-annotation tool opens an empty native Input at the clicked page position after mouse release. Enter commits one annotation; Escape cancels. IME composition confirmation does not commit partial text. Text is displayed directly with the annotation's foreground and opacity, without a sticky-note background. Double-click an existing text annotation or use its selected Edit Text control to revise it. Unfinished input is retained and blocks navigation, closing, saving, and export until completed or cancelled. Existing PDF-copy export still discloses and emits standard sticky notes with exact Unicode contents.

Click sidecar annotations in Reading or Annotate mode to select them; selection needs no toolbar tool. A selection outline and nearby controls allow color, width, and opacity changes, text editing, and deletion. Delete/Backspace removes the selection outside native inputs. Non-text-markup annotations can be dragged within their page; text markup remains tied to its glyph geometry. A slider drag, line-width confirmation, text confirmation, or completed move forms one undoable edit. Source fingerprint, history revision, index, and the original item protect edits from stale or shifted targets. Changing another annotation, undo/redo, and document navigation invalidate old selections. Original PDF content is outside these hit targets.

Use the same eight fixed colors for category tags and annotation swatches: red `#EF4444`, orange `#F97316`, amber `#F59E0B`, green `#22C55E`, teal `#14B8A6`, blue `#3B82F6`, violet `#8B5CF6`, and pink `#EC4899`. These colors are independent of application appearance. Annotation opacity is exactly the displayed percentage; new text/area highlights default to 40% amber, while strokes and notes default to 100%. Existing stored annotations retain their color and opacity.

Show annotation load/save/conflict state and recovery controls in the Annotations sidebar. Undo, redo, and Save live in the reader toolbar. Export remains available through its keyboard shortcut and reports through the reader status. Never imply successful file changes.

## Tooltips, accessibility, and shortcuts

Use Kit's native `Tooltip`, `Tooltip::action`, and `Button::tooltip_with_action`. Shortcut labels come from actual Action bindings. Icon-only controls require accessible names, meaningful tooltips, and keyboard focus.

`Primary` means Command on macOS and Control on Windows/Linux:

| Command | Shortcut |
| --- | --- |
| Open / Settings | Primary+O / Primary+, |
| Home | Primary+Shift+H |
| Close current document tab | Primary+W |
| Next / previous tab | Ctrl+Tab / Ctrl+Shift+Tab |
| Toggle navigation panel | Primary+B |
| Focus page input / submit | Primary+G, then Enter |
| Previous / next page | PageUp / PageDown |
| Reading / Annotate | Primary+1 / 2 |
| Outline / Thumbnails | Primary+Shift+O / Primary+Shift+M |
| Favorite | Primary+D |
| Zoom in / out | Primary++ (also Primary+=) / Primary+-; Primary+wheel over the document |
| Actual size / fit page / fit width | Primary+0 / 9 / 8 |
| Cycle theme | Primary+Shift+T |
| Export annotated PDF copy | Primary+Shift+E |

Do not occupy macOS Command+H with Home. Page and zoom bindings exclude the Input context. Mode shortcuts switch UI modes. Primary+F opens search; Primary+C copies the selected glyph text; Primary+S saves annotations; Primary+Shift+S chooses a new sidecar destination; Primary+Z / Primary+Shift+Z undo/redo annotations outside Input. Primary+Shift+E exports annotations to a new PDF. The source PDF is never overwritten by these commands.

## Required native checks

In addition to component tests, inspect titlebar dragging/double-click/window controls, narrow-window reachability, long tab labels, theme changes, tooltip placement, IME, and keyboard navigation. Windows and Linux require their own native validation. Never record unavailable or interrupted checks as passed.

## September 30 refinement

Use Kit Small controls instead of XSmall: the default 15 px rem gives global icon buttons a 22.5 px hit box. Keep the title bar, toolbar, navigation header, and status bar heights unchanged. Left alignment must be applied to a full-width child row inside Kit Button; outer `justify_start` alone does not override the component's centered content container.

Document tabs have one four-corner rounded surface, a theme-background active fill with a small shadow, and no inter-tab separators. Inactive tabs receive the same shadow on hover, including over their Close overlay. Home and the tab group's trailing divider/Plus control retain their control widths; Kit's Windows/Linux window controls occupy their own sibling region. Each tab fits its filename, icon, and normal padding up to 228 logical pixels; short names do not stretch to the maximum. Tabs shrink from their preferred widths as more documents open or the window narrows. At the 40 px minimum, excess tabs scroll within that bounded region. Preserve 4 px of leading space and 6 px of trailing space inside the tab scroller so edge shadows remain visible. A single 1 × 14 px divider and Plus button follow the visible tab region, including when it is empty. Plus opens the document picker, uses muted foreground at rest and ordinary button foreground/background on hover, and is never part of the scrolling content. The old right-side Open button is removed.

Home, a tab, and Plus are ordinary client controls on every platform. The empty width after Plus is the window-drag surface, with 24 logical pixels kept available so a full tab strip still leaves somewhere to move the window. Windows maps a hit test over a drag surface to its native caption, and that caption consumes the press; the title-bar controls therefore block the caption hit test instead of sitting under it. macOS and Linux ignore the window-control area and move the window through `start_window_move` from the same surface, which also keeps double-click zoom and the Linux window menu there.

Each tab's icon/title content has equal 0.5 rem left and right insets (7.5 logical pixels at the current 15 px rem). Preferred widths include both sides, keeping the right edge of short titles as comfortably inset as the left document icon. Close uses a separate 2 px right inset; its overlay does not inherit the title's larger inset.

Close is an inset, hover-only overlay rather than a reserved layout slot. Text uses the full available width and does not reflow on hover; a 12 px transparent-to-surface gradient fades it into the solid area around the 18.5 px Close button. Close retains independent feedback and never activates its document. The parent tab keeps its hover surface over the overlay. Primary+W remains available without hovering.

Named library categories are user-owned. A fresh library has only the Unassigned filter, not preset named categories. The category group uses `tags`; each category uses `tag` with one of eight persistent colors (red, orange, amber, green, teal, blue, violet, pink). Create/rename Kit Popovers allow choosing the name and color without reflowing the sidebar. The entire category row is one interactive surface. Rename/delete icon buttons occupy that same row and have independent hover/click feedback. They appear on hover and remain visible while their editor is open. Assignment menus independently check multiple categories; deleting one preserves other memberships.

## October 15 library actions

Library rows and covers keep one action set: favorite and remove, plus a folder-open action that reveals a file-backed document in the platform file manager — “在访达中显示” on macOS, “在文件资源管理器中显示” on Windows — and stays absent for the bundled in-binary sample. Reveal never opens, moves, or edits the document; a missing file or failed launcher is reported instead of silently doing nothing. The document row itself remains the only Open control, so no separate “阅读文档” action is shown.

## October 16 split reading

Dragging a document tab into the left or right half of the reader creates one
horizontal split, provided another document remains open. A workspace has at
most two panes. Both tab groups stay in the native title bar; dragging between
them moves a document, and dragging onto a tab places it before that tab. Each
pane owns independent navigation and document sidebars, content, toolbar,
status, reading position, zoom, search, and keyboard focus. An empty tab group
returns the remaining documents to one pane. The middle divider resizes the
panes; narrow content areas retain horizontal scrolling for their controls.
Split placement and tab order are session state; reopening restores the existing
persisted documents in one group.

The right pane's tab group is as wide as that pane and starts on the panes'
divider, which it carries as a 1 px leading border, so the first tab sits the
documented 4 px inside the divider. Splitting the leftover title-bar width
between the groups instead put the first tab tens of pixels to the right of the
divider, because the title bar starts after the traffic lights and Home. The
group follows the divider while the user drags it. The title-bar content row
ends at the window's trailing chrome — Kit's window controls on Windows and
Linux, nothing on macOS — and that measured distance is added back to the pane
width to reach the window's right edge. The left-hand group takes the remaining
width, which cannot fall below its pane, and the header's trailing space sits on
the right-hand group rather than on the row so the row's own bounds end at that
chrome.

## October 26 Markdown widths and content insets

Markdown reading and source editing share a 760 logical-pixel standard measure
and the status bar's full-width toggle. The editor must reflow at the chosen
measure without moving the toggle or other reader chrome. Both surfaces reserve
16 logical pixels beside the content for Kit's overlay scrollbar and a draggable
scrollbar at the content panel's outer edge. Reading content also keeps 48
logical pixels above its first block and below its last block. Those end insets
are scrollable content, not viewport padding: the viewport keeps its full height
and text may touch the top or bottom edge during scrolling. Text must never
paint beneath either scrollbar.

Switching between reading and editing preserves the visible source position.
The reader's top visible block determines the editor reveal target, while the
editor's top visible source line becomes the preview's restore target. The
source editor must not retain Kit's default half-viewport of empty trailing
scroll range beyond the last line.

## October 26 Tab and content context menus

Right-clicking a document tab opens an icon-and-text menu for the tab under the
pointer. File-backed documents expose the platform reveal command; the bundled
in-binary sample keeps that row disabled. Close acts on the clicked tab even
when it is not active and retains the existing dirty-annotation and unsaved
Markdown guards.

Right-clicking the document content exposes the document-wide operations also
available in the status bar. PDF content provides page focus, page rotation,
single/two-page and continuous layout choices, zoom steps, fit modes, discrete
zoom percentages, and fullscreen reading. EPUB and Markdown content provides
their spread or reading-width toggle, text-size steps, and fullscreen reading.
The menus use Kit checks and shortcuts, and call the same state mutations as the
visible controls so the two entry points cannot diverge.

The content menu also owns a `Show status bar` preference. Its icon is
`panel-bottom`, and a native check appears at the menu item's trailing edge while
the status bar is visible. The square icon previously used as a checkbox is not
part of this control. The preference defaults to on, remains available when the
bar is hidden, and is saved with the rest of the workspace preferences. Turning
it off removes the 32 px status bar and lets the document viewport consume that
space; turning it on restores the bar. The preference applies to PDF, EPUB, and
Markdown readers and is shared by both panes in split reading.
