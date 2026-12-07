# Changelog

Every change to Navree is listed here, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and Navree follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Every crate and
every `@navree/*` package carries the same version.

## [Unreleased]

### Added

- Application shell frame options (`navree-ui`, `navree-workspace`), each leaving apps that do
  not call it unchanged:
  - `Shell::head` and `AppShell::head` draw a custom title node in the sidebar head in place of
    the brand row, with the collapse toggle (`arrow-left-from-line` by default, flipped
    horizontally when folded and configurable via `Shell::fold_icon`) at its end when `Collapse`
    allows folding; on wide screens the top bar drops its own toggle and divider and is omitted
    on pages with no crumbs, top-bar content or top-bar actions. `WorkspaceSwitcher::heading`
    (`SwitcherVariant::Heading`, `navree-workspace`) draws the current workspace's name as that
    16 px bold head title, opening the switch menu on click when the user has more than one
    workspace and rendering plain text with one.
  - `Button::field` (for `Command::trigger(..).field()`, `navree-ui`) renders the command
    palette trigger as a compact (`--field-sm`) bordered search field in secondary text ink
    (`--fg-2`) with the shortcut split into separate keys joined by `+` (`Ctrl` `+` `K`).
  - `NavGroup::ruled` draws a dotted rule above an unlabelled group's items (labelled groups
    keep their label and rule), `NavGroup::foot` pins groups in order to the sidebar's foot above
    the person row under a dotted rule, `NavItem::flyout` adds a trailing `›` chevron while
    keeping the link, and `UserMenu::sign_out` adds a power icon button named `"Sign out"` at the
    end of the person row that posts with the CSRF token.
  - `AppPage::header_end` places nodes at the end of the page header's title row after its
    actions; in a shell with a head, top bars with breadcrumbs are borderless with a crumb-sized
    chevron separator, and a bar with nothing in it is drawn on phones only (for the fold button); and
    `components::Bell` draws a 32 px square soft-accent bell button with an 8 px warning unread
    dot, an unread-count accessible name and a popover.
  - `Roles::nav_icon` (`--nav-icon`, `navree-ui`) colours sidebar item icons independently of
    `nav-fg`, falling back to `nav-fg` / `currentColor` when unset, checked at 3:1 against the
    sidebar surface (`ink-1`) and hover (`ink-2`), and reset inside `[data-inverse]`.
- `#[form(type_past_max)]` on a text field or a textarea (`navree-ui`, `FormField::type_past_max`):
  the browser lets typing run past the length rule's most (no `maxlength`), so a person sees all
  they typed and the field's error says why. The server holds the post to the rule as before.
  For a most that is a warning, such as a sender name that phones cut short.
- The parts of a record page (`navree-ui`), each drawn from the theme with no stylesheet of
  the app's own:
  - `Steps` (with `Step::caption`, `done`, `current`, `number` and `href`): the journey a
    record has made, marks joined by lines and a node at the end, drawn inside a record header
    by `AppPage::steps`. `SelectMenu`: a label and a select-looking box opening a menu of
    `MenuItem::post` changes, or disabled with a lock.
  - `Presence` and `RecordPager` at the end of the top bar (`AppPage::presence`,
    `AppPage::pager`), thin lines between them; the pager's keys follow its links through the
    keys module, while the focus is not in a field.
  - `Pips`, `Callout`, `Radial` (an inline SVG ring at four sizes), `Checks` and `CheckRow`,
    `ItemList` and `TagChips` (whose add chip opens a form in a `<details>`, with no script).
  - `Avatar::ring`, `badge`, `href` and `online`; `Meta::add`, `Meta::person`, `Meta::copy` and
    `Meta::hidden`; `Card::count`; `Text::masked`; and `Button::post`, which makes any button
    post through the page's one post form (`form="ui-post"`).
  - `FormView::prefix_select(field, select_field)`, a money field's currency picked inside its
    box (what is wrong with the currency is shown under the box, and its select names that
    message), and `FormView::option_flags(field, flag)`, a flag before each choice.
  - The header and top bar parts are in a `record-parts` sheet and the side column's in a
    `side-parts` sheet, each linked only by a page that draws one.
- Theme parameters for those parts and for tabs, each with a default that draws what was drawn
  before, carried by the short form, stored JSON and Rust export: `RecordRoles`
  (`Roles::record`) and `TabRoles` (`Roles::tabs`), whose tab text is measured at 4.5:1 and
  counts at 3:1; `RecordSizes` (`Sizes::record`) and `TabSizes` (`Sizes::tabs`);
  `Corners::tab_count` and `tag`; and the type steps `tab`, `tab_current`, `tab_count`,
  `record_meta`, `step`, `step_caption`, `callout_title` and `radial`. The open tab's count
  can now be drawn solid and the others quiet. The heaviest page's styles budget grows from 26
  to 27 KB gzip (measured at 26,794 bytes) as the tabs read the theme.
- `Roles::link` (`--link`) and forty-seven grouped part colour roles (`navree-ui`), built with
  `ButtonRoles`, `FieldRoles`, `TableRoles`, `ShellRoles`, `FeedbackRoles` and `ChipRoles` and
  attached via `Roles::buttons`, `fields`, `tables`, `shell`, `feedback` and `chips`. Each role
  is given in light and dark, written to the theme's stylesheet only when set, carried by the
  short form (`-p`), stored JSON and Rust export, and measured only in the pairs where it is
  drawn (4.5:1 for text, 3:1 for icons, error borders and disabled text, none for decorative
  lines). Setting any disabled field role also writes `--field-disabled-opacity: 1`, and buttons
  gain `:active` rules falling back to their hover colours so a theme that sets none draws as
  before.
- `Tones`, `Hue` (`Blue`, `Cyan`, `Green`, `Yellow`, `Orange`, `Red`, `Pink`, `Purple`, `Gray`)
  and `ToneColours` (`fill`, `ink`, `dot`, `text`), carried by `Roles::tones` (`navree-ui`). A
  theme can set any hue's pill, dot and text colours and redirect `info`, `success`, `warning`,
  `danger` or `neutral` to a hue, measured in both palettes (`ink` on `fill` 4.5:1, `text` on
  page and card 4.5:1, `dot` on page and card 3:1), and carried by the short form (`-o`), stored
  JSON, Rust export and stylesheet (`--tone-*`). Seven new colour names (`blue`, `green`,
  `yellow`, `red`, `pink`, `purple` and `gray`) join the stylesheet for badges, dots, toned text,
  timelines and solid avatars, bringing the shipped tone names to sixteen.
- `TestResponse::links` and `TestResponse::forms` (`navree-testing`) scan well-formed HTML
  responses without adding a dependency, returning `Link { href, text }` for every `<a href>`
  (nested tags dropped, whitespace collapsed) and `Form { method, action, fields }` for every
  `<form>` (upper-case method defaulting to `GET`, action as written, and `(name, value)` pairs
  for named inputs excluding unchecked checkboxes and radios, selects' selected or first option,
  textareas and named submit buttons), skipping comments, `<script>` and `<style>` bodies and
  decoding HTML character references.
- `Crawl`, `CrawlReport` and `CrawledPage` (`navree-testing`, started from `TestApp::crawl`,
  `TestClient::crawl` or `Crawl::new`) walk every same-origin link and redirect reachable from a
  starting path with `GET` requests (keeping the client's cookies and `acting_as` user, stripping
  fragments, ignoring non-HTTP schemes and off-site hosts, capping the walk with `max_pages` and
  skipping prefixes with `skip`, never submitting forms) and panic with `CrawlReport::assert_ok`
  listing every page that answered neither 2xx nor 3xx.
- A theme's `Shape` can now set every remaining length, corner, type step, shadow and discrete
  style choice the toolkit's stylesheets draw, each typed, bounded and defaulting to what 1.8.1
  already draws, and each carried by the short form, stored JSON and Rust export:
  - **Sizes**: `SidebarSizes::rail_width` (`--sidebar-w-icon`, overriding the token layer's
    fixed rail width when set), `count_height`, `rule_dot` and `rule_gap`;
    `FieldSizes::label_gap`, `textarea_min_height` and `touch_height` (read inside the phone
    media query); `TopbarSizes::phone_height` (`--topbar-h-phone`);
    `CardSizes::record_padding_y` and `record_padding_x`; `EmptySizes` (`Sizes::empty`:
    `padding_y`, `padding_x`, `media`); `ChipSizes` (`Sizes::chips`: `height`, `padding_start`,
    `padding_end`, `gap`); and `Sizes::focus_ring_gap`, `focus_ring_width`, `focus_halo`,
    `stack_gap` and `stack_inner_gap`.
  - **Corners**: `Corners::toast` (`--radius-toast`), `chip` (`--radius-chip`), `count`
    (`--radius-count`) and `empty_media` (`--radius-empty-media`).
  - **Type steps**: 13 new steps on `TypeScale` — `record_title`, `toned`, `required`,
    `placeholder`, `nav_current`, `sidebar_count`, `chip`, `chip_count`, `inline_link`,
    `toast_action`, `detail_key`, `detail_value` and `touch_input`.
  - **Shadows**: `Shadows` (`Shape::shadows`: `raised`, `floating`, `card`) and `Shadow` (up to
    two typed layers with bounded pixel offsets, blur, spread and light/dark `Rgb` plus 0–100
    alpha), writing `--shadow-raised`, `--shadow-floating` and `--shadow-card` over what
    `Elevation::Soft` writes.
  - **Looks**: `Looks` (`Shape::looks`) with ten `#[non_exhaustive]` enums whose first variant
    matches today's look (`ButtonFocusLook`, `FieldFocusLook`, `CardLook`, `ToastLook`,
    `ToastActionLook`, `EmptyLook`, `GroupLabelLook`, `SidebarCountLook`, `NavCurrentLook`,
    `FactLabelLook`), emitting CSS custom properties only when set to a non-default choice.
- Record page headers and shell group helpers (`navree-ui`):
  - `AppPage::record` frames the page header as a card (`data-variant="record"`) on `--card`
    (with `--ink-1` behind), bordered with `--record-line` (`--line` behind), rounded in the card
    corner, padded by `--record-py` and `--record-px` and drawing its title in
    `--text-record-title-*` (falling back to the page title step). The title and the badges
    beside it are one row (`data-slot="page-title-row"`). At the shell's wide breakpoint the
    header is a grid: the actions keep one row at the end of the title row, centred on it, and
    the subtitle, the meta and the steps run the full width under both; pages without
    `record()` render unchanged.
  - `AppPage::leading` places a node (such as an avatar or mark) before the title inside the
    heading (`data-slot="page-leading"`), vertically centred on the title's first line; in a
    record header at the wide breakpoint it stands at the top of the title row and the lines
    under it.
  - `AppPage::meta` renders a `<ul data-slot="meta">` row of `Meta` items under the title (after
    any subtitle) as valid HTML rather than nested inside the subtitle's `<p>`.
  - `Shell::groups` adds multiple `NavGroup`s from any iterator.
- `KeyValues::stacked(cols)` (`navree-ui`) lays out a key-and-value list as a grid of 1 to 4
  equal columns from 768 px up (clamped to `1..=4`, collapsing to one column on phones), stacking
  each key above its value with `--kv-stack-gap`, `--kv-stack-inner`, `--text-detail-key-*`
  (caption fallback) and `--text-detail-value-*` (14 px / 20 px / 500 fallback), start-aligned
  with `overflow-wrap: anywhere`.
- `FilterChips` and `FilterChip` (`navree-ui`): a `<nav data-slot="filter-chips">` bar of filter
  links (`<a data-slot="filter-chip">`) with optional tone dots, tabular counts,
  `aria-current="true"` on the active chip and a non-link total chip at the end. Its styles live
  in `styles/extra/filter-chips.css`, linked only on pages that draw filter chips, reading
  `--chip*`, `--radius-chip` and the `chip` / `chip_count` type steps with pill defaults.
- `ToggleButton::post` (`navree-ui`) draws a toggle that posts on its own (star, pin, follow): a
  ghost `<button data-toggle aria-pressed>` that posts through the page's one post form
  (`form="ui-post"`, `formaction`), so it works with JavaScript off, never nests a form and
  carries the page's CSRF token, with `.label`, `.aria_label`, `.icon`, `.size` and `.disabled`.
- `Grid::align` (`navree-ui`) aligns grid items across their row using `Align`, matching
  `Stack::align` and `Row::align`.
- Two-line table cells (`navree-ui`): `TableCell::lines(main, sub)` for `Table`, `CellLines` and
  `CellWriter::lines(main, sub)` for `DataTable` and `DescribedCell::lines(main, sub)` for
  `DescribedTable`, rendering `data-slot="cell-lines"` with `cell-main` over `cell-sub` in
  `--fg-2` and the caption step, both truncating with an ellipsis inside `nowrap` data-table cells.
- `Button::inline` (`navree-ui`) draws a `ButtonVariant::Link` link without a control box
  (`height: auto; padding: 0; border: 0`), start-aligned, reading `--text-inline-link-*` with
  button values behind.
- A record's activity stream (`navree-ui`):
  - `ActivityStream::new(label)` draws an `<ol data-slot="activity-stream">` with `.divider`,
    `.card`, `.system` and `.more(button)` (a full-width button for older entries).
  - `ActivityCard::new(actor, verb)` is an `<article>` with a round kind mark (`.icon`, `.tone`),
    a head (`.tag`, `.time`, `.datetime`, `.pinned`, `.menu`) and, each only when given and in
    this order, `.title`, `.meta`, `.call(outcome, extra)`, `.body`, `.quote(text, meta)`,
    `.recording`, `.change(from, to)`, `.files` and `.foot(start, actions)`, with `.compact()`,
    `.label` and `.id`.
  - `SystemRow::new(icon, text, time)` is a quiet row for what the system did.
  - `Separator::labelled(label)` with `.meta(text)` is a line with a label first, named by both
    (`role="separator"`); plain separators are unchanged.
  - `FileRows::new(label)` with `.file(name, size, href, download_label)` lists files as rows,
    each a link with an icon for its type and an icon-only download button.
  - These share the `activity-cards` sheet and ship no script.
- `Recording::new(src, duration, play_label)` (`navree-ui`) plays a recording in place: a
  `<audio preload="none">` with a play button, a track and the time, driven by the new
  `activity` module, one recording at a time. With no script the browser's `<audio controls>`
  shows instead. The page policy refuses audio until the app allows its origin in
  `ui.policy.allow.app.media_src` (`'self'` for its own).
- `Composer` and `ComposerKind` (`navree-ui`): a framed card with a row of kinds to add (links,
  the current one with `aria-current`, a locked one with a lock and `aria-disabled`) and `.end`,
  over the open kind's form. `FormView::composer(ComposerFoot)` draws a form in its look: text
  boxes first and borderless, the other fields in a row, then a foot with `.attach`, `.mention`
  (puts an `@` at the caret), `.pin(field, label)` (the form's switch as a pin toggle button that
  posts as the switch does), `.hint(keys, text)` and a small submit button. The `activity` module
  sends the form on Ctrl+Enter or Cmd+Enter. A form without `.composer` is unchanged.
- `FilterChip::check` (`navree-ui`) draws a check before the label of the active chip
  (`--chip-check`).
- Theme parameters for these parts (`navree-ui`), each written only when set, carried by the
  short form, stored JSON and Rust export, bounded, and measured where drawn:
  - `ActivityRoles` (`Roles::activity`: card, line, actor, text, meta, time, inset, track, track
    fill, files line, file hover, play fill and icon, divider line and text) and
    `ComposerRoles` (`Roles::composer`: fill, line, kind text and icon, current mark and text,
    locked text), and `ChipRoles::check`.
  - `ActivitySizes` (`Sizes::activity`) and `ComposerSizes` (`Sizes::composer`).
  - Corners `activity`, `activity_inset` and `composer`.
  - Type steps `activity`, `activity_title`, `activity_meta`, `activity_time`, `divider` and
    `composer_kind`.
  - A theme that sets none writes what it wrote before.
- `Badge::size` (`navree-ui`): `Size::Sm` draws the compact badge, `Size::Md` the badge as it is
  drawn today (it writes nothing), and `Size::Lg` a large pill for a record's title: 24 px high,
  12 px text on a 16 px line, in the looks sheet. A theme sets the large step with
  `Sizes::badge_height_lg`, `badge_padding_x_lg`, `badge_padding_start_lg` and `badge_gap_lg`
  (`--badge-h-lg`, `--badge-px-lg`, `--badge-ps-lg` and `--badge-gap-lg`) and its text with the
  type step `TypeScale::badge_lg`, all carried by the short form, stored JSON and Rust export.
- `theme::fields()` (`navree-ui`) lists every field of a stored theme as a `ThemeField` (its
  group, key, path, kind and the sentence `Theme::from_json` gives when its value is wrong),
  built from the tables the stored theme is written and read by.
- `Meta::attr`, `Crumb` (given to `AppPage::crumbs` and `Breadcrumb::crumb`), `Tab::attr`,
  `Tab::panel_attr`, `RecordPager::position_attr` and `RecordPager::attr` (`navree-ui`): an
  attribute on the part's own element, so an app can mark every part it hands a page as a value.
  A part given none is drawn byte for byte as before.
- `Text::step(TextStep)` (`navree-ui`) sets a text in a step of the theme's type scale (`Body`,
  `Label`, `Small`, `Caption`, `CardTitle`, `ItemTitle` or `ItemDescription`), keeping its look's
  colour; it is in the looks sheet.
- `Stack::padding(top, x, bottom)` (`navree-ui`) pads a stack on the steps of its gap, in the
  looks sheet.
- `ItemList::row_min_height(units)` (`navree-ui`) gives one list's rows their own least height,
  counted without their padding and hairline.
- Theme fields for looks the toolkit drew one way only (`navree-ui`), each with a default that
  draws what was drawn before, carried by the short form, stored JSON and Rust export: the type
  steps `avatar`, `avatar_xs`, `avatar_sm`, `avatar_lg`, `alert_title`, `strong`, `button_sm`,
  `callout_body` and `tag`; `Corners::record`, the record header's corner, which its strip of
  steps follows; and `Sizes::avatar_xs` and `Sizes::alert_gap`.
- Colour roles `FeedbackRoles::alert_fill`, `alert_line` and `alert_title_text`,
  `ChipRoles::current_text`, `RecordRoles::callout_line` and `radial_text`, and `TextRoles::strong`
  (`Roles::text`), each measured only where it is drawn.
- `Shadow::inset_layer`, `Shadow::dark_geometry` and `Shadow::dark_inset_geometry` (`navree-ui`):
  a shadow layer drawn inside the part's edge, and a geometry of its own for dark mode, picked by
  `light-dark()` as a colour is. A shadow with neither writes the short form and the CSS it wrote
  before.

### Changed

- `Roles::nav_text` and `Roles::nav_text_current` (`navree-ui`) are now measured only in the
  sidebar pairs where navigation text is drawn (sidebar surface, hover and current item) rather
  than across every pair their underlying tokens take part in.
- `Theme::from_json` (`navree-ui`) now reads a stored theme of up to 64 KiB, up from 32 KiB: a
  theme that sets every value, the new ones included, writes about 33 KiB.

### Fixed

- `CellLines` as a component (`navree-ui`), in a cell built by hand in a plain `Table`, now links
  the stylesheet that stacks its two lines. Before, the two lines ran together on one line
  unless something else on the page linked it.
- `Roles::inverse` (`Inverse::text` and `Inverse::muted`, `navree-ui`) now resets
  `--nav-fg-current` and `--nav-fg` inside `[data-inverse]`, so themes with a dark current
  navigation link in light mode are no longer refused when an inverse surface is set.
- A plain `Table` (`navree-ui`) now reads `--table-head`, `--table-head-fg`, `--table-head-h`
  and `--table-row-h` (with `2.5rem` behind the heights and `height: auto` kept on state rows),
  and a hovered cell link reads `var(--link,var(--fg))`.
- A sized link button (`ButtonVariant::Link` with a `Size`, `navree-ui`) now keeps
  `padding-inline: 0`.
- Valid custom themes whose short form exceeded 1,024 bytes no longer receive a 404 from the
  theme stylesheet route.
- A record's tag chip (`navree-ui`) now sits on the middle of its line (`vertical-align:
  middle`), so a list of tag chips is no taller than its chips.
- What is wrong with a select drawn inside another field's box (`#[form(addon)]`,
  `navree-ui`) is now shown under the box, with its own id, and the select is marked
  `aria-invalid` and names that message with `aria-describedby`. It was dropped before.

## [1.8.1] - 2026-12-05

### Added

- `RequestId::as_arc_str` (`navree-contracts`) borrows the shared `Arc<str>` inside a request
  identifier so middleware and telemetry layers can hold it across tasks without copying its
  string.
- `AppContext::try_get_ready` (`navree-kernel`) returns an already-built singleton synchronously
  when its `OnceCell` is initialized, and `None` when the provider is absent, ambiguous or not
  yet built, so extractors on hot paths skip the async resolution path once a service is warm.

### Changed

- The HTTP pipeline, rate limiter, database pool, unit of work, ORM row decoder and `CurrentUser`
  lookup allocate less and take fewer locks per request:
  - `Pool` parks clean connections in an eight-shard queue before falling back to the underlying
    SQLx pool, runs pool and transaction operations without boxing each query closure, and returns
    clean top-level transaction connections to the pool on commit or rollback;
  - `UnitOfWork` tracks idle and query-observation state with atomics so requests that run no
    query or need no rollback skip mutex work at the end of a request, and shares the request's
    `Arc<str>` identifier without allocating a `String`;
  - `DriverRow` resolves column names and indices directly from the backend row without allocating
    a `Vec<&str>` per column read or a `Vec<String>` per decoded `Record`, and `navree-orm` hands
    owned SQL statements and parameter vectors to `navree-db` without cloning them;
  - `KeyedRateLimiter` and `MemoryRateLimitStore` update per-key GCRA arrival times with
    compare-and-exchange atomics under shared shard read locks, `Pipeline` consolidates
    per-request frame state into one `Arc` and allocates `RequestScope` lazily on `Scoped<T>`
    extraction, `AppContext::try_get` precomputes ambiguous keys at boot so absent optional
    providers return in one map lookup without formatting an error, and `AuthService::find_user`
    reuses a pre-rendered primary-key query when no `ModelHook<User>` or scoped connection is
    active.
- Lockfiles: `pin-project-lite` `0.2.19` in the workspace and fuzzing lockfiles (replacing yanked
  `0.2.18`), and updated overrides in the `packages/js` development lockfile for `node-forge`
  `1.4.4`, `minimatch` `11.0.8`, `tar` `8.0.2`, `terser` `5.51.3` and `ws` `8.23.0`.

## [1.8.0] - 2026-12-01

### Added

- A theme of your own can say more than its spec: a `Shape`, given with `Theme::with_shape` and
  read back with `Theme::shape`. `ThemeSpec` is built field by field by apps and by the Rust
  export, so it can't gain a field in a minor release; a shape is a value of its own that the
  theme carries beside its spec, and every value a theme can say beyond its spec is part of it.
  Its first part is `Corners`: a corner of its own for each kind of part, `Corner::Px(n)` from 0
  to 32 or `Corner::Pill`, for buttons, badges, toggles (with segmented tabs and the switch),
  avatars, fields, the rows of the sidebar and of menus, cards, panels and popups. Each is a
  custom property (`--radius-button` to `--radius-overlay`) that the stylesheet reads with the
  spec's corner behind it, so a part a shape doesn't set keeps `--radius` or `--radius-lg`, and
  a checkbox always does. `with_shape` refuses a value out of range, naming it, and a built-in
  theme, which ships as it is. The theme's stylesheet writes what the shape sets, its short form
  gains a segment for it, the stored theme a `shape` object and the Rust export a
  `.with_shape(..)` call; a part of the page drawn in another theme, such as a card of the theme
  menu, is drawn without it. A theme with the default shape, and every built-in theme, is
  written as before: the same stylesheet, short form, key, stored theme and Rust, held by a
  test. `Theme::with_shape` and `Theme::shape` are new inherent methods: an app whose own
  extension trait gives `Theme` a method of either name calls it through the trait
  (`MyExt::shape(&theme)`).
- A theme of your own can give colours of their own to things one token paints today:
  `Roles`, given with `Theme::with_roles` and read back with `Theme::roles`, each in light and
  in dark. `card` paints cards, stats, tables, dialogs, popovers and menus and `field` paints
  inputs, selects and checkboxes, so they can be white while the sidebar and a table's header
  keep `ink-1`; `ghost_text`, `shell_muted`, `segment_track`, `segment_on` and `selected_row`
  paint a ghost button's text, the sidebar's quieter text, segmented tabs and a selected row.
  Each is a custom property (`--card`, `--field`, `--ghost-fg`, `--shell-muted`,
  `--segment-track`, `--segment-on`, `--row-selected`) that the stylesheet reads with its token
  behind it. A part marked `data-inverse` is the inverse surface: the stylesheet flips its
  colour scheme, so it is drawn on the theme's other palette and any component in it reads,
  and `Roles::inverse` with `Inverse` sets its surface, raised panels, lines, text and muted
  text to colours of its own. `with_roles` measures every text pair a role's token draws again
  with the role in its place, beside each other role that can sit with it, and the inverse
  surface as a palette of its own, in light and in dark, and refuses one that falls short of
  WCAG AA, naming the role, the pair and its ratio. The short form, stored theme and Rust
  export carry the roles; a theme without them, and every built-in theme, is written and drawn
  as before. `Theme::with_roles` and `Theme::roles` are new inherent methods: an app whose own
  extension trait gives `Theme` a method of either name calls it through the trait.
- A page has a display face beside its text face: `AppFont::as_face(Face::Display)` makes a
  font of the app's own the face of headings to `h3`, the page title and the brand, whose
  rules now read `--font-display` and, with no display face given, draw in the text face as
  before. `Face::Text` makes a font the page's text face (`--font-sans`, and Geist is no longer
  preloaded) and `Face::Mono` its code and figures (`--font-mono`), so the app needs no
  stylesheet of its own for either. The font's rule sets the face's custom property with a
  system stack behind the family; a font that is no face keeps the rule and address it had.
  `AppFont::role` returns the face a font is.
- A shape's `TypeScale` sets how each kind of text is drawn: a `TextStyle` of a size (10 to
  72 px), a line height (1 to 2), a weight (400 to 700), tracking (-0.06 to 0.1 em) and a
  `Face`, for the page title, `h1` to `h4`, card titles, the brand, body text, labels, buttons,
  badges, inputs, breadcrumbs, stat figures, table headings and the sidebar's user name. Each
  value is a custom property (`--text-page-title-size` and so on) that the stylesheet reads
  with the toolkit's value behind it, so a kind of text a scale doesn't set is drawn as before.
  Sizes are pixels, so text keeps its size under every density.
- A shape's `Sizes` sets, in pixels, the height of controls (`ControlSizes`, by `Size` step,
  segmented tabs included) and of fields (`FieldSizes`, by step, with their side padding, so a
  page that draws its fields at `Size::Lg` gets the theme's large step), a badge's height, the
  sidebar's width, insets, gap between blocks and link height (`SidebarSizes`), the top bar's
  height and side padding (`TopbarSizes`), the page's padding, gap and largest width
  (`PageSizes`), and the padding of cards and stats (`CardSizes`). Each is a custom property
  read with today's size behind it, so a size a shape doesn't set keeps following the theme's
  density; `--sidebar-w` and `--topbar-h`, which every theme shared, are now set by a theme
  whose shape says so.
- `Shape::elevation(Elevation::Soft)` gives raised and floating parts two soft shadows:
  `--shadow-raised` under the chosen segmented tab, the current sidebar link, a toggle that is
  on and the current button, and `--shadow-floating` under popovers, menus, dialogs, sheets,
  the select's list and a chart's tip. Their colour is the light palette's text colour at a low
  alpha in light mode and black in dark mode, written with `light-dark()`; there is no glow and
  no free value. `Elevation::Flat` is the default, and a part is drawn without a shadow, as
  before.
- `Avatar::initials(name)` draws a person's or an organisation's initials, the first letter of
  the name's first word and of its last in capitals, in any script; a screen reader says the
  whole name, and a name with no letter or digit draws the person icon. `Avatar::tone(tone)`
  lays a tone's tint behind the initials or the icon, as a badge in a tone is drawn;
  `Avatar::solid()` fills the avatar with the accent and draws it in the accent's ink, as a
  primary button is drawn; `Avatar::shape(AvatarShape::Circle)` makes it round whatever the
  theme's avatar corner, which `AvatarShape::Rounded`, the default, keeps. Each draws with
  pairs every theme is already checked for, and comes with the parts stylesheet; an avatar with
  none of them is drawn as before. `Avatar::initials`, `tone`, `solid` and `shape` are new
  inherent methods: an app whose own extension trait gives `Avatar` a method of one of these
  names calls it through the trait.
- `WorkspaceSwitcher::variant(SwitcherVariant::Card)` draws the switcher's button as a card as
  wide as its place, for the sidebar's header slot: the workspace's picture
  (`WorkspaceSwitcher::media`), its name over a second line (`WorkspaceSwitcher::description`)
  and a chevron at the end, in the theme's `card` colour and `field` corner, with its second
  line and chevron in the shell's muted text. `WorkspaceSwitcher::workspace_with` puts a
  picture before a workspace's name in the menu. The picture is hidden from assistive
  technology, which hears the name. The card changes how the button is drawn, never what the
  menu posts: the forms, the route, the token and the page to come back to are the same. Its
  styles are in a sheet of their own, `shell-parts` (`Uses::SHELL_PARTS`), linked by a page that
  draws it. `SwitcherVariant::Button`, the default, is drawn as before.
- The sidebar's header slot stands one gap between the sidebar's blocks under the brand
  (`--sidebar-gap`, 8 px as before when a theme's shape doesn't set it), and a switcher drawn as
  a card lines up with the links' rows.
- The brand row of the app shell takes more of the app's mark: `Shell::logo_dark(src)` is the
  mark in dark mode (a page in light or in dark draws the one it needs, and a page that follows
  the device draws a `<picture>` whose dark source the browser picks), and
  `Shell::logo_style(LogoStyle::Bare)` draws the mark alone, 22 px with no tile, in a row 30 px
  high. `Shell::badge(badge)` puts a badge at the end of the row in place of the context line,
  and `AppShell::badge(badge)` one for a request; it hides with the name when the sidebar folds.
  `BadgeVariant::Solid` fills a badge with the accent and draws its text in the accent's ink, as
  a primary button is drawn, for a marker such as "Internal"; a table's badge column draws it as
  `Neutral`. A shell with none of these is drawn as before, `LogoStyle::Tile` being the default.
  `Shell::logo_dark`, `logo_style` and `badge` and `AppShell::badge` are new inherent methods: an
  app whose own extension trait gives `Shell` or `AppShell` a method of one of these names calls
  it through the trait.
- The sidebar's foot takes more than the person: `Shell::footer_slot(node)` puts something above
  them, such as a tile with the plan's seats, and `AppShell::footer_slot(node)` one for a
  request; it stands 12 px above the person, hides with the names when the sidebar folds, and a
  shell without one draws no box for it. `UserMenu::avatar(avatar)` draws an avatar of the app's
  (the person's initials) in place of the person icon, and `UserMenu::chevron(false)` leaves out
  the chevron; the row opens its menu as before. A shell and a menu with none of these are drawn
  as before. `Shell::footer_slot`, `AppShell::footer_slot`, `UserMenu::avatar` and
  `UserMenu::chevron` are new inherent methods: an app whose own extension trait gives one of
  these types a method of one of these names calls it through the trait.
- A page in the app shell takes more of its frame: `AppPage::topbar_actions(nodes)` puts buttons
  at the end of the top bar, before its search and theme menu (on a phone too narrow for them
  they scroll inside the bar); `AppPage::current_crumb(label)` names the breadcrumb's last part
  otherwise than the title, and `AppPage::current_crumb_mono()` draws it in the mono face;
  `AppPage::title_aside(nodes)` puts badges after the title, wrapping under it, and
  `AppPage::subtitle(text)` a line of the shell's muted text 6 px under it;
  `AppPage::title_face(face)` draws the title in another face than the theme's. A native
  client's screen takes the subtitle as its own and the top bar's actions after the page's.
  `Breadcrumb::current_mono(label)` adds a current page whose name is in the mono face. A theme's
  `breadcrumb` text style now gives its weight to the current page, and the links keep the
  text's. A page with none of these is drawn as before. These are new inherent methods: an app
  whose own extension trait gives `AppPage` or `Breadcrumb` a method of one of these names calls
  it through the trait.
- `AuthLayout`, the page of a sign-in form, says where its panel stands and how it looks, and
  what the form's column holds besides the form. `aside_end` puts the panel after the form, in
  reading order and on the screen; `aside_inset` sets it 0.75rem off the window's edges in the
  theme's `panel` corner, padded 3.5rem, with the form's column and the panel sharing the room
  left; `aside_inverse` draws it on the theme's inverse surface, in the colours a theme's
  `Inverse` gives it. `brand` puts the app's brand (a `marketing::Brand`) at the top of the
  form's column at every width, its name in the type scale's `brand` style, so a phone keeps
  it when the panel is hidden; `footer` puts a small line at the column's foot; `body_width`
  makes the column 360, 400 or 480 px wide in place of 448. Their styles are a sheet of their
  own, linked after the app blocks' sheet by a layout that uses one (`Uses::AUTH_LAYOUT`); a
  layout that uses none is drawn and linked as before, and `AuthPages` draws its pages as
  before, held by a test. A native client that is given an auth page as a screen leaves the
  brand out, as it does the panel, and says the footer's line after the form. The six methods
  are new inherent methods of `AuthLayout`: an app whose own extension trait gives it a method
  of the same name calls it through the trait.
- `AuthPages` says the app's own words and draws its pages the way a design asks, with typed
  options only. `words(AuthWords)` gives each page's title (its tab's too) and the line under
  it, for the sign-in, sign-up, second-factor, password, sign-in link and code, passkey and
  two-factor set-up pages, and the labels of their fields (`email_label("Work email")` and
  nine more); a word an app doesn't give is the page's own English, and every word is text,
  escaped. `form_style(AuthForm::Plain)` draws the form with no card, the line under the title
  as quiet text; `app_name_line(false)` leaves out the line with the app's name over the
  title; `links_as(ButtonVariant)` draws the links under a form as buttons as wide as the form,
  to the same places; `layout(fn(AuthLayout) -> AuthLayout)` sets the layout's own options on
  every page; `setup_sign_out()` puts a Sign out button on the two-factor set-up page, which
  posts to `POST /sign-out` with the session's token, a route a user who must set two-factor
  authentication up already reaches. No route, check, answer or log changes, and an app that
  uses none of the options gets the pages it got before, held byte for byte by a test.
  `AuthForm` is `#[non_exhaustive]`. The six methods are new inherent methods of `AuthPages`:
  an app whose own extension trait gives it a method of the same name calls it through the
  trait.
- `FormView::label(field, text)` gives a derived form's field a label chosen when the page is
  drawn, in place of its doc comment: words an app's settings give. The field posts under its
  name as before, and the label is text. Each different label is kept for the life of the
  program, as a described form's are, so it is for words the app knows, never a reader's
  text. A new inherent method: an app whose own extension trait gives `FormView` a `label`
  method calls it through the trait.
- `DataTable::current_row(fn)` marks the row a page shows, such as the one whose details are
  open beside the table: its `<tr>` says `aria-current="true"` and is drawn in the theme's
  colour for a chosen row (`Roles::selected_row`, `ink-3` without one). Only the first row the
  function says yes to is marked, and it is a mark, not a selection: nothing posts it, and the
  boxes and bulk actions are as they were. `DataTable::muted_header()` draws the column headings
  in the muted text colour (`fg-2`), as a plain `Table` draws its own; their size, weight, line
  height, tracking and face are the theme's `table_head` text style either way. A table that
  uses neither is drawn as before. Both are new inherent methods: an app whose own extension
  trait gives `DataTable` a method of either name calls it through the trait.
- `#[derive(FilterBar)]` draws more than a select and a search box. `#[filter(multi)]` on an
  `Option<Many<T>>` is chips, a toggle group of checkboxes whose values the URL names one by
  one (`stage=won&stage=lead`), each read alone, so a bad one drops only itself;
  `#[filter(boolean)]` on an `Option<bool>` is a checkbox with its label; `#[filter(options =
  LIST)]` takes the choices of a `(value, label)` list, and `#[filter(options = page)]` the ones
  the page gives with `DataTable::options(name, ..)`, such as rows of the database; and
  `#[filter(default = "...")]` makes a select with no empty choice that holds the default when
  the URL names none, writes nothing into a link while it holds it and isn't counted as a
  filter. The derive refuses a field it can't draw, with the reason. `FilterBar` has three new
  methods with defaults (`controls_with`, `many` and `fill_defaults`), so a filter struct that
  implements it by hand works as before, and a derived one with none of the new options draws,
  reads and writes what it did. `navree::ui::table` gains the functions the derive calls:
  `choice_control`, `chips_control`, `check_control`, `filter_choices` and `read_default`.
- A form's submit button takes another look with `FormView::submit_variant(ButtonVariant)`, or
  is a `Button` of the app's own with `FormView::submit_button(button)`, which the form makes
  submit (a link it had is dropped); `FormView::without_actions()` draws the form with no
  buttons, for buttons elsewhere that name `form_id()`, and `ToggleGroup::form(form_id)` ties a
  group outside a form to it. A form that uses none of these is drawn as before. These are new inherent methods: an app whose own extension trait gives
  `FormView` or `ToggleGroup` a method of the same name calls it through the trait.
- `#[form(mono)]` draws a field typed into in the page's mono face (`--font-mono`, a theme's
  `Face::Mono` font), through `Input::mono()`, and `#[form(size = lg)]`, on a field or on the
  struct for every field, gives its inputs, selects, an addon's group and its pickers the
  theme's field height of that step, through `NativeSelect::size` and `InputGroup::size`, which
  are new; a text area, radios, a checkbox or switch, the slider, the date and time pickers,
  the phone input, an upload and a field a `control` draws keep their own height. `FormField`
  gains `mono` and `size`, with setters of those names; it is non-exhaustive, so a form derived
  before is built as it was. The derive refuses `mono` on a field nobody types into or that a
  `control` draws, and a size that isn't `xs`, `sm`, `md` or `lg`. The rules for both are in the
  parts stylesheet.
- `ButtonGroup::segmented()` draws a group as a segmented control: a track in the theme's
  segment colour, its buttons on it and the current one raised in the chosen segment's colour,
  with the toggle corner and the raised shadow, the values segmented tabs read, so the two look
  alike. Its items are often links to other places: each stays a real link, with a link's keys,
  and the page needs no script. `Button::current(true)` marks the link to the page shown with
  `aria-current="page"` (an app wrote it with `.attr(..)` before) and draws it raised;
  `ButtonGroup::block()` fills the width and shares it among the buttons. These looks are drawn
  by a new stylesheet, `looks`, which a page links only when it draws one of them (`Uses::LOOKS`);
  a group and a button that use none of them are drawn as before and link nothing new, held by
  a test of their markup. `Button::current`, `ButtonGroup::segmented` and `ButtonGroup::block`
  are new inherent methods: an app whose own extension trait gives either type a method of the
  same name calls it through the trait.
- A card, a figure tile and a code panel can be drawn on the inverse surface, a dark one on a
  light page and a light one on a dark page: `CardVariant::Inverse`, `Stat::variant` with the new
  `StatVariant::Inverse`, and `CodeBlock::inverse()`. Each marks itself `data-inverse`, so its
  text, a badge, a button and the code's colours in it read the theme's other palette, or the
  colours a theme gives it with `Roles::inverse`, which are measured with every text pair, the
  code's colours among them, in light and in dark. None links a stylesheet of its own. A card,
  stat or code block that asks for none of them is drawn as before. `Stat::variant` and
  `CodeBlock::inverse` are new inherent methods: an app whose own extension trait gives either
  type a method of the same name calls it through the trait.
- `ButtonVariant::DestructiveOutline` is a destructive action that waits beside others: the
  danger colour on no fill, a line of it mixed 30% into transparent, and on hover the 10% tint
  the destructive button rests on, so its text sits on pairs every theme is already checked
  with. It is drawn by the looks sheet, which a page links only when it draws one, and a native
  client reads it as a destructive action of medium prominence. A button inside the inverse
  surface needs no variant: a primary button there takes the surface's text colour, with the
  surface's colour as its text, and an outline button its lines and text. The other variants
  are drawn as before.
- `Stepper::variant` takes a `StepperVariant`: `Circles`, the stepper as it was and the
  default; `Tiles`, each step a bordered tile with the theme's card corner, the done ones
  tinted in the success tone with their tick and the current one outlined 1.5 px in the
  accent, every tile keeping its name on a phone; and `Track`, the steps in a row inside a
  muted box with the panel corner, 8 px dots joined by hairlines, the current step's dot in
  the success tone and its name bold, later steps hollow and quieter. The states, their words
  for assistive technology, `aria-current="step"` and the links are the same in each; the
  looks sheet draws the two new ones. `Stepper::variant` is a new inherent method: an app whose
  own extension trait gives `Stepper` a method of that name calls it through the trait.
- Small options for what a design draws that a component couldn't: `StatusDot`, a dot in a
  tone beside its word with no chip; `Timeline::variant(TimelineVariant::Plain)`, a time
  column, a bold title and a quieter detail with no rail and no dot; `FactGrid::min_tile(px)`,
  tiles narrower or wider than 14 rem, taken to the nearest of eleven widths; `Card::raised`,
  the theme's soft shadow under a card, none in a flat theme; `Popover::trigger_label`, a name
  for the button that opens a popover, and `Popover::icon_only`, a square icon button that
  opens one; and `ThreadList::group`, conversations under headings such as "Today" and
  "Earlier", each group a named list. The looks sheet draws the dot, the plain timeline, the
  tiles' widths and the raised card, and is linked only where one is drawn; every component
  that uses none of them is drawn as before. Each method is a new inherent method: an app whose
  own extension trait gives the type a method of that name calls it through the trait.
- `Heatmap` draws a heat map of rows by columns: a cell for each row at each column, such as
  each day at each hour or each person in each week. `columns(..)` names the columns,
  `row(name, values)` adds a row of readings and `category_row(name, names)` a row of categories
  (`category(name, ink)` declares one and its colour). A reading is shaded in five equal steps of
  `ink(..)` between the ends of `range(low, high)` (the lowest and the highest reading by
  default), or takes the colour of its band with `colors(ColorScale)`; a band in a soft ink is
  the light step of its colour, so five bands can run from one colour through a neutral middle to
  another. A cell with no data is hollow, not the faintest step. The grid has one legend for
  every row (the steps between the ends, or the scale's named bands, the categories and "No
  data"), a tooltip for each cell, the arrow keys from cell to cell, a summary, and a table of the
  same rows and columns. `row_summary(RowSummary::Average)` or `RowSummary::Total` writes a
  figure at each row's end, `show_values()` writes the readings in the cells, `label_every(n)`
  thins the columns' names, and `ends(low, high)`, `row_name(..)`, `value_name(..)`, `unit(..)`,
  `format(..)`, `words(..)` and `motion(..)` work as on the other grid charts. It draws at most
  `MAX_HEAT_ROWS` (50) rows and `MAX_HEAT_COLUMNS` (144) columns and says so when it cuts.
  `GridLabels` gains the words it writes. The grid charts' sheet gains its rules, and the charts
  module reads a heat map's tooltip from its table of rows and columns; every other chart's
  tooltip is read as before.
- `ColorStrip::hide_legend()` draws a strip with no legend under it, for strips stacked one above
  another that share one legend: give it to every strip but one, and declare the same categories
  in the same order on each, so the legend kept names every category. The cells, the tooltip and
  the table are as before, and a strip that does not call it is drawn as before.
  `ColorStrip::hide_legend` is a new inherent method: an app whose own extension trait gives
  `ColorStrip` a method of that name calls it through the trait (`MyExt::hide_legend(strip)`).
- `Ink::text()` paints a chart mark, a gradient stop or a legend's key in the text ink: near black
  on a light page and near white on a dark one, in every theme, for a mark that is the sum of the
  others and is set apart from the chart colours of its parts. It writes `data-color="text"`,
  which the charts sheet and the chart paint sheet each gain a rule for, and a chart picture
  draws it in the theme's text colour. Every other ink is drawn as before.
- `Waterfall` draws an amount built up and taken down a row at a time, such as a settlement
  from what customers paid to what reached the bank. `start(label, amount)` is a bar from zero
  where the running total begins, `step(label, amount)` a bar that floats at the running total
  (above zero it adds, below it takes away) and `total(label)` a bar from zero to the running
  total so far, a subtotal or the net. Steps that add, steps that take away and totals each take
  a colour,
  `colors(added, deducted, total)` (chart colours 1 and 2 and `Ink::text()` by default); each row
  writes its amount at its end, a step's with its sign, in the chart's `format` and `locale`
  (`NumberFormat::currency("₹")` and `en-IN` write `-₹25,000`); a dashed line runs from each running
  total to the step that starts there; and a legend names the colours. The rows are one tab stop
  with a tooltip each, the table holds each row's amount and the running total after it, and the
  summary says where it starts and ends and how much was added and taken away. `rtl()`,
  `motion(..)` and `words(WaterfallLabels)` work as on the other charts. It draws at most
  `MAX_WATERFALL_ROWS` (24) rows and says so when it cuts. The charts sheet gains the rule for the
  dashed line.
- `ErrorContext::impersonator` names the user acting as `ErrorContext::user` when the request that
  ended in an error is an impersonation (the `Impersonator` the authenticator sets), so a page of
  the error, or an `ErrorShell` that builds the shell around it, can say so and offer to stop it.
  It is `None` for a request of the user's own, for a guest, and after a panic or a timeout, which
  cannot say. `ErrorContext::new` leaves it `None`.
- The error pages `UiModule` draws on their own (for a guest, for a 401, a 429 and a 503, and when
  the shell can't be built) can take the app's look. `PagesOptions::shell_look()` draws them in the
  registered `Shell`'s default appearance, offered themes, stylesheets, typefaces and title
  template; `PagesOptions::appearance(..)`, `stylesheet(..)` and `font(..)` give a look of their
  own. The reader's theme cookie and the address's `?theme=` and `?mode=` lie over the appearance.
  `PagesOptions::offer_sign_in(true)` adds "Sign in" beside a guest's own actions, and
  `ErrorPage::offer_sign_in()` does the same on a page you build.
  `PagesOptions::stop_impersonating(path)` makes an error page seen during an impersonation say so and offer
  "Stop impersonating", a form that posts to `path` with the session's token, in the shell and on
  its own; `ErrorPage::impersonating(href)` and `ErrorPage::csrf(token)` do it on a page you
  build. An address to stop at that is not a path on the site is dropped. `StateLabels` gains
  `impersonating` and `stop_impersonating`. With none of these set, every page is drawn as before.
  `ErrorPage::offer_sign_in`, `impersonating` and `csrf` are new inherent methods: an app whose own
  extension trait gives `ErrorPage` a method of one of these names calls it through the trait
  (`MyExt::csrf(page, ..)`).
- `KeyValues` draws a key and its value on each row as an HTML description list (`dl`, `dt`,
  `dd`), so a screen reader hears each pair as a pair. A `KeyValue` is a muted key and a value
  that is any node (text, a badge, a link), with `.mono()` for the mono face, `.note(..)` for a
  muted line under the key and `.total()` for a total row. `KeyValuesVariant` picks the look:
  `Plain` (rows spaced apart, the default), `Divided` (a hairline between rows, none after the
  last) and `Summary` (the body's size, and a total set apart by a line above it). The distances
  a design measures between lines are the closed steps of the new `Spacing` (7, 8, 9, 10, 12, 14
  and 16 px, written in rem so they follow the page's density): `spacing` for the gap between rows
  or a divided row's padding, `gap` between a key and its value and `total_spacing` above a
  total. `key_color(KeyColor::Text)`, `values_beside`, `large_total` and `strong_total_line` are
  the rest. The styles are a sheet of their own (`Uses::KEY_VALUES`, 1 KB gzip), linked only by a
  page that draws a list, and no rule is added to the sheet every page loads.
- `Checklist` draws a short list of lines, each led by a mark: a tick (`ChecklistItem::new`), a
  status badge or any small node (`ChecklistItem::status`) or nothing (`ChecklistItem::plain`).
  `ChecklistVariant` sets the text, the mark and the distances together: `Compact` (the label's
  size, a 14 px tick in the text colour), `Body` (the body's size, a 16 px tick in the success
  colour) and `Large` (a step above, an 18 px tick in the success colour, each line centred on its
  mark), and `spacing` takes a step of `Spacing` between lines. In a card or a panel on the
  inverse surface the lines read that surface's text and the tick the other palette's success
  colour, with no option. The styles are a sheet of their own (`Uses::CHECKLIST`, 1 KB gzip),
  linked only by a page that draws a checklist.
- `ChoiceCards` draws cards for one choice of a few, each a link (`ChoiceCard::link`) or a button
  (`ChoiceCard::button`, which `submit(name, value)` makes post with no script), the chosen one
  marked with `aria-current` or `aria-pressed` and drawn as chosen by the server. A card has an
  `index` and a `badge` in a head row, `line`s and `description`s, an `icon` tile in a tone and an
  `amount` with its unit. `ChoiceCardsVariant` picks the look: `Tile` (compact tiles with a head
  row, the chosen one in the accent with the theme's soft shadow), `Large` (an icon tile and a check
  that shows on the chosen card), `Row` (a radio ring and an amount) and `List` (flush rows with
  hairlines, a hover and a bar at the start edge of the chosen one). Corners are the theme's panel
  and card corners. The styles are a sheet of their own (`Uses::CHOICE_CARDS`), linked only by a
  page that draws a group.
- `OptionCards` is one choice of a few as cards in a form, one real radio per card with the card as
  its label, so it posts with its form, keeps what was chosen when a form is drawn again and works
  with JavaScript off. In a derived form it is a widget, `#[form(widget = option_cards)]` (tiles)
  or `option_rows` (rows with a radio ring), and `FormView` draws it under the field's label with
  its help and error. What each card says is `#[option(description = .., badge = .., amount = ..,
  unit = .., icon = ..)]` on the variants of the `Options` enum, or `FormView::cards(field, cards)`
  for what is known at run time. A post with a value outside a field's choices is refused with the
  field's error, for these widgets and for `segmented` and `chips`. `Widget` gains `OptionCards`,
  `OptionRows`, `Segmented`, `Chips` and `MultiChips`, `FormField` a `cards` field, `Options` a
  `CARDS` constant with a default and `OptionCardSpec` is new; a form field of your own is still a
  `FieldControl`. The styles are a sheet of their own (`Uses::OPTION_CARDS`).
- A `ToggleGroup` can be drawn as segments or as chips: `ToggleVariant::Segmented` joins the items
  on a track in the theme's `segment_track` colour with the chosen one raised in `segment_on`, and
  `ToggleVariant::Chips` draws each item as a pill, each that is on filled with the accent. They are
  still real radios or checkboxes, and in a derived form they are widgets: `#[form(widget =
  segmented)]` and `#[form(widget = chips)]` (checkboxes on a `Many<T>` field), drawn under the
  field's label with its help and error. `ToggleGroup::item_padding` takes 12, 13, 14 or 16 px of
  `Spacing`, which gains a 13 px step, and `ToggleGroup::described_by` names the help and error
  that describe the group. The styles are a sheet of their own (`Uses::SEGMENTS`), linked only by a
  group in one of these looks.
- `Avatar::solid_in(tone)` fills an avatar with a tone's colour and draws its letters in the page's
  own ground, white on a light page and dark on a dark one: an organisation's tile in blue or teal.
  Every tone the stylesheet names (info, success, warning, danger, violet, cyan, rose, orange and
  slate) passes 4.5:1 with that ink in light and dark, the contrast list gains those pairs and the
  theme builder refuses a theme in which one fails. Neutral, and a tone of your own, is filled with
  the accent. `Sizes::avatar(px)` sets the side of the default avatar in a theme of your own, from
  16 to 64 px (`--avatar`, 32 px without it): the smaller and larger sizes keep theirs, and a theme
  that sets none writes nothing new.
- `Timestamp::trunc(span)` and `Timestamp::ceil(span)` cut an instant down or up to a whole number
  of a fixed-length `Span` since the epoch, in UTC: a minute, a quarter of an hour, an hour or a
  day. An instant before the epoch goes down to the edge before it, one on an edge stays, and a
  span of zero or below is an `Invalid` error; an instant cut past either end of the range is
  `OutOfRange`. Metrics that bucket by time no longer write
  `Timestamp::from_secs(t.as_secs().div_euclid(n) * n)` by hand. `DateTime::trunc_hour()` and
  `DateTime::trunc_minute()` cut a wall clock to the start of its hour or minute.
- A `TestApp` hashes passwords cheaply: Argon2's smallest memory (8 KiB), one pass and one lane,
  unless the test sets a `hashing.*` key itself, as a `config` value or in its sources, and then
  it keeps exactly what it set. Every test suite set `hashing.memory_kib = 1024` by hand, and an
  app whose test helper forgot it ran out of memory under parallel tests ("password hashing
  failed: out of memory"). Only the test harness does this: an app's own configuration keeps the
  production defaults. `ConfigSources::sets(key)` is new: whether `set` has been given a key or a
  key beneath it.
- `Text::mono()` draws an id, a code or an amount in the theme's mono face with nothing behind it,
  at the size and in the colour of the text around it, in a sentence, a table cell or a card's
  line. `Text::code` is a chip with a ground, a corner and padding, and `TextVariant::Code` a mono
  paragraph at a fixed 13 px; neither is plain figures that follow their sentence.
  `Text::strong()` is the medium weight, 500, in
  the colour the text already has. Each is a flag of the text (`data-mono`, `data-strong`)
  that links the looks sheet, which only a page that asks for one loads, and a text that asks for
  neither is drawn exactly as before. A table column of plain mono cells takes
  `#[col(cell = path)]` with a function that returns such a `Text`: the column's own options
  are unchanged, since `Column` is a struct whose fields an app may write out.
- A data table can be drawn to a design that sets its rows and cells apart: `DataTable::on_card()`
  draws the body's cells on the card's surface (`Roles::card`) in place of the page's, for a table
  in a card on a theme whose cards are not the page's colour, with the headings, hovered, current
  and selected rows as they were; `without_toolbar()` draws no toolbar (no search, filters, views,
  export, pickers, refresh or "Live" mark), keeps the form its controls elsewhere submit to
  and still updates live; `without_footer_on_one_page()` draws no footer when every row fits on
  one page, and a longer table keeps it. A theme sets the height of a row at the default density
  (the compact and spacious ones keep theirs), of the heading row, and the padding of a cell at its
  sides and of a body cell above and below, in `Sizes::tables(TableSizes::new().row_height(46).head_height(37)
  .padding_x(16).padding_y(12))`, as `--table-row-h`, `--table-head-h`, `--table-pad-x` and
  `--table-pad-y`, from 24 to 96 px for the heights and 0 to 48 px for the padding; the stylesheet
  reads each with today's value behind it, so a theme that sets none draws what it drew. The short
  form gains the sizes in the group the avatar's size already has (its key is the same), so a
  stored theme, a short form and an export from before read as they did.
- `Alert` takes looks of its own, each in the looks sheet a page links only when it asks for one:
  `AlertTone::Info`, information in the info colour; `.tinted()`, which draws the surface and the
  border as a tint of the tone and the words in the tone toward the text colour, the pair a tone's
  badge draws, so every built-in theme passes it and the builder refuses a theme of your own that
  fails it, in light and in dark; `.without_icon()`, which draws none and starts the words at the
  alert's edge; and `.inline()`, which draws the title and the description on one line while they
  fit, with the actions at the end of it and the description under the title on a narrow screen.
  An alert that asks for none of them, and `AlertTone::Neutral`, are drawn exactly as before.
- `RowAction::in_row()` draws a row's action as a small button in the row, beside the row's menu,
  in place of an item in it, for the one visible action a design shows ("Open", "Revoke"). A link
  is a ghost link, a post is a small form with the table's CSRF token, a destructive one is a
  destructive outline button (it links the looks sheet) and a disabled one is shown so with no
  address, each named for its row to assistive technology. A row whose actions are all in the row
  has no menu; a row with none in the row is drawn exactly as before.
- `CodeBlock` takes four looks for a design's code panel: `.without_bar()` draws no header bar
  and no language caption and puts the copy button over the block's top corner at the end of its
  line, in a part of the toolkit's own so it works in stored text; `.copy_text("Copy")` makes
  the copy button a small button with that word on it, named by `MarkdownLabels::copy_code`;
  `.wrap()` wraps a long line at the block's edge; and `.plain()` draws the code with no colour
  for a token, so on the inverse surface every word reads the theme's inverse text. The rules are
  in the markdown sheet, which a block already links; a block that asks for none of them is
  drawn exactly as before.
- `AppPage::subtitle` takes nodes as well as text, so the line under a page's title can hold a
  link or inline mono text (`Text::mono()`) for an id or a code. Text is drawn exactly as it was,
  and a native client's screen takes the text of the line.
- `CopyField::inverse()` draws the value and its Copy button in a box on the inverse surface, dark
  on a light page and light on a dark one, reading the theme's `Roles::inverse`. The label and the
  line under the field stay on the page's colours. A field that does not ask is drawn exactly as
  before.
- A theme's `TypeScale` takes a style for a page title drawn in the mono face,
  `page_title_mono`, as `--text-page-title-mono-size` and the other four properties: a design's
  title of an id in 26 px and weight 500 beside its titles in the display face at 28 px. The rule
  of a title set with `AppPage::title_face(Face::Mono)` reads them with the page title's own
  values behind them, so a theme that sets none draws what it drew, and the short form, the stored
  theme and the Rust export carry the step in the group the others are in.
- A theme's `TypeScale` takes styles for the title and the description of an `Item`, `item_title`
  and `item_description`, as `--text-item-title-size` and the other properties of each: a design's
  rows and choices with a title of 15 px at weight 600 and a description of 12 px with a line of 1.42.
  The stylesheet reads each with today's value behind it (the title's weight 500 and the
  description's 13 px) and the others inherit, so a theme that sets none draws what it drew.
- `StatVariant::Tinted` draws a stat as a tint of its tone: the surface and the line a thin tint of
  it and every word in the tone toward the text colour, the pair a tone's badge and a tinted alert
  draw, so every built-in theme passes it and the theme builder refuses a theme of your own that
  does not. `Stat::hero()` draws the figure large in a theme's new `TypeScale::stat_hero` style
  (32 px without one, with the figure's own weight, line, tracking and face behind it). Each
  links the looks sheet only a page that asks for one loads; a stat that asks for neither is drawn
  exactly as before.
- A theme's type scale has two steps below the body: `TypeScale::small` (13 px without it) for
  the help and the error line under a field, and `TypeScale::caption` (a badge's 12 px). A
  breadcrumb takes the small step and a badge the caption step for each value the theme gives
  the breadcrumb or the badge no value of its own for, so `breadcrumb(..)` and `badge(..)` still
  win. A theme's `Sizes` gain `badge_padding_x` (a badge's side padding, 6 px without it),
  `focus_offset` (the gap between a control and its focus ring, from 0 to 8 px: a field's ring
  then sits outside its border, which stays, where the toolkit draws it over the border) and
  `icon_stroke` (the width of an icon's line, 1.75 px without it, from 1 to 3 px to two places),
  and `Badge::compact` draws a badge at 11 px in a tighter box, 18 px high with 5 px at each end,
  which `badge_compact_height` and `badge_compact_padding_x` set. Each value is a custom property
  the sheets read with today's value behind it, so a theme that sets none draws what it drew; the
  compact badge's rule is in the looks sheet, which only a page that asks for a look loads.
- A theme can set the shell's details a design measures. `SidebarSizes` gains `label_height` and
  `label_padding_bottom` (the label over a group of links, 32 px high without them),
  `item_padding_x` and `item_gap` (the sides of a link and of that label, and the space between a
  link's icon and its words, 8 px each), `user_height`, `user_padding_x` and `user_gap` (the
  signed-in person's row, which is as high as its content without a height), and `card_padding`;
  `Corners::sidebar_card` is the corner of a card in the sidebar's foot slot. `TypeScale` gains
  `sidebar_label` (the group label, 12 px) and `segment` (the labels of a segmented button group of
  the default or a large size), `Sizes::segment_height` is the height of that group's track and
  `ButtonGroup::flat` draws its current item with no line around it. `Roles` gains `nav_text` and
  `nav_text_current` (the sidebar's links at rest and the current one, which the theme builder
  checks for contrast as it checks the text they stand in for) and `breadcrumb_separator` (the `/`
  between crumbs, which is not text, so it may be as faint as a rule and is checked for nothing).
  Each is a custom property the sheets read with today's value behind it, so a theme that sets
  none draws what it drew. The sidebar's new rules read in the core sheet, which grows by 114
  bytes gzip; the segmented group's and the foot card's are in the sheets only a page that draws
  them loads. The short form lists a theme's roles by key, as it did, so one written before reads
  back as it did.
- A theme can set the text of a plain timeline and of a fact card. `TypeScale` gains
  `timeline_time` (an event's time, 12 px in the mono face), `timeline_title` (weight 600),
  `timeline_detail` (13 px), `fact_label` (11 px, 600, in capitals), `fact_value` (18 px, 600)
  and `fact_detail` (13 px), and `Sizes::timeline_time_width` is the width of the plain
  timeline's column of times (72 px). The first group of the short form's type scale has no key
  left, so these steps are written in a second group, `u`, whose keys start again at `a`; a
  theme that sets none of them is written as before. The plain look's rules are in the looks
  sheet, read only by a timeline drawn plain, and the fact card's three rules in the core sheet
  read each step with today's value behind it, which grows the sheet by 67 bytes gzip.
- A derived form can group its fields in headed sections: `#[form(section = "Billing",
  section_help = "We charge this card monthly.")]` on a field starts a section there, and that
  field and the ones after it, up to the next that starts one, are drawn together in the order
  the struct declares them. Each section is a `fieldset` whose legend is the heading and whose
  line of help describes the group, so a screen reader says both on entering it; the fields
  before the first section stand as they did. `FormField::section` is the setter the derive
  writes. A form that starts no section is the markup it was and links no sheet; one that does
  links the looks sheet, which draws the heading in the card title's type step and the help in the
  small one. `section_help` with no `section` is a compile error.
- An `AuthLayout` can take a bar across the full width above its form and panel
  (`AuthLayout::header`), a form column up to 640 px wide (`wide_body` takes 520, 560 or 640;
  `body_width` keeps its four widths), a panel whose content lines up at its top (`aside_top`) with a
  foot pinned to its bottom (`aside_foot`), and the page's own text in the theme's steps for it
  (`type_steps`): `TypeScale` gains `auth_brand`, `auth_heading`, `auth_lead`, `auth_input` and
  `auth_link`, each read with the toolkit's own style behind it, the brand's, the page title's,
  13 px, the input's and the text around a link. A sign-in page of `navree-auth` takes them
  through `AuthPages::layout`, as it takes the layout's other options, so no sign-in code
  changes. The rules are in the auth layout's sheet, which only a layout that uses an option
  links, so a layout that asks for none is the markup it was, and the sheets every page loads
  are not touched. `TypeScale` now implements `Default` by hand: the array that holds its steps
  is longer than the 32 Rust derives it for.
- A `Brand` can have a mark for a dark surface: `Brand::mark_dark`. Both marks are drawn, each in a
  box that takes no room of its own, and the looks sheet shows the one that suits the surface the
  brand stands on: the dark mark on a dark page and on the inverse surface of a light one, the
  light mark on a light page and on the inverse surface of a dark one, whether the page's mode is
  light, dark (the default look, which writes no mode, is dark), or system, which follows the
  device. A sign-in page's brand (`AuthLayout::brand`, which `AuthPages::layout` reaches) and the
  same brand in its inverse panel take it, so a sign-in page no longer draws the light mark on
  dark. A brand with one mark is the markup it was and links no sheet.
- The notification bell's panel is drawn by the toolkit and shows times on the reader's clock.
  `navree-notify`'s `NotificationBell` wrote its panel with slot names and no rules, so an app
  drew it from nothing. The looks sheet now draws it, reading the theme where it sets a size or a
  style: the title in the card title's type step, a notification's link in the body's, its words in
  the `small` step and its time in the `caption` step, with the card's padding, a line between
  notifications and a dot in the accent before an unread one's link; each is read with the
  toolkit's own value behind it. The sheet is linked only by a page that draws a panel. With
  `TimeModule` in the app, the bell's routes show each time on the reader's clock with its offset
  after it (`6 Nov 2026, 16:00 +05:30`), in the zone of the signed-in user, else of their
  workspace, else of the app; without it the times are UTC as they were. `NotificationBell::zone`
  does the same for a bell an app draws itself.
- A number can be drawn as a stepper: `NumberStepper::new(input)` is a button, the value large
  in the mono face and a button, and `#[form(stepper)]` on a number field of a derived form draws it
  so. The input inside is a number input with the bounds and step it was given: the buttons press
  `stepDown` and `stepUp` on it, so they keep to the field's step and stop at its bounds (a button
  that would pass one is dimmed and says so with `aria-disabled`), the field's own arrow keys
  still step, and what is posted is the value in the field, which the server checks as it checks
  any number. Without a script the buttons are not drawn and the value is typed. The value is
  drawn in the theme's new `TypeScale::stepper_value` step, 32 px at weight 500 in the mono face
  without one, and the buttons are the theme's outline buttons. The behaviour is in the parts
  module (1,313 bytes gzip of 2,048) and the rules in the looks sheet, which only a page that draws
  one links; `stepper` on a field that is not a number is a compile error.
- `AuthPages` has a page where a signed-in person registers a passkey, names it and removes it:
  `/account/passkeys`, mounted when `auth.passkeys.enabled` is on, so the sign-in page can offer
  "Sign in with a passkey" to an app that turns passkeys on without the app writing the page.
  It lists the person's own passkeys, each with when it was added and last used and a Remove
  button, and a form that names a new one and adds it. Its script, `/account/passkeys.js`, runs
  `navigator.credentials.create` and calls only the passkey routes that were already there
  (`POST /api/auth/passkeys/register/options`, `POST /api/auth/passkeys/register` and `DELETE
  /api/auth/passkeys/{id}`), with the session's CSRF token, so every check those routes make is
  the page's; the page adds no route that registers, verifies or removes a passkey. It is refused
  while an administrator impersonates the person, as those routes are, a name is shown as text,
  and without a script the page lists the passkeys and says adding and removing need one. Its
  words are `AuthWords::passkeys`.
- `Heatmap::waffle` draws a heat map's categories as a waffle: square 20 px cells 3 px apart, no
  names along the rows and the columns, the legend naming the categories and each cell keeping its
  tooltip and its own words for a screen reader, with every row and column named in the table.
  The rules are in the chart grids sheet, which grows by 58 bytes gzip, and a heat map that does
  not ask for it is the markup it was. The stages of something in time, each a bar that starts
  where the last ended on one axis, are a `Waterfall` of seconds with a suffix, which the docs now
  show and a test holds; stages that overlap are not drawn.
- `CountUp::per_second` makes a figure count on at a steady rate from the value the page was
  written with, where it counted up to it: an amount that ticks, or a count of what has been
  served, as a `Stat`'s figure or on its own. `places` says how many decimals it shows as it counts
  (`$4,820.00` is written as the value 4820, so the value cannot say). It shows the written value
  plus the time that has passed at the rate, with its sign and its digits grouped as its locale
  groups them, while the page is open and the figure is in view; a reader who asks for less motion,
  or has no script, sees the value as written and it stands still. The count-up module grows by
  84 bytes gzip (831 of its 1,024), and a figure with no rate is the markup it was.
- A form can be drawn as one line, and the marketing feature and call-to-action blocks can be on
  the inverse surface. `FormView::inline` lays a form's fields and its buttons in a row, as a
  search bar is, wrapping on a narrow screen, each field keeping its label; its rules are in the
  looks sheet. `Feature::inverse` and `CtaBand::inverse` mark a tile or the band's panel as the
  inverse surface, which the toolkit's rules already paint: a dark tile or band on a light page,
  in the colours a theme's `Inverse` gives it, with every word and button inside reading it, and
  nothing is added to the marketing sheet. A form, a feature or a band that asks for none is the
  markup it was. An icon in the circle of each step of a stepper is `Step::icon`, which is there.
- `marketing::Ticker` is a band that scrolls a list of short items sideways without end, for
  recent activity or the cities a service runs in. It pauses while the pointer is over it or focus
  is inside it, and for a reader who asks for less motion it stands still as a row of the items
  that wraps. The list is written twice so the loop has no seam; the second copy is hidden from
  assistive technology and cannot take focus (`aria-hidden` and `inert`), so a screen reader and
  the keyboard meet each item once. The motion is the marketing sheet's alone and needs no script;
  `TickerSpeed` sets a lap at 25, 40 or 60 seconds. The marketing sheet grows by 232 bytes gzip (5,663 of 6,144).

### Fixed

- With `Shell::collapse(Collapse::Never)`, the top bar of a wide screen had no fold button but
  kept the separator that stands after it. The separator now goes with the button; on a phone,
  where the button opens the sidebar, both stay.
- An error page drawn in the app's shell was given the request's path without its query, so a
  theme or a mode asked for in the address (`?mode=light`) was dropped on it while every other page
  of the shell honoured it. The shell is now applied to the path and the query, as the `AppShell`
  extractor does.
- Setting two-factor authentication up with `AuthPages` no longer ends on a 405. After the first
  code, the browser loaded `GET /account/two-factor/confirm`, which only takes a `POST`, so the
  recovery codes were never on screen. The page that shows them has nothing to press and loads no
  runtime, so it names no build, and the runtime of the page the code was posted from, which shows
  an answer in place only when it is of its own build, loaded the address of the post again. The
  answer to a form that was posted and not redirected is now shown in place when it is of
  another build or of none, and the address stays that of the page the form was on, so the codes
  are shown once and a reload or Back goes to a page that answers a `GET`. An answer of its own
  build is shown as before, at the address of the post. Every page drawn after a post that loads
  no runtime benefits.
- `navree upgrade` no longer rewrites `date_naive()` to the UTC day when it cannot tell what the
  value is. chrono's `date_naive()` is the local date of a zoned value, so a value the classifier
  missed (a function's return, a field) got the wrong day near midnight, silently. It is rewritten
  to `.date_time_utc().date()` only on a value known to be an instant and to `.date()` on one known
  to be zoned; otherwise the call stays with a `// navree upgrade:` note that says which to choose.
  `duration_trunc(span)` on an instant is rewritten to `trunc(span)` in place of a note, and
  `duration_round` keeps its note.
- A module with several `#[grpc_service]` blocks no longer needs `#![recursion_limit = "256"]`
  once an app's methods reach the database through a few steps of their own and the tests turn
  `sqlite` on. The compiler measures the layout of a future through every future inside it, and
  a call's future held the whole pipeline (authentication, the access check, the unit of work, the
  deadline) around the method and every step under it, so methods that went six steps deep
  were enough to overflow the default query depth of 128 ("queries overflow the depth limit"). The
  method's own future is now boxed inside the pipeline, which cuts that measure at a pointer: a
  method can go about twice as many steps deep before the compiler's limit, and an app's depth
  is its own again. It costs one allocation per call, beside the one the generated method
  already makes. The nesting of the method's own steps is the app's: box a future of your own
  where it goes deeper still.
- A SCIM push uses about a quarter less of a thread's stack in a debug build. Adding a member to
  a group, with a sink of the app's own that maps the group to a role, crashed a test with a stack
  overflow on the 2 MiB a test thread has (it passed with `RUST_MIN_STACK=4194304`), and could
  crash a debug server's worker the same way: in a debug build every future's frame holds a copy
  of each future it awaits, and the push's futures held the whole write inside the whole
  request. The unit of work's closure, each write of a user or a group, and each handler's call
  into the SCIM server are now boxed, which brings the least stack a push needs, with a sink that
  does nothing, from about 1.1 MiB to about 0.85 MiB, and leaves a sink about 1.3 MiB of 2 MiB
  where it had about 1.1 MiB. It costs one allocation for each of those, in a request that
  already makes a database round trip.
- A meter segment whose ink is `.soft()` is drawn in half its colour mixed into the surface, and so is
  its key in the legend: a "Ready" stage beside a "Leased" one in the same hue. The ink's mix was written
  to the segment and drawn only on gradient stops and heat map cells, so a solid segment came out in the
  full colour. Pill ends (`Meter::pill`), no title (`hide_title`) and no "Show table" switch with the table
  kept for a screen reader (`table(TableMode::ScreenReader)`) were already options of a meter; the docs
  now name them for a meter in a card that has a title of its own.

### Security

- The redactor no longer masks a name that only identifies or dates a secret. A name was a secret
  when it contained a fragment (`token`, `api_key`, `password`, `secret`), so `api_key_id`,
  `token_expires_at`, `password_changed_at`, `secret_rotated_at` and `token_count` were written
  as `[redacted]` in logs, Logbook, Lighthouse and the audit trail, and an audit entry could not
  say which key did something. A name whose last word is `id`, `ids`, `at`, `count`, `kind`,
  `type` or `name`, after a fragment, is now shown. Everything else stays masked, by test:
  `password_hash`, `api_key`, `x-api-key`, `api_key_value`, `client_secret`, `secret_key_base`,
  `session_token` and `authorization`, and a name whose last word is the fragment itself. So does
  a name whose last word is `id` or `ids` and whose word before it is `secret` (`secret_id`,
  `client_secret_id`): it may be the credential itself, as in HashiCorp Vault's AppRole sign-in,
  and an ambiguous name stays masked. A path marked secret (`with_secret_paths`) stays secret
  whatever its name. This changes what a log or an audit entry shows by default: an app that needs
  a name the rule frees masked marks its path with `with_secret_paths`.
- A session that must still set up its second factor is served a `#[public]` route and the
  toolkit's own files (`/_navree/ui/..`) as a guest is. The session strategy refused every route
  but the set-up ones with `two_factor_required`, public routes and the toolkit's files included,
  so the page that tells the person to set up could not load its stylesheet, and an app had to
  write a layer of its own in front of the gate. The strategy now answers as a guest and keeps its
  refusal in the request (`navree::http::SignInRefusal`, new), and the router answers a route that
  needs a sign-in with that refusal in place of a 401: an authenticated route and the API still
  answer 403 `two_factor_required`, and the set-up routes still open. An authenticator of your own
  can keep a refusal the same way. Such a session is neither a guest nor signed in, so an address
  with an answer for each (`RouteDef::on_guest_or`) refuses it with the same error in place of the
  guest's page, and the sign-in and sign-up pages of `AuthPages` send it on to the set-up page, as
  signing in does, in place of a form that would sign it in again.
- The development install of `@navree/nuxt` and the `e2e/mcp-sdk` test harness take glob 14.0.7
  (GHSA-qxr8-q827-836c) and cross-spawn 7.1.0 (GHSA-ghv9-86vm-4v8m); none of the published
  `@navree/*` packages depends on either.

## [1.7.0] - 2026-11-27

### Upgrading

- Every Navree crate now uses `navree::datetime` (`navree-datetime`) in place of `chrono`, and `chrono`, `humantime` and `object_store` are gone from the dependency tree. Nothing stored or sent on the wire changes: PostgreSQL binary values, MySQL `DATETIME` / `DATE` / `TIME`, SQLite text, BSON milliseconds and Extended JSON, serde JSON strings, GraphQL scalar names, OpenAPI schemas, cookies and signed URLs keep their exact 1.6.0 bytes. Run `navree upgrade` in your app's root (or `navree upgrade --check` first to preview) to rewrite imports, types, constructors and method calls in place (`chrono::DateTime<Utc>` -> `navree::datetime::Timestamp`, `NaiveDate` -> `Date`, `NaiveTime` -> `Time`, `NaiveDateTime` -> `DateTime`, `DateTime<FixedOffset>` and `DateTime<Tz>` -> `Zoned`, `TimeDelta` / `chrono::Duration` -> `Span`, `Utc::now()` -> `Timestamp::now()`, `NaiveDate::from_ymd_opt(y, m, d)` -> `Date::new(y, m, d).ok()`, `Utc.with_ymd_and_hms(..).unwrap()` -> `Timestamp::utc(..).unwrap()`, `.timestamp()` -> `.as_secs()`, `.timestamp_millis()` -> `.as_millis()`, `.num_seconds()` -> `.as_seconds()`), and remove `chrono` from your `Cargo.toml` if nothing else in your app uses it. Where `navree upgrade` leaves a `// navree upgrade:` comment (for example, choosing between `zoned.add_days(1)`, which keeps the wall clock across a daylight-saving change, and `zoned + Span::days(1)`, which adds 24 exact hours), pick the one you meant.
- In `navree-orm`, the `Timestamp` model trait is renamed `HasTimestamps` (`use navree::orm::HasTimestamps;`), so `navree::datetime::Timestamp` never collides with it. `navree upgrade` rewrites the import and impls.
- Cloud storage settings and sign-in ways for `s3`, `gcs` and `azure` disks are unchanged (`storage.disks.*` and every `AWS_*`, `GOOGLE_APPLICATION_CREDENTIALS` and `AZURE_*` environment variable work as in 1.6.0). If you wrote a custom storage driver or fault wrapper of your own, implement `navree::storage::store::Store` (`Meta`, `Object`, `Upload`, `StoreError`, `MemoryStore`, `PrefixedStore`), as `plugins/godam` now does.
- `rust_xlsxwriter` is updated to 0.104 (`XlsxError` is `#[non_exhaustive]`), and `navree-sheets` counts Excel's 31-unit sheet-name limit and 32,767-unit cell-text limit in UTF-16 code units rather than Unicode scalar values, so text with emoji or supplementary-plane characters never exceeds Excel's limit while splitting only on character boundaries.

### Added

- `navree-datetime`, re-exported unconditionally as `navree::datetime`: Navree's own date, time and time-zone foundation crate (`#![forbid(unsafe_code)]`, years -262,143 to 262,142), providing `Timestamp`, `Date`, `Time`, `DateTime`, `Offset`, `Zone`, `Zoned`, `Span`, `Weekday`, `Month`, `Disambiguation` (`Compatible`, `Earlier`, `Later`, `Reject`) and `Precision`. It carries the compiled IANA time-zone tables and standing rules moved down from `navree-time`, ISO `Display`, RFC 3339 and RFC 2822 formatting and parsing, chrono-compatible `strftime` formatting/parsing and compile-time `pattern::check`, leap-second `:60` input handling, serde serialization, and feature-gated glue for SQLx (`sqlx-postgres`, `sqlx-mysql`, `sqlx-sqlite`), `async-graphql` and `bson`, verified byte for byte against golden suites recorded from 1.6.0, with a new guide at `/docs/digging-deeper/dates-and-times/`.
- `navree upgrade [--check] [PATH]` in `navree-cli`: a `syn` span-preserving codemod that moves an app's Rust files onto `navree::datetime` and `HasTimestamps` while keeping comments and formatting intact, flagging places that need a human choice between calendar and exact arithmetic.
- Public storage driver traits and in-house cloud drivers in `navree-storage` (`navree::storage::store` and `cloud::{s3, gcs, azure}`), built on the workspace's `reqwest` (`rustls` + `ring`), `hmac`, `sha2`, `ring`, `quick-xml`, `base64` and `percent-encoding`:
  - **S3 and S3-compatible stores** (`feature = "s3"`): Signature Version 4 header and presigned URL signing, static keys and session tokens, `AssumeRoleWithWebIdentity` (`AWS_WEB_IDENTITY_TOKEN_FILE` + `AWS_ROLE_ARN`), ECS/EKS container credentials, and IMDSv2 (with IMDSv1 only when `AWS_IMDSV1_FALLBACK` is set), multipart uploads with token refresh between parts, and `ListObjectsV2` continuation.
  - **Google Cloud Storage** (`feature = "gcs"`): service-account JSON keys (RS256 JWT assertions signed with `ring`), `GOOGLE_APPLICATION_CREDENTIALS` (service account or authorized user), Compute Engine metadata server tokens, V4 signed URLs (local key or IAM `signBlob`), and resumable multipart uploads.
  - **Azure Blob Storage** (`feature = "azure"`): Shared Key HMAC-SHA256 signing, Entra ID service principal (`AZURE_TENANT_ID` / `AZURE_CLIENT_ID` / `AZURE_CLIENT_SECRET`), workload identity (`AZURE_FEDERATED_TOKEN_FILE`), IMDS and App Service managed identity, `Put Block` / `Put Block List` multipart uploads, and account-key or user-delegation SAS URLs.
  - Shared conformance and signing vector suites across S3 (MinIO and RustFS), GCS (`fake-gcs-server`) and Azure (Azurite), with `plugins/godam` moved onto `navree::storage::store`.

### Changed

- `navree-contracts::Clock::now()` returns `navree_datetime::Timestamp`, and `FixedClock::advance` accepts both `Span` and `std::time::Duration`. Direct wall-clock reads across module services move onto injected `Clock` handles where available.
- `navree-time` delegates its compiled IANA zone tables and transition rules to `navree-datetime` while keeping `TimeModule`, `CurrentZone`, `LocalDay`, `DayRange`, `SendWindow` and holiday calendars, and all five civil-calendar implementations across the workspace consolidate onto `navree_datetime::civil`.
- Starter kit templates (`navree new` and `navree make:*`), `docs/` and all agent skills under `skills/` generate and teach `navree::datetime` directly, with no `chrono` dependency in newly generated apps.
- `docs/prologue/versioning-and-support.mdx` and `SECURITY.md` record the 1.7.0 date/time migration and state the minor-release compatibility rule from 1.7.0 onwards.

### Removed

- `chrono` (`RUSTSEC-2026-0543`), `humantime` (`RUSTSEC-2026-0542`) and `object_store` are removed from both `Cargo.lock` and `fuzz/Cargo.lock`, banned in `deny.toml`, and their temporary advisory exceptions in `deny.toml`, `osv-scanner.toml` and `fuzz/osv-scanner.toml` are dropped.

### Security

- In `navree-storage`, cloud credential endpoints validate loopback and link-local hosts strictly (preventing SSRF or credential leakage over non-HTTPS endpoints unless explicitly opted in), cap XML and token error responses, redact credentials from every error and debug representation, reject path-climbing (`..`) and control-character object keys before signing, and refresh expiring temporary credentials between multipart upload parts.
- In `navree-social`, `navree-oauth`, `navree-sso`, `navree-auth` and `navree-session`, external OAuth/OIDC `expires_in` values and CLI/ceremony spans use checked arithmetic, finite personal access tokens and database-stored TTLs clamp within 4-digit years (`<= 9999-12-31T23:59:59Z`) so SQLite `TEXT` comparisons and MySQL `DATETIME` columns preserve exact chronological order, SAML `xs:dateTime` timestamps require strict 4-digit UTC syntax, and SAML assertion and JWT-exchange anti-replay cache TTLs round up past subsecond truncation.

## [1.6.0] - 2026-11-26

### Upgrading

- An Apple or Android app whose hand-over `callback` is a custom scheme (`custom_scheme = true`) meets one more page: after the person signs in, the site asks before the sign-in leaves for the app, and the code comes back when they press Continue (see Security). The app and its settings need no change. A test of your own that drives the hand-over through the sign-in pages posts that page's form (`POST /auth/app/confirm`) before it expects the callback.

### Added

- Each release makes the Android client as Maven packages, `com.navree:navree-native` and `com.navree:navree-push-fcm`, at the release's version: each with its POM, its sources jar and its javadoc jar, the library carrying the runtime core for `arm64-v8a` and `x86_64`. They are attached to the release as `navree-android-<version>.tar.gz`, a Maven repository in a folder that an app can name in its `settings.gradle.kts` as it is (`packages/android/scripts/maven-package.sh`). The release publishes them to Maven Central once the namespace, the signing key and the environment's secrets are set up (`packages/android/README.md` says what that takes); until then it says in a notice that they were not published.
- Each release makes the Windows client as NuGet packages at the release's version: `Navree.Shell`, which an app references, and the seven libraries it stands on, `Navree.Core` carrying the runtime core's DLL for `win-x64`. They are attached to the release in one file, `navree-windows-<version>.zip`, which an app can unpack and name as a package source (`packages/windows/scripts/pack.ps1`). The release publishes them to nuget.org once the API key and the environment are set up (`packages/windows/README.md` says what that takes); until then it says in a notice that they were not published.
- In a Navree Native app, the sign-in page of `AuthPages` starts a passkey sign-in in the system's own sheet. A client that lists `passkey` and `passkey_options` among its capabilities, of a site with passkeys on and an app of the client's family that shares them (`credentials` under `auth.apps`; for an Apple app, `https://<rp_id>` among `auth.passkeys.origins`), gets the sign-in page as a screen, with the `passkey` device call on the link to the passkey page. Every other native client gets the page in its web view as before, and a browser's page is not changed. An app whose build opens the sign-in page in the system's sign-in session never asks for it, and is offered no call. The call's two routes are `POST /sign-in/passkey/native/options` and `POST /sign-in/passkey/native`: the result is taken with a ticket sealed for the session, the call and the route, good once; the assertion must answer the challenge that session asked for; and it is then checked as the passkey page's own route checks a browser's (`AuthService::passkey_call_options`, `AuthService::login_with_passkey_call_session`). That challenge is kept with a mark of its session, so `POST /sign-in/passkey/verify` and `POST /api/auth/passkeys/login`, which name no session, refuse an assertion over it and leave it unused; their own challenges belong to no session, as before. A sign-in by another way on the same session forgets a challenge left waiting.
- In a Navree Native app, the sign-in page of `AuthPages` offers Sign in with Apple to an app on Apple's systems and Sign in with Google to an Android app, where the client lists `platform_sign_in` and `navree-social` (feature `session`) is set up to take the provider's token from an app (`social.providers.*` and an app under `auth.apps`). The button starts the system's sheet and posts its token to the routes `navree-social` already has, `POST /api/auth/social/{provider}/native/nonce` and `.../native/session`. A module says the sheets it takes with `ProviderSheets` (`ProviderSheet`, `SheetProvider`) in `navree-auth`.
- In `navree-ui`, a control says what a tap starts on the device of a native app with `Button::native_call` and `Element::native_call` (`NativeCall::passkey_sign_in`, `NativeCall::provider_sign_in`, `NativeThen`, `NativeProvider`), and `native_client_with(feature)` answers the native client that asks, when its app has a device feature. A call is written only for a client whose app lists its feature (for a passkey, `passkey_options` too) and only with paths on the site's own origin; a browser's page does not change. A page drawn in `AuthLayout` is read as a screen (the form's column) where a control on it carries a call for the client that asks, and stays the web view's otherwise.
- Navree Native's runtime core asks the server for a passkey's options before the system's sheet, as it does a confirmation's challenge, and hands them to the client with the call. The Android client makes its passkey request from those options, and the Apple client lists `passkey` among its capabilities in a build signed with the origin as an associated domain. Both list the new capability `passkey_options` beside `passkey` (`navree_native::device::PASSKEY_OPTIONS_CAP`), which says the build shows the sheet with the options the server gives. A server writes a passkey call only for a client that lists both, so an Android build of 1.5.0 or earlier, which lists `passkey` and took the options' address for the request, keeps getting the sign-in page in its web view.
- Sign-in through the browser for Windows apps. `auth.apps.windows.<name>` lists a Windows app for the sign-in hand-over of `navree-auth`: `package_family_name` for a build installed from a package (a build is known by it whatever the case of its letters), `app_id` for a build that runs from a folder (one of the two, or both), and a `callback` that is a link on the app's own scheme (`com.example.orders:/signed-in`). The app opens the person's browser at `GET /auth/app/sign-in?platform=windows`, the person signs in on the site's own pages, and the one-time code comes back on the app's scheme and is exchanged with the app's PKCE verifier, as for Apple and Android apps. Any program can register a scheme, so a Windows app is handed a sign-in only when the person says so: after the sign-in the site shows "The Windows app ExampleOrders_8wekyb3d8bbwe wants to sign in as Simran Kaur (simran@example.com)", and the code leaves on Continue. A Windows app never gets a sign-in the browser already had: there the person is asked first, is signed out and signs in again for the app. A callback that is `https`, `http` (a port of the machine too) or on a scheme a browser or Windows opens itself stops the boot, and so does an id two apps name. The shell document names the callback to a Windows client, which a module's `NativeShellPart` now sees as `NativeFamily::Windows` and no longer as `Other`.
- Navree Native for Windows (`packages/windows`) signs people in through the browser. An app that says its own scheme (`PlaceOptions.Scheme`) tells the core it has a sign-in session: a link to a sign-in address (`ShellOptions.SignInPaths`) or a control that asks for a session opens the person's browser, and what comes back on the app's scheme is taken only for the sign-in the app opened, on the callback that sign-in named and with its `state`. A package declares the scheme in its manifest, and a build that runs from a folder registers it for the person as it starts and names itself by `ShellOptions.AppId`. An app with no scheme takes no part. The sign-in comes back on the scheme and no other way: the client listens on no port, and its type for a return on a port (`LoopbackReturn`) is removed. A link to a page of the app that arrives on the scheme while a sign-in is open still opens that page.
- `navree native:doctor` checks a Windows app of `auth.apps` (the id a build names itself by, a callback on its own scheme, an id named once), and `--platform windows` asks about Windows alone.

### Changed

- In `navree-micro`, the NATS transport refuses a `ws://` or `wss://` server in `micro.url` as it connects, with an error that says so, where the URL was dialed as plain TCP and failed. When `micro.nats.tls.ca` or a client certificate is set, or a server is given as `tls://`, a server that offers no TLS fails with a TLS error that names the server, before any handshake (async-nats 0.53).
- In PostgreSQL, when neither the database URL nor `PGUSER` names a user, the user is the operating system's login name, as with libpq (sqlx 0.9.1). With sqlx 0.9.0 it was `anonymous`.
- In `navree-mail`, CSS inlining applies the rules whose selector uses `:has()`; a rule with such a selector was left out before (css-inline 0.25).

### Fixed

- In `navree-ui`, on a phone a `NavigationMenu`'s items are as wide as the list and no wider, and a panel drawn in the page is no wider than its item. The stacked list was allowed to wrap, which makes each item as wide as the widest thing in it, and a panel's width limit comes from the window (26rem, or the window less a margin), which is right where it opens over the page; drawn in the page, in a list narrower than that, the panel and every item with it ran past the list's edge.
- In `navree-ui`, a `DateTimePicker` that can be cleared shows the whole of its date and its time at every width. Its two boxes shared a line wherever 16.5rem was free, the room a date and a time take beside one button each; with the clear button in each box as well, the date and the time were cut in a column from 16.5rem to about 20rem wide, a form on a phone among them. A box now counts the room of its clear button (1.75rem) and of a time's seconds (1.5rem) before it shares the line, and the time box goes under the date box where the two don't fit.
- In `navree-ui`, a link that a browser follows by loading the whole page (`data-ui-noboost`) is a plain link to a native client. It was held to be behaviour with no native meaning, so a page with such a link went to the client's web view.
- In `navree-auth`, a person who signs in on the sign-in pages to hand the sign-in to an app is handed to the app. The pages answered Navree UI's runtime with the address that finishes the hand-over (`/auth/app/finish`), and the runtime fetched it: the fetch used up the one-time hand-over, so the browser never opened the app's callback, and with a callback on the app's own scheme the person saw `invalid_hand_over` and the app heard nothing. The sign-in pages now send the browser itself to that address, and the address answers only the browser's own navigation: asked by a script's fetch, the runtime, a native client, a page loaded ahead of a click or a frame, it changes nothing and answers `403`, and the hand-over waits for the browser. A sign-in page of your own that posts its form with a script goes to `next` with a navigation (`location.assign`), not a fetch.
- In Navree Native for Android (`packages/android`), a file field that does not keep the place takes a Matroska or WebM file that holds sound alone (`.mka`, a `.webm` with no video track). It was refused as a video the device cannot rewrite, by its first four bytes. The file is now read whole: when it reads cleanly and every track is audio it is taken, with every tag, title or name that names a place or holds coordinates, every attached file and what a blanked part still held overwritten in place, so the sound does not move; one with a video track, or one that does not read cleanly, is refused as before.

### Security

- Navree needs sqlx 0.9.1 and, for Navigator, rusqlite 0.43, which take the SQLite they bundle to 3.54.1 and fix RUSTSEC-2026-0459 in the SQLite bundled before: opening a database file together with a `-wal` file that someone else wrote no longer returns stale memory. `cargo update -p sqlx -p libsqlite3-sys` brings it to an app.
- In `navree-navigator`, the check that keeps `navree mcp` to databases on this machine judges the server SQLx connects to. It reads a PostgreSQL URL with the parser SQLx uses, where it read the text by hand: a `host` or `hostaddr` parameter with a percent-encoded name, a host followed by `#`, and a URL with a tab or a line end in it could each pass as local and be read from another server. It also judges what SQLx takes from the environment: sqlx 0.9.1 connects to the address in `PGHOSTADDR` whatever host the URL names, and a URL that names no host follows `PGHOST`. Without `--allow-remote-database`, a PostgreSQL URL is refused when any of these names a server that is not `localhost` itself, a loopback address or a Unix socket (a name that only ends in `.localhost` is no longer taken for this machine), and the message names the variable when it is one. The connection is then made from the URL that was judged, held to the host and the address the check found.
- In `navree-navigator`, a database password is not shown however the URL is written: one with a `#`, `?` or `/` written as it is, a `password` parameter cut short by `#` or `&`, and a value that is no URL at all (a libpq `key=value` string) could appear in `app_info` or in an error, and `navree-config` masks the same forms in `config:show`. Without `--allow-remote-database`, a SQLite file named as a network path (`\\server\share\...`) is refused before it is looked for, and `describe_schema` does not ask the app for its migrations when the app's own `database.url` is not on this machine.
- In `navree-auth`, a sign-in is handed to an app whose callback is a custom scheme only when the person says so. Any app on the device can claim a scheme and open the hand-over's start address itself, with a PKCE challenge of its own; once the person had signed in, the code went to whichever app held the scheme, and that app held the verifier. The site now answers such a sign-in with a page that names the app and the system the settings list it under ("The Android app com.example.orders wants to sign in as Simran Kaur (simran@example.com)", with "Continue only if you opened com.example.orders yourself"), and issues the code on Continue, for the sign-in the page was shown for and no other. The page a signed-in browser gets before it signs in again names the app the same way and says the same line. This holds for an Apple or Android app with `custom_scheme = true` and for every Windows app; an app with an `https` callback is handed its sign-in as before.
- In Navree Native, the key the runtime core gives a client for the person signed in (`app.user.key`, and a snapshot's `person`) can no longer be made from a guess of who the person is. It was a plain SHA-256 of the id the server names the person by, or of their name and email when it names them by none: a small sequential id was found by counting, and one person had the same key in every app. Each client now makes a secret once for its install (32 random bytes: on Android in a file no backup takes, on Apple's systems in a Keychain item of its own that never leaves the device, on Windows in a protected file beside what is kept), keeps it through a sign-out, and gives it to the core in its configuration (`secret`). With it the key is `k2:` and the HMAC-SHA-256, under that secret, of the app's origin and the id (or the origin and the name and email): one person keeps one key at every start of an install, two accounts never share one, and a key read in one install or at one origin names nobody in another. A secret that is not hex, or is shorter than 32 bytes, is a configuration the core does not start with. What a client kept under the key of the release before stays the same person's: a client that still keeps a plain key says so (`old_key`), the core then says beside the person what their plain key was (`app.user_was`), and when that is the key kept, nothing is taken away and the new key is kept in its place (on Windows the reminders that wait for the person move to it too); and for as long as the client says so, a snapshot that names its person by the plain key is still put back for that person alone, and after that for nobody. A client that gives the core no secret is given the plain key as before.

## [1.5.0] - 2026-11-24

### Added

- `navree native:init` writes the project of the app's Apple client in `apple/`: an iPhone and iPad app and a Mac app sharing one bundle id, on the Swift package `navree-swift`, as an XcodeGen `project.yml` with the app's code, an asset catalog, signing that runs with no team and a team's signing with each system's entitlements. The name, origin, bundle id and team come from the flags or the app's settings (`app.name`, `app.url`, `auth.apps.apple`), and the package is pinned up to the next minor version of the `navree` in `Cargo.lock`.
- Each release makes the Apple client as a Swift package of its own: the runtime core built for iPhone, the iOS simulator and the Mac, attached to the release as `NavreeCore.xcframework.zip` with the package that downloads it (`packages/apple/scripts/swift-package.sh`), and committed and tagged in the package's repository (`packages/apple/release/update.yml`, once its repository and the variable `SWIFT_PACKAGE_REPO` are set up).

### Fixed

- In `navree-ui`, a `Carousel`'s previous and next buttons stand beside the track, in room the carousel keeps for them (`--carousel-room`, 2.25rem at each end), and no longer cover the start of a slide: left and right of the track, the other way round in a right-to-left page, and above and below it in a vertical carousel. The room is there from the first paint, so the slides don't move when the buttons show, and is not kept where no script runs.
- In `navree-ui`, a `DataTable`'s column menus, its Columns picker and its view menu open at their buttons the first time they are opened. A popup as wide as its content was placed from the widest it may be (22rem) and then drew narrower, so one that only says "Hide column" landed 11rem short of its button, at the table's edge in a narrow one; the second opening was right. A popup is now measured as it lies once placed.
- In `navree-ui`, the theme menu is never wider than what holds it. Its width comes from the window (22rem, or the window less a margin), which is right where it opens over the page; drawn in the page, in a box narrower than that, it ran past the box's edge.
- In Navree Native's runtime core, a server whose native shell names nobody, while its answers name the person signed in by id, no longer makes the app reload for ever and show nothing. The shell is held to the person its answer names, so that person's pages are shown, and a page for nobody still ends the session.
- The system app's native shell names the app and, at its foot, the person signed in, with their name, their email and signing out, so an app signed in to it keeps what it holds for them and asks for its push token.
- In Navree Native for Apple (`packages/apple`), on a Mac: the window under an item in the menu bar closes on a second click on the item and takes the keyboard while the app in front stays in front; a screen with no commands of its own leaves no empty menu named for it in the menu bar; and a window with a sidebar waits for its first screen before it chooses two columns or three, instead of drawing two and replacing them.

### Security

- Navree needs url 2.5.9, which fixes RUSTSEC-2026-0592 in 2.5.8: the origin of a `blob:` URL nested in another no longer recurses until the stack overflows. `cargo update -p url` brings it to an app.
- Navree needs cookie 0.18.3, which fixes RUSTSEC-2026-0594 in 0.18.2: the nonce of a private cookie comes from the operating system, so two processes forked from one never encrypt with the same nonce. `cargo update -p cookie` brings it to an app.

## [1.4.0] - 2026-11-19

### Upgrading

- `Zone::tz()`, `Zone::local()`, `CurrentZone::now()`, `From<Zone>` and `navree::ui::charts::ReportZone` now use `navree::time::Tz` (with offset `navree::time::TzOffset`) in place of `chrono_tz::Tz`, and `chrono-tz` is no longer in the dependency tree. Replace `chrono_tz::Tz` imports and type annotations with `navree::time::Tz` (or `navree_time::Tz`), parse zone constants by name (`"Asia/Kolkata".parse::<Tz>()?`, whose `FromStr` error is `navree::time::ZoneError`, or `Tz::UTC`; `Debug` formats `"Asia/Kolkata"`), and replace `chrono_tz::TZ_VARIANTS` with `Tz::all()` (which also yields `"Factory"`, still rejected by `Zone::parse`). On `DateTime<Tz>::offset()`, drop `chrono_tz::{OffsetComponents, OffsetName}` imports: `base_utc_offset()`, `dst_offset()` and `abbreviation() -> &'static str` (no longer `Option`) are inherent on `TzOffset`, and `tz_id()` is `offset.tz().name()`. To pass `Tz` to `navree::ui::charts::Report`, enable `time` on `navree-ui` (or on `navree`, already in `full`).
- If an app uses a community plugin split across two crates (for example `my-plugin` and `my-plugin-core`) and `my-plugin-core` has a plain module that registers app-wide policies, HTTP layers, model hooks on other crates' models, framework command names, app-only providers, framework or colliding exported providers, or colliding jobs or configuration sections without the app importing `my-plugin-core`'s module itself, that module now acts for the plugin and is refused at boot: import the shared module directly from a module of the app (or move the app-wide registration into an app module) to make the grant explicit.
- The `navree` command now handles `plugin:add`, `plugin:remove`, `plugin:list`, `make:plugin` and `make:component` itself; an app's own commands of those names are no longer forwarded.
- `ExtensionFile::__new` verifies its 12-hex-digit hash against the file's bytes, and `UiGate` checks contributed `Control` names (`<namespace>.<name>`) and concrete types at boot. Recompile extensions built with `extension_script!` / `extension_sheet!`, and give each contributed field control a distinct dotted name under your module's or plugin's namespace.

### Added

- `navree plugin:add` installs a plugin: it adds the crate (or turns on a first-party package's feature), wires its module above `// navree:modules`, appends its settings' names to `.env.example`, and writes its suggested grants (and, for a Navree UI component, its page sources commented out) where the owner reads them. A plugin's manifest in its `Cargo.toml` is checked against a fixed grammar first; the install either completes or changes nothing. A community crate's code runs only with `--publish-config`.
- `navree plugin:list` and `navree plugin:remove`; `navree check` warns about an installed plugin nothing wires, and `plugin:list` and `navree check` warn when a dependency names its library like a `navree` crate.
- `navree make:plugin` writes a plugin crate, and `navree make:component` writes a Navree UI component of your own.
- Three worked examples of plugins in the repository, built from the public API only and installed with `navree plugin:add --path`: a notice board (`plugins/notices`) that uses every extension point, a mail transport (`plugins/dakiya`) over the app's HTTP client, and a storage disk driver (`plugins/godam`) that passes the disk conformance suite, alongside six new Plugins guide pages (`writing`, `resources`, `drivers`, `ui-components`, `testing`, `releasing`) and the `navree-plugins` agent skill.
- `navree-time` now carries its own compiled IANA time zone tables (`navree::time::Tz` and `TzOffset`, generated from unpacked `tzdata` sources with `cargo xtask tz-tables`, including standing daylight-saving rules past the last historical change), replacing `chrono-tz` across `navree-time`, `navree-schedule` and `navree-ui`.
- `ModuleBuilderAuditExt` (`m.audit_sink::<S>()`, `m.audit_sink_value(sink)`, `m.audit_sink_factory(factory)`) in `navree-audit` lets a module of the app add extra audit sinks beside `AuditModule`'s database log (or without `AuditModule`) so every audit entry and committed `Uow` change record reaches each sink.
- In `navree-kernel`, a plain module of a second crate (such as a plugin's `-core` crate) that names no plugin and is imported only by modules acting for community plugins now acts for the first such plugin in import order, appears under that plugin in `navree plugins`, and is held to all plugin rules; `Box<dyn Module>` and `Pin<Box<dyn Module>>` now implement `Module` and preserve the inner module's concrete type for plugin attribution.
- In `navree-ui`, `ControlField` gains `id`, `label`, `placeholder` and `described_by` setters, `FieldControl` and `Control` gain `parse_error` for custom parse-failure messages, `FieldSpec` gains `secret(bool)` for runtime-described forms, and `ReaderWords` gains `value` for localized table-cell refusals.
- The `navree-native-windows` agent skill covering WinUI 3 / Fluent 2 placement by window width, Mica chrome, locked covers, the virtualized `DataTable`, photo and video location stripping, WebView2 rules, MSIX vs unpackaged presence, and a screenshot checklist.

### Changed

- Navree's 31 optional packages (`navree-ai` through `navree-workflows`) now name themselves first-party plugins in plain, `from_config` and `for_root` forms and carry `[package.metadata.navree.plugin]` so `navree plugins` lists them and `navree plugin:add` and `config:publish --plugin` work with them without changing how an app wires them; a package patched to a version other than `navree-kernel`'s is no longer recognized as first-party and fails the boot in its reserved namespace.
- Updated `sqlparser` to 0.64, `resvg` to 0.50, `skrifa` to 0.50, `harfrust` to 0.16, and the Rust, fuzzing, JavaScript and GitHub Actions dependencies, with supply-chain diff audits for the updated Rust crates.

### Fixed

- In `navree-kernel`, `navree-config` and `navree-queue`, modules from different crates may no longer claim the same `ModuleId` (`KernelError::DuplicateModuleId`); unexported providers of community plugins stay out of app-wide lookups, and community plugins may no longer export a provider key that another module provides (`KernelError::PluginExportsProvider`), export a framework crate's provider type (`KernelError::PluginExportsFrameworkProvider`), or register a command under any framework command name; duplicate jobs and configuration sections registered by helper or second-crate modules acting for a community plugin fail the boot; `"mongo"` is reserved as a plugin namespace; a module acts for a first-party plugin only by its own type; and `NamespaceReserved` and `NamespaceTaken` address the app's owner.
- In `navree-access`, `navree-ai`, `navree-ui`, `navree-helm`, `navree-settings` and `navree-sheets`, permissions and subjects carried as values on agent tools, sidebar links, Helm links, cards and custom pages, settings groups, and sheet imports and exports are now checked at boot against community plugins' namespaces alongside route and handler declarations; rules kept from a community plugin's policy preserve the policy's own `.because(..)` text (`{words} (policy {P} of plugin {name})`).
- In `navree-workspace`, a model a community plugin scopes to workspaces (`m.workspace_scoped`) must name its subject under the plugin's namespace; in `navree-orm`, a community plugin's global scope on another crate's model is refused before process-wide strict-mode settings are installed; in `navree-realtime`, channel patterns registered by modules acting for no community plugin are tried before community plugins' patterns regardless of module order; in `navree-mcp`, `navree-graphql` and `navree-grpc`, a community plugin's `m.map_error` on another crate's error type is refused even without `HttpModule`; and plugin boot refusals outside `navree-kernel` state why a module acts for the plugin.
- In `navree-ui` (server) and `plugins/geo`, `ExtensionFile::__new` verifies its 12-hex-digit hash; `UiExtension::keeps` refuses address, navigation, submission, key and genui attributes; `Element::extension_call` drops dot-segments, percent-encoded slashes, backslashes and control characters; head sheet scanning skips text outside tags and stored markup; `UiGate` checks contributed `Control` names and concrete types at boot; secret fields omit values when drawn across every widget and mask overlapping, trimmed and normalized values with `"••••"` in refusals while omitting `{name}_country` from echoed values; error pages and refused form pages at fresh addresses stay fresh via isolated probes; `PagePolicy` refuses numeric, hex and octal IPv4 origins (outside local development loopback), splits backslash authorities and attributes plugin-module sources to their plugin; and `plugins/geo` refuses backslash or control bytes in tile addresses and serves `/geo/reverse` over `GET`.
- In `navree-ui` (browser runtime), the seal on a plugin component's owned body and on a plugin island's body also removes `iframe`, `frame`, `object` and `embed` elements, scrubs hooks and form ownership on the body itself and on foreign-document nodes, keeps sealed `id` and `data-key` attributes out of page lookups and morphs, retries failed seal setup, seals bodies added during or after `mount`, seals replaced plugin island bodies before `update` regardless of load order, and prevents fields or file drops inside stored or sealed markup from driving surrounding inline-edit cells, composers or upload areas; `ownModule` allows only root-relative toolkit modules; `ui.call` drops answers that arrive after a navigation; `ui.get` begun after its element left sends nothing; a feed updates `data-ui-after` before `ui:swap`; a plain page does not adopt toasts from a fresh page; and a failed lazy tree branch retries only when opened again.
- In Navree Native's runtime core, hold a locked blank cover over the app after any sign-in through a way in (including multi-step and HTML sign-in flows) or when an answer on the app's origin names another person, cancelling armed screen timers, clearing prior messages and fetching or showing no screen underneath until a shell answer names who signed in; retry failed post-sign-in and post-foreground shell requests automatically and from the cover's retry action; clear `app.user` and destination badges to `null` from a session's end until a shell answers; empty live web screens under a cover; avoid premature shell fetches on `401` answers that carry a sign-in cover; cover the app when a session ends with a way in on another origin or without a cover of its own; and align person identity and `app.user.key` equality across core and clients so two accounts never share a key and a person's key never drifts from their snapshot owner.
- In Navree Native for Apple (`packages/apple`), present locked sign-in and shell-waiting covers as opaque full-window overlays across iOS, iPadOS and macOS (hiding macOS sidebars while keeping window titlebar controls, transitioning cleanly from open sheets or tasks without UIKit dropping the cover, and tearing down web views underneath until the cover clears); answer web `<input type="file">` fields on same-origin frames through `WKUIDelegate`'s open-panel hook on macOS 10.12+ and iOS/iPadOS 18.4+ with the app's own picker, `PhotoPlace`, `FilmPlace` and refusal notes while blocking file drops and file pastes anywhere in the document and switching `<input type="file">` off with explanatory words where no open-panel hook exists; verify JPEG, PNG and HEIC container structure and Exif IFD tags before keeping any photo or lossless rewrite, refuse unreadable or non-JPEG/PNG/HEIC pictures with actionable guidance, strip PNG compressed profile chunks and trailing bytes after `EOI`, prepare photos and films off the main actor while showing fields as busy, export films without location metadata via `AVAssetExportSession` unless `keep_location` is set, and ignore synthetic script clicks on links.
- In Navree Native for Windows (`packages/windows`), render locked sign-in and waiting covers as full-window opaque surfaces with navigation, search, tray destinations, Close and `Escape` dismissal off, blank secondary windows while a locked cover stands, and close covered WebView2 pages immediately; keep reminders scheduled while nobody is named from ever reaching a previous or unnamed person, and check the native shell endpoint before showing a due reminder after `PlaceOptions.ReminderSilence` (15 minutes by default); disable file pickers (including browser-level file-chooser interception and Shadow DOM), programmatic picker APIs, file drops and file pastes inside WebView2 fallback pages with an inline explanation; and strip location metadata, embedded artwork EXIF and non-zero padding boxes while shifting `stco`, `co64` and `saio` offsets on MP4, M4V, MOV and 3GP uploads unless `keep_location` is set, sending clean videos byte for byte and refusing containers or telemetry tracks that cannot be cleanly stripped.
- In Navree Native for Android (`packages/android`), run every deletion of web-stored site data with the cookie store emptied before and after (restoring only cookies set by the client's own requests) while refusing service-worker requests to held-back or wiping origins; present locked covers as full-window surfaces without a Close button on phones and tablets, hiding underlying screens and navigation from sight, TalkBack and hardware keyboard focus and taking down web views underneath while preserving storage when the same person returns; remove location metadata and zero non-zero tombstoned padding boxes on ISO and QuickTime videos (remuxing video and audio tracks alone when non-media tracks are present and re-checking with `MediaMetadataRetriever`), refusing containers whose location cannot be cleanly removed unless `keep_location` is set; and answer top-level app-origin `WebChromeClient.onShowFileChooser` requests with the client's own picker and `PickedFiles` checks via an unexported read-only `ContentProvider` while blocking web file drops and file pastes.

## [1.3.0] - 2026-11-18

### Upgrading

An app with no plugin other than the framework's own packages boots and registers as in 1.2. What to
look at when you update:

- Sign-in links and codes mailed before the upgrade no longer sign in. A person asks for a new one.
- During a rolling upgrade, add a module's custom telemetry events and a registered notification
  channel only once every process runs 1.3: a 1.2 process cannot read a telemetry event of type
  `custom`, or a `notify.send` job whose `via` is `registered`.
- `Channel`, `CacheStoreKind`, `QueueDriver`, `SmsDriverKind` and `WhatsAppDriverKind` serialize as
  their name in every format. A value 1.2 wrote in a binary format such as bincode or postcard does
  not read back in 1.3. JSON, TOML and the configuration read as before.
- Several types have new inherent methods, listed under Changed: `plugin`, `plugins`,
  `plugin_report`, `named`, `type_name`, `namespace`, `contributed`, `context` and the new items of
  `navree::ui`. If a trait of your own gives one of these types a method of the same name, call
  yours through the trait (`MyExt::plugin(m, ..)`), because Rust picks the inherent method first.
  The same holds for the new provided methods `Notification::to_channel` and
  `Notifiable::route_channel`.
- A glob import of `navree::ui::*`, `navree::contracts::*` or `navree::view::*` brings in new
  names. Where one of them meets a name of your own, import the one you mean by name.
- A tool that reads `introspect --json` or `check --graph` by position finds more entries: the
  commands `plugins` and `plugin:publish`, and one more provider for each module that takes a
  driver and for `WorkspaceModule`. Read the entries by name.
- `ConfigSection::schema()` reports the driver settings as `FieldType::Driver`, where it reported
  `Choice`, and the enums listed under Changed gain a variant.
- `Storage::new` refuses a disk whose driver is not built in. Let `StorageModule` build such a
  disk at boot.

### Added

- Plugins: a module names itself a plugin with `m.plugin(navree::plugin_info!())`. The boot checks
  each plugin's crate, version and namespace, and tells the framework's own packages from others
  by itself. `plugins [--json]` lists an app's plugins and what each module adds without starting
  the app, and `plugin:publish <plugin>` copies a plugin's templates, translations and files into
  the app's folders and writes its configuration sections, commented out. It checks every file
  before it writes one and refuses any path that could leave those folders or two files that would
  be one, so a refusal leaves nothing written; `--dry-run` shows what it would write.
  `config:publish --plugin <namespace>` publishes every section of a plugin.
  `navree::embed_locales!` works without the `i18n` feature. A plugin that is not one of the
  framework's own packages may not answer the app's errors, build the shell of its error pages or
  register the panel's staff policies; a dashboard card renders only an `.html` template.
- Plugins ship templates, translations and static files. `m.plugin_templates(navree::embed_templates!("views"))`
  embeds a folder of templates in the plugin's binary under its namespace (`announcements/list.html`);
  a file of that name in the app's template folders (`resources/views/announcements/list.html`)
  still wins. `m.locales(navree::embed_locales!("locales"))` adds a plugin's Fluent files after the
  app's own, whose message wins; the message ids of a plugin that is not one of the framework's own
  start with its namespace, and a plugin needs no `i18n` feature. `i18n:publish <plugin>` copies a
  plugin's translations into `i18n.dir`. `AppSheet`, `AppFont`, `AppImage` and `IslandScript` take
  `.namespace(..)` and are then served as `{namespace}.{name}`.
- `ClientModule` (`navree::plugin::ClientModule`) makes a client crate a module in a few lines:
  `ClientModule::<T>::new(name).options::<O>().connect(..)` reads section `O::KEY` at boot (or
  takes the options in code with `for_root`), builds the client once and exports it as `T` and
  under its name; `.health(..)` adds a readiness check and `.shutdown(..)` a hook at graceful
  shutdown. With `.plugin(navree::plugin_info!())` the module belongs to the plugin whose crate
  defines the options type.
- `FallibleLayer` (`navree::http::FallibleLayer`) puts a tower layer whose service can fail, such
  as `tower::timeout::TimeoutLayer`, on `AppRouter::layer`, `Endpoint::layer` and
  `Router::route_layer`; the service's error answers as a 500 through the app's `m.map_error`
  mappings, in any `LayerSlot` but `Edge`, which sits outside error rendering.
- `m.mount(Mount::new("/khata", service).authenticated())` serves any tower service under a path
  prefix inside the app's pipeline: request id, context, client address, session and CSRF,
  authentication, the mount's access check on every request, throttle, timeout and body limit.
  The service sees the rest of the path, as received, below `/`. A 4xx it writes goes out as
  written; a 5xx with no body or a short plain-text one takes the app's error shape, its text
  logged, never sent. A mount without an access declaration, a prefix under `/_`, and a prefix
  that a route or another mount reaches fail the boot. A request with an `Upgrade` header or
  `CONNECT` never reaches the service: the mount answers it 501. With `.methods(..)`, a method
  the list leaves out is the router's 405, as for a route; `HEAD` runs the `GET` answer when
  `GET` is listed, and `OPTIONS` is a 204 with `Allow`. `routes` lists mounts.
  `use navree::plugin::prelude::*;` brings `m.mount`.
- `TonicService` (`navree::grpc::TonicService`) serves a tonic server built elsewhere, such as a
  crate's generated `DealsServer`, through `GrpcModule` with the authentication, access checks,
  guards, deadline and unit of work of a `#[grpc_service]` method, checked before the server
  reads a message. A method without a declaration of its own or a service default is refused
  with `PERMISSION_DENIED`, and a service with no declaration fails the boot, as does a method
  declared under another name than the one the generated server trait spells (`GetDeal` for
  `get_deal`). `use navree::plugin::prelude::*;` brings `m.tonic_service`.
- Links in the sidebar from any module: `m.nav_item(ShellNavItem::new(..))` (`navree::ui`), drawn by
  a shell built with `Shell::contributed()` after its own groups, each only for readers who hold its
  permission, decided on the server for every request, app-wide or in the request's workspace.
  `GET /_navree/ui/navigation` answers the same links as JSON, and exists only when a module adds
  one. A link whose address is not a path of the app stops the boot.
- Helm takes links and dashboard cards from any module: `m.helm_nav(HelmLink::new(..))` and
  `m.helm_widget(HelmWidget::new(..))`, each shown only to users who pass its check; a card's data
  is read only for them.
- Modules describe their permissions with `m.permissions(&[Permission::new(..)])`
  (`navree::contracts`, also `navree::plugin::Permission`); `permission_catalog` lists them and
  `access:explain` prints a permission's description. Describing a permission grants it to nobody.
  A plugin's permissions and its own subjects' permission prefixes start with its namespace, and
  its namespace may not be another module's permission prefix. A plugin that reads a configuration
  section outside its namespace is warned about at boot. Without `AccessModule` the permissions
  modules describe are not checked, and a route cannot require one. The roles that already hold
  every permission hold a plugin's too: a workspace's owner, an organization's owner in each of its
  workspaces, the app's super-admin role and any role granted `all.*`; a role granted `all.read`
  holds every plugin's `read` permissions.
- `navree::http::RequestWorkspace`: the workspace a request names, resolved without entering it;
  `WorkspaceModule` provides it.
- Drivers by name: a module registers a driver under a name of its own for each driver kind, with
  `m.cache_store`, `m.queue_store`, `m.session_store`, `m.backplane`, `m.mail_transport`,
  `m.disk_driver`, `m.sms_driver`, `m.whatsapp_driver`, `m.search_engine` and `m.ai_provider`, all
  through `navree::plugin::prelude`, and the kind's setting takes that name: `cache.store`,
  `queue.driver`, `session.store`, `realtime.backplane`, `mail.transport` (also in a failover's
  list and in `mail.transports`), `storage.disks.{disk}.driver`, `notify.sms.driver`,
  `notify.whatsapp.driver`, `search.engine` and `ai.providers.{name}.driver`. The driver reads its
  own settings from the table named after it (`cache.{name}`), or, for a disk or an AI provider,
  from that disk's or provider's table as its module runs with it, whether the module read it from
  the configuration or was given it in code; a registered backplane needs `realtime.secret`, as
  Redis does. `m.notification_channel`, from the same prelude, adds a delivery channel instead: a
  notification lists it with `Channel::named("..")`, renders its message with `to_channel`, and
  the notifiable gives its address with `route_channel`. A name that is not a lower-case letter
  followed by up to 63 lower-case letters, digits or `_`, a registration under a built-in name,
  one name registered by two modules and, where a driver's settings sit below the kind's section,
  a name equal to a key of that section (`cache.prefix`, `notify.push`) fail the boot, naming the
  registration method and the module, whichever driver is selected. A setting that names a driver
  no module registers fails the boot too, listing the names that are known (a bare
  `mail.transport` name that no module registers as a mail transport keeps
  `unknown mail transport (expected ..)`, and so does a bare built-in type such as `smtp`); a
  notification that lists a channel no module adds fails that delivery, which is recorded as
  failed. `config:check` reports the same problems of the registrations and of the setting each
  kind reads, in the same words, without booting the app. It reads the names in a failover's list
  and in `mail.transports` only as the `mail` section is read, where an unknown one is
  `unknown mail transport (expected ..)` as at boot; it does not check the registration of a
  notification channel, a registration that takes the name of a key of the section of a module
  given its options in code, or a driver's factory: only the boot does. `config:schema` lists the
  built-in and registered names of `cache.store`, `queue.driver`, `session.store`,
  `realtime.backplane`, `notify.sms.driver`, `notify.whatsapp.driver` and `search.engine`. A
  factory's error is shown as it wrote it in the boot error, so it must not contain a secret from
  the driver's settings. A factory that asks the app for the service its driver is being built
  for (`Storage` for a disk driver, `Cache` for a cache store), or for one built on it, fails the
  boot, naming the driver and the cycle. The new public traits `DiskDriver`, `AiDriver` and `ChannelDriver`
  describe a disk, an AI provider and a notification channel, with `DiskUpload`, `OpenedFile`,
  `DiskDriverError`, `RegisteredDisk`, `AiCapabilities`, `AiDriverRequest`, `AiTool`,
  `AiDriverAnswer`, `AiDriverChunk`, `AiDriverStream`, `AiEmbedRequest`, `AiEmbedAnswer`,
  `Channel::named`, `Channel::from_name` and `Delivery::Registered`; `DriverName` and
  `DriverContext` are in `navree::plugin`. A registered AI driver brings its own HTTP client, and
  `AiModule` builds registered AI drivers also with `ai.fake = true`, so a provider table that
  names a driver no module registers fails the boot in tests too. `CustomEvent` is a telemetry
  event a module names itself (`TelemetryEvent::Custom`, of kind `EventKind::Custom`;
  `EventKind::EVERY` lists all twenty kinds, `EventKind::ALL` still the nineteen); an event whose
  name is not two or more lower-case words joined by `.` is not delivered, and the registry logs a
  warning the first time it sees the name.
- Components of your own in Navree UI. A struct with `navree::ui::component_methods!` and
  `component_node!` is a component as the toolkit's are, and `navree::ui::kit` checks it against the
  toolkit's rules (`kit::problems`, `assert_component`, `assert_control` and `stored_twin`). A
  `UiExtension` names a component's script and stylesheet under a namespace. With the facade's
  `ui-extension-files`, `extension_script!` and `extension_sheet!` read and hash the files when the
  crate compiles, and scope the stylesheet, so a plugin's stylesheet applies only inside its
  components: a sheet names an element of the page in `url()` only by an id under its namespace
  (`url(#geo--glow)`), takes no `inherit` on the properties that name things across the page, and
  sets `all` only to `initial`, `unset` or `revert`. The macros live in the new crate
  `navree-ui-ext-macros`, which only an app with that feature compiles. `Element::extension`,
  `extension_with` and `extension_call` name the files on an element: the page links the stylesheets it names (those in table rows and replies too), and a new
  runtime module mounts the script, seals what it draws and lets it call only the routes the server
  named (browser contract 1). A page with a plugin's island (an `IslandScript` built with
  `.namespace(..)`) loads that module ahead of the islands module, which has it seal the island's body
  before the island's script is imported and imports no such script it could not seal; an app's own
  island is not sealed. `GET /_navree/ui/ext/{file}` serves the files of an app that
  contributes one. `navree::plugin` names `UiExtension`, `ExtensionFile`, `FieldControl`, `Control`,
  `ControlCx`, `ControlField`, `EditedValue`, `PageSources`, `Directive` and `PagePolicy` for a
  plugin's modules.
- A form field of your own: a `FieldControl`, drawn with `#[form(control = ..)]` on a field of one
  value in a derived form, `Widget::Control` in a described one and `EditCell::control` in a table.
  Its server check runs where the toolkit reads a form with the app (`Submit`, wizard steps given
  the app's language, drafts read with `Draft::read_for`, `EditedValue::read` and `check_controls`)
  and can read the app's configuration through `ControlCx`; `decode`, `Draft::read` and
  `TestView::submit_as` run it with no app, and `navree::http::Form`, `Json` and `Query` don't run
  it. A control whose value is a secret says so with `FieldControl::secret`, and a field drawn by a
  control under a password's name is one too: a refused form never shows it again,
  `Rejected::values` never gives it back, a wizard never keeps it, and the control is drawn with no
  value. `EditedValue` refuses what `Submit` refuses before it reads a value: a post from another
  site, a body that is not a form, and a `GET`. A control's ids take the form's prefix
  (`FormView::id_prefix`) as the other fields' do.
- The page policy, `ui.policy`: an app allows image, media, connection and font sources for a
  plugin by its namespace (`ui.policy.allow.geo.img_src`), and WebAssembly with one switch; a plugin
  says what it needs with `PageSources`, and the boot says what was asked and what was allowed.
  Script, style, worker and frame sources cannot be allowed. With nothing allowed, every answer
  keeps the toolkit's policy.
- `View::fresh` and `AppPage::fresh`: in an app with a UI extension, a plugin's island script or an
  allowed source, a page that must start clean is entered and left by a full page load, keeps the
  toolkit's policy, and no answer it gives is drawn into another page. The sign-in and account
  pages, the OAuth consent page, Helm and Lighthouse are fresh, and the log names a page or a reply
  that sends a password field outside one.
- `Page::assert_no_policy_violations` (navree-browser) fails when a page reported a content security
  policy violation.
- A plugin that is not one of the framework's own packages grants nothing through the framework's
  registration APIs. A module that acts for it (one that names it, a module of its crate, or a
  generic module that only plugin modules import, such as the one `AccessModule::for_policy` makes;
  a module passed as a reference or in a `Box` or a `Pin` is read as the type inside, and a trait
  object as its trait) stops the boot
  when it registers a policy with a rule on a subject that is not the plugin's or on `all` (a rule
  that only a real user brings out is left out at every ability build and logged at
  `navree::security`); registers a subject named outside the plugin's namespace
  (`announcements.Announcement`), or a subject with a permission prefix outside it, whatever crate
  its type is in; configures a module of another crate; provides a permission check, the route
  authorizer, the authenticator, a sign-in strategy, the workspace gate, where native clients sign
  in, the clock, an observer of every commit or of every MongoDB commit, the sink of the audit
  records, the realtime backplane, the ORM's model event fake, the options of access, workspaces,
  authentication or Helm, or the app's shell; adds a layer for every request (a service with
  `MicroModule` and no `HttpModule` refuses it the same way, before the layer wraps a message
  handler); decides who works as staff in Helm; answers the app's errors with pages, an error shell
  or an `m.map_error` of an error type of another crate (a service with `MicroModule` and no
  `HttpModule` refuses that mapping too); authorizes a realtime channel outside its
  namespace, the namespace alone included; scopes a subject that is not its own to workspaces;
  registers a global scope or a model hook on a model of another crate; or registers a command
  named like one of the framework's own (`check`, `help`, `list`, `introspect`, `plugins`,
  `plugin:publish`, `--help` and `-h`). The app registers the plugin's piece from a module of its
  own, and that line is the grant. The refusal of a plugin's audit sink says an app has one sink: a
  plugin's is for an app that has no other, and cannot be used beside navree-audit's `AuditModule`.
  The plugin's namespace is its own too. A plugin whose namespace is the first word of a permission
  that a module of the app describes, or of the permission prefix of another module's subject,
  stops the boot. Under a plugin's namespace a handler of the app (a route, a mount, a message
  handler, a gRPC method, an MCP tool, resource or prompt, a GraphQL field) may require a
  permission the plugin describes and check a subject registered as the plugin's; any other name
  there stops the boot, in a service with `MicroModule` and no `HttpModule` too, and the text says
  both ways out. What the app's routes require is read with the server's own options, so a second
  provider of `HttpOptions` in the app does not leave them unread. A channel pattern of the app
  whose first segment is a plugin's namespace stops the boot as well: the app names the channel
  outside the namespace, or leaves it to the plugin's own pattern. `automations` is a
  reserved namespace. A module that acts for a plugin keeps its UI extensions, static files and
  island scripts under the plugin's namespace, and a module of the app takes `app` or a namespace
  that no plugin and no part of the framework keeps. Each refusal names the plugin, most name the
  module, and most say what to do; those for a configured module, a provider, a hook and a command
  also say why a module that does not name the plugin acts for it. The rules hold a plugin to what
  it declares; they are not a sandbox, and a crate linked into the app runs with the app's rights.
- `access:explain` and `GET /api/me/abilities` name the plugin of each rule its policy wrote: the
  rule's `reason` is the policy and the plugin.
- Navree Native: an Apple client for iPhone, iPad and Mac is in the repository under
  `packages/apple`. It draws the framework's screens with SwiftUI and runs the example apps on
  simulators and on a Mac. It is a preview: no package is published, and nothing has run on a real
  device.
- Navree Native: a Windows client, in C# on .NET 10 and WinUI 3, is in the repository under
  `packages/windows`. It draws the framework's screens with Windows' own controls and its own data
  table, charts and health kinds, brings a screen up to date in place when an answer changes it,
  and is built with the `dotnet` command alone. It is a preview. Sign-in through the browser is not
  available on Windows yet: an app signs people in with its own sign-in page inside the app.
- Navree Native: the Android, Apple and Windows clients draw a form's file field and colour field
  themselves, so a form that holds one is a native screen and no longer a web page. The Android,
  Apple and Windows clients take a chosen picture's place out before it is sent unless the field
  keeps it; a picture that cannot be cleaned is refused with words.
- Navree Native: the runtime core gives the person signed in a key (`app.user.key`), made from the
  id `X-Navree-Person` names, or from the person's name and email when no id is named. When
  somebody else signs in with no sign-out between (a session ran out, or the server ended it), the
  Android, Apple and Windows clients take away what they kept for the person before, before the new
  person sees anything, also when the app was closed in between.
- Navree Native: the Android client lays a list whose rows can be moved lazily. Only the cards near
  the window are drawn, whatever a lane holds, and a card can be moved by dragging, from its
  handle's menu, by a keyboard and by a screen reader's actions.
- `cargo xtask native-models` writes and checks the protocol's models for Kotlin, Swift and C#.

### Changed

- `introspect --json` gives each module its `type` and lists the plugins under `plugins`; its
  `commands` list includes `plugins` and `plugin:publish` unless a module of the app registers a
  command of that name, which then runs instead, so a tool that reads the commands by position
  finds two more entries before the app's own. `help` lists the two among the built-in commands, so
  its first column is wider.
- An app with `CacheModule`, `QueueModule`, `SessionModule`, `RealtimeModule`, `MailModule`,
  `StorageModule`, `NotifyModule`, `SearchModule` or `AiModule` lists one more provider of that
  module in `check --graph` and `introspect --json`: the one the boot builds to check the drivers
  modules register, whether or not a test replaces the module's service (`ChosenBackend` for the
  cache, which also builds a registered store once; `CheckedStores` for the queue and the
  sessions; `CheckedBackplanes`; `TransportRegistrations` for mail; `CheckedDrivers` for storage,
  notifications and AI; `CheckedEngines` for search). A tool that reads a module's providers by
  position finds one more.
- Six inherent methods are new on existing types: `ModuleBuilder::plugin`, `AppContext::plugin`,
  `AppContext::plugins`, `AppBuilder::plugin_report`, `ModuleId::named` and `ModuleId::type_name`.
  An app whose own extension trait gives these types a method named `plugin`, `plugins`,
  `plugin_report`, `named` or `type_name` no longer reaches it with method syntax, because Rust
  picks the inherent method first: call it through the trait (`MyExt::plugin(m, ..)`).
- `config:publish <section>` writes through the same checked writer as `plugin:publish`: a section
  key that is not a safe file name, or a link in the file's place, is refused, also with `--force`,
  and an existing file is replaced by a rename instead of being written through. Its usage line and
  description name `--plugin <namespace>`.
- Two modules that use one name say so at boot: an embedded template or a static file with
  different content, a job name (also for one job type registered in two modules) and a
  configuration section read by two types each log a warning (`config:check` lists the section
  too). The boot fails instead when one of the two modules belongs to a plugin that is not one of
  the framework's own; for a static file it also fails when one of the two is under a plugin's
  namespace and comes from a module that is not one of the framework's own plugins. Which one is
  used does not change. A module that replaces a template of a module it imports is now an `info`
  line (in 1.2 it was a `debug` event), except a module of a plugin that is not one of the
  framework's own: that is a warning when the template is another plugin's, and fails the boot for
  any other template while the plugin's version is the one rendered. It is not when the app has a
  file of that name in a template folder (the name letter for letter), or a module of the app
  registers the template after the plugin's module, with the plugin's text or its own; an `info`
  line then says so. A module of the app is one that acts for no plugin: it names none, is in no
  crate that a plugin of the app names, and is not a generic module that only plugin modules
  import. `i18n:publish validation` writes through the same checked writer as
  `plugin:publish`: a link in a file's place, or in the place of one of its folders, is refused,
  and a file that `--force` replaces is replaced by a rename; its usage line names `<plugin>`, and
  the text for an unknown name lists the plugins that ship translations. `AppSheet`, `AppFont`,
  `AppImage` and `IslandScript` have a new inherent method `namespace`: an app whose own extension
  trait gives them a method of that name calls it through the trait (`MyExt::namespace(sheet, ..)`).
  Their `Debug` output now has a `namespace` field. A glob import of `navree::contracts::*` or
  `navree::view::*` brings in the two new extension traits, so an app's own `ModuleBuilder` method
  called `locales` or `plugin_templates` is ambiguous there. One listener type subscribed to one
  event in two modules registers one job name twice, and now logs the job warning.
- A module of a plugin that is not one of the framework's own keeps to the plugin's namespace in
  what it registers for the app's templates and documents: a template it registers with
  `m.templates` starts with the namespace and a slash (or is exactly the name of a template that a
  module it imports registers, which the replacement rule decides); a template under the namespace
  may not stand beside a template of the app with the same name but for its extension, unless the
  app has the plugin's name too; its `m.view_environment` may only add filters, tests, functions
  and globals whose names start with the namespace and an underscore; and its
  `m.document_files` paths are under the namespace. Each refusal fails the boot, names the plugin
  and the change, and says what to do instead. Replacing a document file of a module it imports
  follows the template rule, with a file in a `documents.templates` folder or a later module of the
  app as the ways out. A module that replaces a document file of a module it imports with other
  contents, and is not a module of a plugin that is not one of the framework's own, now says so in
  an `info` line (in 1.2 nothing was logged); the later module's file is still the one used. Two
  modules of an app that embed one document file path with different contents now log a warning at
  boot; the later module's file is still the one used. The app's own modules, the framework's
  packages and first-party plugins register as before.
- `Shell::contributed` is a new inherent method: an app whose own trait gives `Shell` a method named
  `contributed` calls it through the trait (`MyExt::contributed(shell)`).
- `AppShell::context` is a new inherent method: an app whose own trait gives `AppShell` a method
  named `context` calls it through the trait.
- An app with `WorkspaceModule` lists one more provider and export, `dyn RequestWorkspace`, in
  `check --graph` and `introspect --json`.
- Helm warns at boot about a custom page whose template is not an HTML one (a `.txt` or `.md`
  template prints values as they are); the page still renders. A page of a plugin that is not one
  of the framework's own packages renders only an HTML template, and one that names another stops
  the boot.
- A driver setting (`cache.store`, `queue.driver`, `session.store`, `realtime.backplane`,
  `notify.sms.driver`, `notify.whatsapp.driver`, `search.engine`, a disk's `driver` and an AI
  provider's `driver`) now reads any lower-case name, and a name no module registers fails the
  boot, naming the setting, the method that registers one and the names that are known, never the
  value, where it failed as the configuration was read. A value that is not such a name fails as
  the configuration is read, as before, with a message that lists the built-in names and never
  repeats the value. Values that worked before read, print and
  boot as before, and so does a table of one key that is a built-in name
  (`cache.store = { memory = {} }`), which never selects a registered driver. `config:check` reads
  `search.engine` trimmed and in lower case, as the boot does. `config:schema` describes
  `cache.store`, `queue.driver`, `session.store`, `realtime.backplane`, `notify.sms.driver`,
  `notify.whatsapp.driver` and `search.engine` as built-in names or a registered one, with
  `x-navree-register`, and `ConfigSection::schema()` reports them as `FieldType::Driver`, where it
  reported `Choice`.
- `mail.transport`, the transports of a failover and `mail.transports` take the bare name of a
  registered transport. A bare name reads as one only when a module registered a mail transport
  under it; any other bare name, the name of another kind's driver included, keeps
  `unknown mail transport (expected ..)`, and so does a bare built-in type such as `smtp`. A
  tenant's mail transport, from a request or a stored row, reads a registered name but cannot
  name a registered transport: saving or checking it fails, and `TransportConfig::build` refuses
  it. Reading a name never adds one.
- `CacheStoreKind`, `QueueDriver`, `SessionStoreKind`, `BackplaneKind`, `TransportConfig`,
  `DiskConfig`, `SmsDriverKind`, `WhatsAppDriverKind`, `Channel`, `Engine`, `EventKind`,
  `TelemetryEvent`, `Delivery`, `FieldType` and `ConfigError` gain a variant (they are
  `#[non_exhaustive]`). A `Registered` selector that holds a built-in name is that built-in:
  `Engine::Registered` holding `memory` is `Engine::Memory`, as `CacheStoreKind`, `QueueDriver`,
  `SessionStoreKind`, `BackplaneKind`, `SmsDriverKind`, `WhatsAppDriverKind` and `Channel` do.
- `Notification::to_channel` and `Notifiable::route_channel` are new provided methods: a type that
  also implements another trait with a method of that name in scope must call it through that
  trait.
- `Channel`'s error for a name it does not know is now ``unknown notification channel `{name}` ``,
  where it said `unknown variant`, and for a text that is not a name at all a message that lists
  the built-in channels without repeating the text. A name is a channel only when a module adds a
  channel under it, so the name of another kind's driver gets the same error. The notification preference routes
  answer it as they answer any other bad value, with status 400 and the code `validation_failed`,
  the text under `errors.preferences`. A stored preference that names a channel no module adds
  keeps its other choices (the unknown one is skipped with a warning), and a held delivery of such
  a channel is dropped with a warning. A queued `notify.send` job that names a channel the
  worker's process does not know does not read: it fails with the same error.
  `notify.preferences.channels` and `notify.deferred.channels` name a channel a module adds only
  when written as a list: the comma-separated form of an environment variable reads the built-in
  channels only.
- `Storage::new` refuses a disk whose driver is not built in: only `StorageModule` builds a driver
  a module registers, at boot.
- `Interest::ALL` now includes `EventKind::Custom`, so a sink that takes every kind receives a
  module's custom events. A 1.2 process cannot read a telemetry event of type `custom`, or a
  `notify.send` job whose `via` is `registered`, so during a rolling upgrade use neither until
  every process runs 1.3.
- `AiOptions::check()` still reports a registered driver's name as an unknown driver, and so does
  `Ai::new`; only the configuration and `AiModule` accept it. A provider table's `url` whose
  driver a module registers is not added to the hosts the built-in drivers' client may reach.
- `Channel`, `CacheStoreKind`, `QueueDriver`, `SmsDriverKind` and `WhatsAppDriverKind` serialize as
  their name in every format. 1.2's derive wrote a variant index in binary formats such as bincode
  or postcard, so a value 1.2 wrote in such a format does not read back in 1.3. JSON, TOML and the
  configuration read as before.
- New inherent items: `Element::extension`, `Element::extension_with`, `Element::extension_call`,
  `View::fresh`, `AppPage::fresh`, `EditCell::control`, `TestView::uses_extension`,
  `Uses::EXTENSIONS`, `Uses::EXTENSION_SHEETS` and `Page::assert_no_policy_violations`. An app whose
  own trait gives these types an item of one of these names reaches it through the trait.
- New names at the root of `navree::ui` (`UiExtension`, `ExtensionFile`, `Control`, `ControlCx`,
  `ControlField`, `FieldControl`, `EditedValue`, `EditRefused`, `Directive`, `PagePolicy`,
  `PagePolicyOptions`, `PolicySources`, `PageSources`, `kit`, and the macros `component_methods!`
  and `component_node!`; with `ui-extension-files`, `extension_script!` and `extension_sheet!`) can
  make two glob imports ambiguous where the name is used.
- `Widget` gains `Control`, and the `Form` derive's message for an unknown option lists `control`.
- The configuration section `ui.policy` and the provider `PagePolicy` show in
  `config:show --defaults`, `config:schema`, `check --graph` and `introspect --json`.
- The core runtime grows by 141 bytes gzip (12,939 to 13,080) and acts on a `ui:core` event whose
  detail is an object; `extensions-*.js` joins the toolkit's files; the tree module takes no
  children from a page that starts clean.
- In an app with a UI extension, a plugin's island script or an allowed source, the sign-in and
  account pages, the consent page, Helm and Lighthouse are entered and left by a full load, carry
  `data-ui-fresh-page` on the document's root element and the header `x-navree-fresh`, and their
  answers are not drawn into other pages' regions. An app with none of these keeps the pages,
  headers and navigation of 1.2.2.
- An app with no plugin other than the framework's own packages registers as in 1.2: policies,
  subjects, configured modules, providers, layers for every request, Helm's staff policies,
  error mappings, realtime channels, workspace scopes, global scopes, model hooks and commands work
  for every module as before. An app that adds a plugin keeps its own registrations too, but one
  that uses the plugin's namespace as its first word stops the boot: a channel pattern, a
  permission the app describes, a subject's permission prefix, or a permission or subject of a
  handler that the plugin does not describe or register, such as `chat.support` beside a plugin
  named `chat`. Name it under another word in the app, use a name the plugin describes, or remove
  the plugin.
- `plugins` (and the `plugins` of `introspect --json`) lists, under a plugin, every module that
  acts for it: a module that names it, a module of its crate, and a generic module that only
  plugin modules import, such as the one `AccessModule::for_policy` makes for its policy.
  `config:publish --plugin` publishes the sections of those modules too, and the checks of
  templates, documents, static files and island scripts, of permissions, of error pages and of
  Helm's staff policies hold them to the plugin's rules. When the checks refuse the app, `plugins`
  prints the listing before the refusals.
- A module that acts for a plugin and imports a configured instance (`for_root`, `from_config`) of
  a module of another crate is a boot error. In 1.2 the same two modules gave `ConfiguredTwice`
  when the app configured the module too, and otherwise the configured instance replaced the
  app's without a word.
- `KernelError` (it is `#[non_exhaustive]`) gains the variants `PluginConfiguresModule`,
  `PluginProvidesAppOnly`, `PluginCommand` and `PluginHooksModel`.
- Navree Native: in the Android client a keyboard's Tab goes through a window in the order a person
  reads it (on a phone the top bar, the content, the bottom navigation; on a tablet the
  navigation, the top bar, the content), and Shift+Tab is the mirror.
- The Native clients workflow works out what a push changed and runs each client's jobs only when
  what they are for changed; pull requests and pushes to main run them all.

### Fixed

- Helm reports the real error when the app's templates cannot be built. It used to stop the boot
  saying the app needs `ViewModule`, although the app had it.
- A lazy region whose fetch failed stayed marked busy (`aria-busy="true"`), so a screen reader was
  told to wait for content that was not coming. A region that fails now drops the mark as it shows
  the failure.
- A morph could take an element inside a kept element, such as an island's body, for the page's
  own element with the same id or `data-key`: a field an island's script drew with the id of the
  form's own field took that field's place, and the page's own was removed. What is inside a kept
  element below the element being morphed now stays in it; a kept element itself still moves whole.
- A feed that adds or drops rows, and a tree that draws the items of a branch or the next page of a
  list, now send `ui:swap`, as a lazy list does. What the new rows and items bring that starts on a
  swap, a chart or a component of your own, starts at once instead of at the next swap of something
  else, and a component in a dropped row leaves.
- Components of your own: a body that a morph adds to a mounted component, or puts in place of its
  body, is sealed at once, also while the script is still loading, and the script's helpers search
  it. A form a library writes with the id the sealed fields name (`ui-sealed`) owns none of them.
  Every `meta`, `link` and `base` written into a body is taken out. `ui.call` and `ui.get` reach
  only route prefixes the server can write, so `/` alone or a prefix under `/_navree/` opens
  nothing. The answer of a call whose component has left the page is not applied and shows no
  toast, and a read is ended. A `ui.call` begun after its component's element has left the page
  sends nothing and takes no turn of the page's, so it does not overtake a navigation on its way;
  it resolves `{ ok: false, status: 0, data: null }` and shows no toast. A plugin's island keeps
  its seal when a morph puts another body in place of its body: the extensions module seals the
  body such an island has each time it scans the page, and an app's own island is still never
  sealed. `ui.call` takes `null` for its options. The browser contract now says
  what the seal does not stop, the refresh a written `meta` schedules or a request to a host the
  policy allows among it, and asks authors to escape data before a library writes it as HTML.
- Navree Native: what an app keeps for a person is no longer emptied by an answer that never
  reached the app (a proxy's or the server's own 5xx, 408, 413, 414, 429 or 431 that names nobody).
- Navree Native: an app decides in one place whether a write happened. A write counts as never
  made only when nothing was sent, when it was refused for its size before any handler ran, or
  when the app's own handler refused it; after anything else the app asks again instead of
  guessing, so a moved row or a sent form is never shown in a state the server does not have.
- Navree Native: a live part of a screen catches up when its stream spoke while the page was on
  its way or while the screen was under another.
- Navree Native: a runtime core that has stopped after a failure inside it says so with
  `"stopped": true`, so a client can offer a restart.
- Navree Native: a link on an app's scheme is a sign-in's return only for the sign-in that is
  open; any other link opens as a link.
- Navree Native: signing out of an Android app leaves nothing a page stored in the web view for
  the next person, on every system web view. Where the web view cannot delete all site data
  itself, the client removes each origin's service workers and caches, and shows no web page until
  that is done.
- Navree Native: a page shown in the Android client's web view can open a socket or start a worker
  only on the app's origins and the hosts the app names, whatever the page's scripts replace. The
  README says what the web view's rules cover and what the app's own content security policy must
  hold.
- Navree Native: the Android client shows a web page only with its guards in force. On a system
  web view too old for them a web region is not shown and the rest of the app works.
- Navree Native: an app tells the person when its runtime core has stopped and offers to start
  again (Android and Windows).
- Navree Native: signing out of a native app that has a push token no longer leaves a gap in which
  the app has not been told. The core says the session is ending at once
  (`{"t":"session_ending"}`), so a client can write down that a sign-out is owed and begin removing
  what it kept before the token's removal is answered.
- Navree Native: when a session ends, an Android app has the push service delete its token at once
  and keeps that deletion owed until the push service says the token is gone, also across a
  restart. A message that arrives meanwhile is not shown, and the notifications are taken away
  again when the removal is answered and when the token is gone.
- Navree Native: a client that signs out while the runtime core waits for the push token's removal
  is still told to forget the session, and an answer that redirects the removal ends the wait
  instead of being followed.
- Navree Native: on Android, the end of a session waits for the cookie store at most four seconds
  and stays owed until the store says its cookies are gone; a web page held back after a sign-out
  starts no new deletion when it is drawn again; and a deletion that begins while another runs
  takes its place, so the first to finish never calls the later one done.
- Navree Native: the device tests' job sees a skipped test. A skip that is not on the job's list
  fails it.

### Security

- A sign-in link or code works only while the account holds the address it was mailed to:
  changing the address ends the ones not used yet, and those mailed before the upgrade no longer
  sign in. A sign-in link, a code or an email verification link marks the address verified only if
  the account still holds that address when the mark is written; otherwise a verification link
  answers 403 `invalid_verification_link` and marks nothing.
- The web app that `navree new --ui next` and `navree new --kit` make uses Next.js 16.4.5, which
  fixes GHSA-mfr8-8qww-v76h in 16.4.3. An app made with an earlier version moves to 16.4.5 or later
  in its `web/package.json`.
- Mail over SMTP needs lettre 0.11.24, which fixes RUSTSEC-2026-0560 to RUSTSEC-2026-0565 in
  0.11.23: a reply forged after STARTTLS, a bare line feed that could inject an SMTP command, a
  panic on an empty `EHLO` line, and a quoted address sent to another mailbox, among them.
  `cargo update -p lettre` brings it to an app.

## [1.2.4] - 2026-11-15

### Fixed

- A live list the server drew while what it shows was still changing, such as an assistant's
  conversation drawn while the answer was being written, could stay as it was drawn when the list's
  script arrived after the live stream had opened: the finished answer never showed until something
  else changed. The live module now asks a list nobody has answered for yet again every 0.3 seconds
  for about six seconds, so the list fetches what it missed as soon as its script is there.
- Navree Native (preview): the store, inbox and board example apps name their person to the
  framework on every request (the board the team member a visitor views it as, the inbox the agent
  a visitor works as), so a native client keeps and restores a person's place on them. Before,
  their answers named nobody and a client restored nothing.
- The store, inbox and board example apps draw a not-found page inside the app's shell; the
  inbox's does so without counting its conversations.

## [1.2.3] - 2026-11-15

### Upgrading

- Navree Native (preview): a field whose `changed` sent its form to another address, made a
  request, opened an address or went somewhere now does nothing and reports it: such a thing needs
  a button the person presses. A change may still change what the screen shows and send its own
  form.
- Navree Native (preview): a native client puts a person back where they were after the system
  ended the app only when the server names the person by id (`x-navree-person`, which the
  framework's own sign-in sends). An app that signs people in its own way gives the framework its
  principal for that. The repository's three demo apps do not yet, so they start at their first
  screen.

### Added

- `Text::tone(Tone)` colours the words of a `Text` by what they mean: `Tone::Danger`,
  `Tone::Success`, `Tone::Warning`, `Tone::Info` or a `Tone::named` colour. It writes the
  `data-tone` a `Badge` reads, and the stylesheet draws it as the colour of the text and nothing
  else, taken from the tone tokens, on `Text::muted`, `Text::code` and `.inline()` text too, and
  winning over the colour of the look. `Tone::Neutral` writes nothing, and a `Text` with no tone
  is drawn as before. `Text::tone` is a new inherent method: an app whose own extension trait
  gives `Text` a method named `tone` calls it through the trait (`MyExt::tone(text, ..)`). The
  stylesheet every page loads gains two rules.
- `DataTable::without_columns_picker()` and `DataTable::without_density_switch()` leave the
  Columns picker and the Density switch out of a table's toolbar, for a small table whose toolbar
  is a search box. Without the picker the table draws the columns it starts with (every one not
  marked `hidden` and not taken away), whatever `cols` the address names, and has no "Hide column"
  item and no dragging a heading to a new place, since each writes `cols`; without the switch it
  draws the default density whatever `density` says. Neither parameter is read, or written into a
  sort, page, filter, detail, export or retry link, the bulk form's state or a saved view's, and
  the `TableQuery` is not changed: `visible_columns` and `density` still say what the address
  named. Both are new inherent methods: an app whose own extension trait gives `DataTable` a method
  of either name calls it through the trait (`MyExt::without_density_switch(table)`). A table that
  calls neither is drawn as before.
- `FormView::id_prefix(prefix)` puts the prefix and a hyphen before every id a form writes and
  every reference to one (the form's own id, each field's, a label's `for`, `aria-describedby`,
  `aria-labelledby`, the ids of a field's help and error, and those of the pickers, date and time
  pickers, phone fields, sliders and uploads it draws), so two forms of one
  type on one page, such as the same entry form in two dialogs, share no id. What a form posts is
  as it was, so the handler reads it as before; anything in the prefix but letters, digits, `-` and
  `_` becomes `-`, and a prefix with nothing left is none. `FormView::form_id()` says the id of the
  `<form>`, and `Rejected::id_prefix(prefix)` makes a refusal name the form with that prefix in the
  errors it answers the runtime with, and draw it in that scope on the page with no script. A form
  with no prefix is drawn as before. All three are new inherent methods: an app whose own extension
  trait gives `FormView` a method named `id_prefix` or `form_id`, or `Rejected` one named
  `id_prefix`, calls it through the trait (`MyExt::id_prefix(form, ..)`).

### Fixed

- `navree config:check --env <name>` reads `config/env/<name>.toml` in place of the file of the
  environment the app would pick, as a boot in that environment would, so a setting made only in
  `config/env/production.toml` is seen by `--env production` with no `APP_ENV` set.
- `navree make:model` looks at every file it would write before it writes the first, so a companion
  that already exists (the migration `make:module` made in the same second, for one) stops it
  before the model and the files ahead of it are written; it used to leave them, and the changes to
  the module, behind while saying that nothing was written.
- The Navree UI starter (`navree new --ui navree`) counts the day a new customer joins in the app's
  time zone (`time.default_zone`, set to `Asia/Kolkata` in `config/app.toml`, or the workspace's own)
  instead of a fixed 330 minutes ahead of UTC; it registers `TimeModule`, and the page takes
  `CurrentZone`.
- Navree Native: a failure inside the native core stops it for good and drops what it had queued;
  freeing the core during a call waits for the call.
- Navree Native: an answer past `MAX_BODY` (8 MiB), `MAX_NODES` (100,000, counting rows, items and
  points), `MAX_OPS` (1,000) or `MAX_ID` (256 bytes) fails as one that could not be read; an answer
  whose ops would take a screen past `MAX_SCREEN_NODES` (400,000) or ask more than `MAX_WORK`
  changes nothing, and what costs nothing in it (a toast, a move) is still carried out.
- Navree Native: a field's change may only change what the screen shows and send its own form to
  its own address; copying, another form, a request, a device call and going somewhere wait for a
  tap. A field whose `changed` did one of those now does nothing and reports it: it needs a button.
- Navree Native: mail, the dialler, messages and maps open only from a tap; a redirect or an op by
  itself opens only a web page; a `tel:` or `sms:` address leaves without the spaces of its number.
- Navree Native: nothing of a person is drawn or put back before this launch's shell names them: a
  kept shell draws the app's name and top-level destinations only; when the shell's request does
  not get through the bars stay and it is asked for again; a snapshot belongs to a person's id and
  keeps typed words only of kinds that are safe to keep. Restoring a person's place after the
  system ended the app needs the server to name the person by id (`x-navree-person`, which the
  framework's own sign-in sends).
- Navree Native: places, routes and covers are compared by origin and path; a share's and a
  passkey's addresses are whole addresses on the app's origin or left out.

## [1.2.2] - 2026-11-14

### Upgrading

- To see before upgrading whether the single sign-on change below affects your app, list the
  connections that have `allow_unverified_emails` on (on SQLite, MySQL and MariaDB, select
  `hex(owner_id)`):

  ```sql
  SELECT slug, owner_type, owner_id FROM sso_connections
  WHERE provisioning LIKE '%"allow_unverified_emails":true%';
  ```

  Those owned by a workspace or an organization stop creating accounts outside their verified
  domains unless you set `sso.tenants.unverified_emails = true`. Those owned by the app keep
  working, and the boot names them in an `info` line: check that your own staff made each one.

### Security

- A single sign-on connection owned by a workspace or an organization creates accounts only for
  addresses in its verified domains: a customer's connection with `allow_unverified_emails` no
  longer creates accounts outside its verified domains; set `sso.tenants.unverified_emails = true`
  to keep 1.2.1's behaviour. Connections owned by the app are unchanged, and people already linked
  through a connection keep signing in. The boot names every connection of a workspace or an
  organization that has `allow_unverified_emails` on, and a first sign-in it refuses answers 403
  `unverified_domain`, is audited as `sso.login_refused` and is logged (one line an hour per
  connection in each process). The `sso.tenants` section is new in this patch release so that an
  app can keep the earlier behaviour, and it is read also when `SsoModule::for_root` is used. A
  page that lets a workspace's administrators manage their connection sets the connection's
  `owner` itself and checks it before every change (see Single sign-on).

### Fixed

- A module given its options in code (`for_root`) is no longer reported for keys of a section
  nested in its own that is registered and read on its own, such as `auth.apps`, `notify.push`,
  `observe.tracing` or `sso.tenants`; `app.strict_config` no longer stops the boot on them. Other
  keys of the module's section are still reported.

## [1.2.1] - 2026-11-14

### Upgrading

Most apps upgrade with no change. These are the changes that can ask something of an app:

- A route that answers a region, a lazy tab or a lazy sidebar group answers with a `View` or with
  `pages::region_answer(node)`; an answer written another way is no longer drawn. The source of
  one is a path of the site: a whole address is refused, with a warning in the log.
- The route a form's file field sends its file to answers with
  `Received::into_keyed_response_for(&signer, owner)`, with `UploadOwner` as the owner; a key made
  with `file_key` is no longer taken by a form's file field.
- Rich text shown from the database sits inside an element marked `data-ui-stored`, and an
  `HtmlPolicy` that allows an attribute the page acts on fails the boot.
- A test that posts a Navree UI form with a cookie, in an app with no session layer, adds
  `sec-fetch-site: same-origin` to its request.
- A table's CSV export stops at 100,000 rows unless the query asks for more with `export_limit`.
- Social sign-in no longer links to a user whose own address is not verified: it answers 409
  `email_taken` until the address is verified.
- `AuthService::confirm_action` approves its action only and no longer counts as a recent sign-in
  for `#[recent_auth]`.
- An app with no configuration shows an error page's development details only with
  `PagesOptions::debug(true)`.
- Hand-over codes and call tickets issued before the upgrade are refused; a code lives a minute
  and a ticket a few minutes.

### Security

- Social sign-in links a provider account to an existing user by email address only when the
  provider verified the address and the user's own address is verified too. A user whose address
  was never verified is refused as an app set to `link_by_email = "never"` refuses it (409
  `email_taken`), and the refusal is audited as `social.link_refused`; once the address is
  verified, the next sign-in with the provider links. A user that a social sign-in created has a
  verified address when the provider verified it, and connecting a provider from a signed-in
  session works as before.
- The app sign-in hand-over hands over only a sign-in that came back with the hand-over's own
  `attempt`, for every callback: a sign-in made in that browser for anything else while the
  hand-over waits ends it with `400 invalid_hand_over`. A browser that was already signed in when
  the hand-over began gets a small page of the framework's own first ("<app> wants to sign in as
  <person>", Continue or Cancel), answered with `POST /auth/app/confirm`; Cancel sends the app's
  callback `error=access_denied`. Opening `GET /auth/app/sign-in` no longer signs the browser out:
  for an app with a custom-scheme callback, the browser is signed out only once the person
  continues on that page. The `attempt` and the confirmation's value work once, also for requests
  sent at the same time. One client starts 30 hand-overs a minute (`429` after that).
- The session an app gets from `POST /auth/app/exchange` keeps the time the person last
  authenticated in the browser session the code came from. After a sign-in made for the hand-over
  it ends when a "remember me" sign-in made at that time would; after a browser that was already
  signed in was confirmed, it ends when that browser session was due to end as the hand-over
  finished, at the latest (signing the browser out afterwards does not end the app's session). A
  confirmed hand-over's code is refused once that browser session has ended. The exchange asks
  the sign-in policies about the new `SignInMethod::AppHandOver { platform, app }`, and a
  connection that enforces single sign-on lets it through. A code issued before the upgrade is
  refused; codes live a minute.
- With an `https` `app.url` set, an `https` app callback (`auth.apps.*.*.callback`) on another host
  fails the boot. A callback's scheme is read in any case, so `HTTPS://` is an `https` callback.
  With `auth.apps.callback_page = true` (off by default) the site answers `GET` on the path of
  each `https` callback with an empty page (`Cache-Control: no-store`,
  `Referrer-Policy: no-referrer`) for a browser the system did not hand to the app.
- `AuthService::confirm_action` approves its action only: it no longer records the confirmation as
  the session's `authenticated_at`, so `#[recent_auth]` routes and refreshed tokens keep the
  sign-in time they had. `POST /auth/confirm` and `POST /auth/confirm/passkey` still step up.
- A request authenticated with a bearer access token carries the token's session (`sid`) as the
  principal's `session_id`, so call tickets and push devices are bound to that session as they are
  for a browser's.
- Call tickets (`SealedTickets`) are sealed with a key derived from the application key for tickets
  alone, so no other value sealed with the application key opens as a ticket. Tickets issued
  before the upgrade no longer redeem; they live minutes.
- A page carries the session's CSRF token masked afresh in every answer
  (`navree_http::csrf::page_token`): Navree UI's forms and post form, the auth pages, Helm's pages
  and native screens write a different string each time, and the session's check takes the token
  as it is or any mask of it, in the `_csrf` field and in both headers. The `XSRF-TOKEN` cookie
  still holds the token as it is. A form whose method is `get` writes no token.
- The UI toolkit's brotli for pages and ops answers follows the same opt-outs as the HTTP
  pipeline's gzip: a route with `no_compression`, a response with `Cache-Control: no-transform` and
  `http.compression = false` leave the body uncompressed (`navree_http::may_compress` is the rule
  both read). A `Reply` whose handler says `no-transform` keeps it when it is answered as ops or
  as a native envelope.
- A form's `Submit` (and a table's bulk form, a move, a grid order) refuses a post that carries a
  cookie, sends neither `Sec-Fetch-Site` nor `Origin`, and has no CSRF token the session's check
  compared and took (`navree_http::csrf::TokenChecked`); the appearance route, which takes no
  token, refuses one with a cookie other than its own. A post with no cookie is still taken, and
  so is one whose token the session's check took, as a test client or a native app sends it. A
  form compares the `Origin` as the session layer does (host and port) and, when the request
  carries its own scheme, the scheme too. In an app with no session layer, a test that posts a
  form with a cookie adds `sec-fetch-site: same-origin` to its request, as a browser sends it:
  the test client does not add it.
- A form's file field takes a file key only from the person it was made for, for a file directly
  in the folder of its own `Uploads`, as long as the file is still within that upload's size and
  kind limits. The route a field's upload sends its file to answers with
  `Received::into_keyed_response_for(&signer, owner)`, where `UploadOwner` (an extractor) is the
  signed-in person's id and nothing for a guest. `file_key_for` and `file_path_for` make and read
  these keys; a key from `file_key` is no longer taken by a form's file field, and the person
  chooses the file again.
- A form's file field stores the first file posted under its name; a later part under the same
  name is not stored. A part of a chunked upload sent while its upload is being finished waits for
  that, and the finished file starts with the first part as it was checked.
- `TableQuery::without_columns` and `only_columns` (and the same two on `BulkRequest` and
  `ViewPost`) take columns away from the person asking, for one request. A column taken away is
  not shown, not in the column menu, not filtered on, sorted by or searched, not in a saved view
  that is applied, not in a row's cells and not in the CSV export; a full-text search with a
  searched column taken away reads the columns left as plain text. `#[col(hidden)]` still only
  says how a column starts: the docs now say so.
- A table's CSV export writes at most 100,000 rows (`DEFAULT_EXPORT_ROWS`) unless the query raises
  the limit with `TableQuery::export_limit`, up to `MAX_EXPORT_ROWS`. A result cut at the limit says
  so in `x-navree-truncated`, and a result of exactly the limit does not. An export always goes on
  from the position of its last row and never pages by `OFFSET`, so a sort by a column of a joined
  table writes the file in the order of the key. The docs say to throttle the route that serves it.
- A sortable's list lock and rank renewal can be scoped to the caller's own rows: a `ListScope` of
  columns that must hold the caller's workspace or board, given to `Move::transaction_scoped`,
  `sortable::transaction_scoped`, `lock_lists_scoped` and `renew_ranks_scoped`. A key of another
  scope is then a list that isn't there, a renewal leaves the ranks of a same-named list of
  another scope alone, and a scope whose value is `None` holds the rows whose column is NULL. The
  existing calls are unchanged and take no scope. The drag and drop page says to make list keys
  unique per workspace or to use the scoped forms.
- An owner keeps at most 50 saved views of one table (`MAX_SAVED_VIEWS`): `save_view` refuses
  another with `TooManyViews` and writes nothing, and `ViewPost::refused` answers the form with the
  reason. The data table page says that an app with workspaces puts the workspace into the owner
  string, and shows it.
- An `HtmlPolicy` that allows an attribute the page acts on (`data-ui-*`, `data-genui*`, `form`,
  `formaction`, `formmethod`, `formenctype`, `formtarget`, `popover`, `popovertarget`,
  `popovertargetaction`, `command`, `commandfor`, `autofocus`, `accesskey`, `contenteditable`) is
  refused at boot, and the sanitizer drops these from rich text whatever the policy says.
- The UI runtime acts on no hook inside an element marked `data-ui-stored`, and an op, a command
  or a button that names an id never finds an element there, nor submits through a form there.
  `Markdown` carries the mark, and so does a record's HTML in Helm; wrap rich text you show from
  the database in it too. A code block's copy button, in a part marked `data-ui-own`, still works
  inside.
- The page's post form (`ui-post`) posts only for a button the toolkit drew for it, which the
  renderer marks `data-ui-post`, and a button in stored content sends no form.
- Every request of the UI runtime goes through one check: an address on another origin is refused
  before anything is sent, and an answer redirected to another origin is a failure (a page loads
  its own address for real). A region, a lazy tab or a lazy sidebar group whose source is not a
  `LocalHref` (or is `#`) has no source: it is drawn once and never fetched, and a poll, feed or
  stream given with it is left out. A whole address of the site's own
  (`https://example.com/fragments/kpis`) is refused like any other, so write the path; a source
  that is a whole address, of this site or another, is named in the log as a warning, once,
  without its query. A region is polled once a second at the most, whatever its `poll` says.
- Every `View` answers with `X-Navree-Page: 1`, and the UI runtime takes an answer into the page
  only when it carries it (the build is checked as before): a page without it loads for real, and
  a region's answer without it is not drawn. A region's source answers with a `View`, or with
  `pages::region_answer(node)` for a part of a page alone; Helm's menu counts and Lighthouse's
  overview region answer that way.
- A boosted navigation fetched before a write, a sign-out or another tab's change is fetched again
  rather than shown (twice at the most; then a page loads for real, and a link that redraws its
  region alone, such as a table's sort, draws what came); a navigation that began before a
  form's post never replaces the form's answer; a region's fetch begun on one page
  never lands in the next page's region of the same id; and a page dropped as overtaken adds no
  history entry.
- A table's selection kept in the tab is cleared when another person signs in, a palette's recent
  items are kept for the person signed in, so the next person in the same browser starts with none,
  and a page restored from the back-forward cache for someone else loads again.
- `Href::parse`, and `LocalHref::parse` with it, refuses an address that starts with white space
  of any kind, a control character or an invisible format character (`\u{3000}`, `\u{a0}`,
  `\u{2028}`, `\u{85}`, `\u{200b}`, `\u{feff}` and the like), which some clients trim and others
  don't, so every client reads the same site in an address. It refused a plain space there
  already. After its first character an address is kept as it is written, as before.
- `.attr(..)` on `Select`, `Combobox` and `MultiSelect` refuses `style`, `srcdoc` and `on*` and
  checks URL attributes, as it does on any element.
- The host shown beside a link to another site, in rendered Markdown and in an assistant's
  `Sources`, is read the way a browser reads the address: a backslash is a slash, any run of
  slashes follows the scheme, and a user name, a password and a port are left out, so
  `https:/\other.example` shows `other.example`. A link that leaves the site with no host to read
  still counts as off-site and shows no host in Markdown; a source like it is shown as its title,
  not as a link.
- A chart picture served with `ChartImage::respond` answers `Cache-Control: private, no-cache`
  unless the route sets another with `.cache_control(...)`, so a shared cache keeps no copy of a
  picture of someone's own data. It was `no-cache`.
- An app with no configuration shows the "Development only" details of an error page only when
  the code turns them on with `PagesOptions::debug(true)`: a build with debug assertions alone no
  longer does, since such an app cannot say it is not production. An app with a configuration is
  unchanged: on in a debug build, off in a release build, always off in `production` and
  `staging`.

### Added

- `pages::region_answer(node)` answers a region with a part of a page alone, and
  `pages::region_asked(&headers)` reads the region a request names.
- Navree Native: the Android client's `NavreeConfig` gains `also`, `pictureHosts`, `webHosts`,
  `screen` (`hidden_in_recents`, `no_capture`) and `filterObscuredTouches`;
  `navree_notification_lock_screen` (`nothing`) keeps the notifications the library draws off a
  secure locked screen; the library leaves its web view folder out of backups and device
  transfers; the client hands an answer's `cache-control` to the core.
- Navree Native: `native::Answer::cache` sets the `Cache-Control` of a written screen, and
  `navree_native::KEEP_HEADER` and `PERSON_HEADER` name the headers `x-navree-keep` and
  `x-navree-person`. Every native answer from a signed-in session carries `x-navree-person`.

### Changed

- `@navree/nuxt` asks for Nuxt 4.6.4 or newer (`nuxt` peer `^4.6.4`, the module's own
  compatibility check too): 4.6.3 has two advisories against `@nuxt/nitro-server` and
  `@nuxt/schema` that 4.6.4 fixes.
- The UI runtime sends a region's id percent-encoded in the `x-navree-region` header, whatever the
  id. A handler that reads the header itself reads it with `pages::region_asked`.
- Social sign-in fetches a provider's key set with no lock held on the cached key sets: a token
  signed with a key the cached set has is verified without waiting for a fetch that another token
  started, and the tokens that need a fetch share one, still at most once every 30 seconds for a
  key id the set lacks. How long a key set is kept is unchanged.
- Navree Native: a native app keeps a page on the device between launches only when the page was
  read with GET, answered with success, and its `Cache-Control` does not say `no-store`. Pages are
  `no-store` by default, so nothing is kept unless a page allows it with `View::cache("private,
  no-cache")`, or `native::Answer::cache("private, no-cache")` for a written screen. What is kept
  belongs to the person it was answered for (by id) or to a visitor, and is shown only after the
  app's shell has answered and named that same person. An app whose sign-in does not give the
  framework its principal keeps nothing for signed-in people.

### Fixed

- A chart picture put in a page with `ChartImage::svg_node` marked the ids of its drawing with the
  picture's tag, which holds the toolkit's version: the same drawing got other ids, and the page
  other HTML, with every release. The ids now come from the drawing and its size alone. A picture's
  `ETag` still changes with a release, since its pixels may.
- A region whose id is not in Latin letters (Gurmukhi, Devanagari) can refresh: a browser refused
  to send such an id in a header as it was.
- A table names its own columns with their table (the key, the order, the filters, the search,
  the version column, a bulk request's keys), so a table over a join with another table that has
  a column of the same name is not ambiguous, on a page, in an export and in a bulk action.
  `TableQuery::apply`, which is given no database, still writes each column as its `source` says.
  An export sorted by a column that holds no value in some rows writes every row once.
- Navree Native: the runtime core reads an address as it is written and never trims or repairs it.
  An address with white space around it, a control character, a backslash, a name before its
  host, a host that is not ASCII, or a path that starts with `//` once its dot segments are taken
  out leads nowhere.
- Navree Native: every address a client is asked to fetch, to stream from or to show in the web
  view is a whole address on one of the app's origins.
  `crates/navree-native-core/vectors/addresses.json` holds the addresses every client must read
  the same way.
- Navree Native: an address opens outside the app only when it is a whole `http` or `https`
  address or a `mailto`, `tel`, `sms` or `geo` one, and a newer app is offered only at an `https`
  address.
- Navree Native: the id of a region or a list may be in any script. The core writes it into
  `x-navree-region` percent-encoded and the server reads it back; a plain ASCII id is unchanged.
- Navree Native: the Android client checks every address it is handed against the app's origins,
  uses modern TLS only, and caps answer bodies, event-stream lines and pictures. A request it
  cannot build is answered as a failed request, and an effect that fails is reported while the
  rest are carried out.
- Navree Native: the Android web view keeps its page on the app's origins and loads what a page
  holds only from them and from `NavreeConfig.webHosts`; where the system's web view supports it,
  a document of any other origin is emptied before it runs; a page taken off the origins is shown
  as a failed screen; the web view recovers when its process ends.
- Navree Native: signing out on Android removes, in order, the page cache, the launch snapshot,
  the web view's data, cache, history and form data, the app's notifications, the cookies and the
  push token; the cookie store's cookies go only to the app's own origins.
- Navree Native: an Android app that shrinks its code keeps the core's native methods and the
  protocol's serializers.
- Navree Native: what an app keeps between launches is emptied on any write, a new build and a
  change of person; an error, a redirect or an answer to a post removes the kept page of its
  address; after a page in the web view or a return to the front nothing kept is shown until the
  shell has answered again.
- Navree Native: a whole address leaves the core percent-encoded as a browser sends it; every
  picture source reaches a client whole, as a `data:image/` source, or empty; an address that does
  not read is reported by its kind, scheme and host.
- Navree Native: a sign-in whose return says the person refused, with the sign-in's own state,
  ends quietly; a return with another state changes nothing; the shell's sign-in callback is used
  only when it is the app's own `https` link or scheme.
- Navree Native: a client descriptor value that is not a token is written percent-encoded in
  `X-Navree-Client` and read back; plain values are unchanged.

## [1.2.0] - 2026-11-13

### Added

- Navree Native, a preview behind the `ui-native-preview` feature: a `ui` app's pages answer a
  native client as well as a browser. A request that sends `X-Navree-Native: 1` and describes
  itself in `X-Navree-Client` gets the page as a tree of parts (a screen with a title and actions
  by role, lists, tables, forms, sheets, charts) for the system's own toolkit to draw, and the
  app's shell at `/_navree/native/shell`. A browser's pages are the same bytes with the feature on
  and off. A page with a part that has no native form yet is shown in the client's web view, and
  the answer says which part.
- Words a page says what its parts are with, each a field that writes no HTML: `Button::role`
  (`Role`), `Button::presented` and `Item::presented` (`Presented`), `Button::undoable`,
  `Button::standard` (`Standard`), `Button::reason`, `AppPage::actions`, `Sheet::footer` and
  `Dialog::footer`, `DataTable::row_opens`, a column's `role` (`title`, `subtitle`, `status`,
  `trailing`) on `#[col]`, and `native::only` and `native::web_only` for a part of one side.
- Navree Native UI (`navree::native::ui`): a screen written once in Rust for native clients, with
  builders for every part and every control of a form. Structure the system places (`Screen`,
  `Section`, `List`, `Row`, `Form`, `Field`, `Sheet`, `Dialog`, `Region`), content it styles
  (`Figure`, `Ring`, `Rings`, `Chart`, `DayClock`, `Timeline`, `Progress`, `Facts`) and
  composition (`Stack`, `Grid`, `Card`, `Layers`, `Shape`, `Carousel`, `Adaptive`, `Text`,
  `Icon`) in the system's text styles, colours by name (`Hue`) and steps of its spacing.
  `navree::ui::native::Answer` answers one route with a page for a browser and a screen for a
  native client; `native::form` says a page's own form natively; `Reply::each` goes on with a
  reply for the client that asked; `Reply::signed_out` tells a native client to forget its
  session. A route with only a native side answers a browser with a small page and the status
  406.
- `navree native:coverage` grades every page route for a native client (`idiom`, `designed`,
  `layout`, `web`) and says what keeps a page from its system, with `--platform`, `--json` and
  `--fail-on` for a check in CI and a `native.toml` of example values; `navree native:doctor`
  checks an app's setup for native clients. `TestNative` drives a page as a native client in a
  plain test.
- The crate `navree-native`: the protocol's vocabulary, the client's descriptor, a JSON Schema,
  the example answers every client decodes, and the builders above. It is a preview and is used
  through `navree`.
- Signing in from native apps (`auth`): the association files Apple's and Android's systems ask
  for, from the apps listed under `auth.apps`; passkeys made in an Android app; a hand-over that
  signs an app in through the system's sign-in session (`GET /auth/app/sign-in`, then
  `POST /api/auth/app/exchange` with a PKCE proof); and `ConfirmAction`, which holds an action
  until the person confirms it with a passkey (`POST /api/auth/confirm/options`,
  `POST /api/auth/confirm/passkey`).
- Sign in with Apple and with Google from native apps (`social`): the app posts the identity
  token the system's own sheet gave it (`POST /api/auth/social/{provider}/native/nonce`, then
  `POST /api/auth/social/{provider}/native`), and the server signs the person in by the rules of
  the web callback. Native Sign in with Apple needs an Apple app under `auth.apps`, and native
  Sign in with Google an Android app there. Apple's server-to-server notifications are taken at
  `POST /api/auth/social/apple/notifications`. `Social::revoke_tokens` revokes a user's stored
  tokens at the provider, and offboarding a user does it too.
- Push to native apps (`notify`): a `push` channel through Apple's push service and Firebase
  Cloud Messaging, configured under `notify.push`. An app registers its device with
  `POST /api/notifications/push-devices` and removes it with `DELETE`; a device belongs to the
  session that registered it and gets nothing more once that session ends. The routes exist only
  where the app can push (`notify.push.apns` or `notify.push.fcm` configured, or a push driver
  registered), and a person keeps at most 20 devices.
- Agent skills for native apps: `navree-native`, `navree-native-design`, `navree-native-apple`
  and `navree-native-android`.
- `SortableGrid`, `GridTile` and `GridOrder` in `navree::ui`: a grid of tiles that people put in their
  own order by mouse, touch or keys, and take away. The page changes at once, and a moment after the
  last change the whole order is posted to your server, which checks and saves it.
- Charts drawn as PNG pictures on the server, for places that show only an image such as a
  home-screen widget, an email or a link preview: `ChartImage`, `Tile` and `Block` in
  `navree::ui::image`, with colours from the theme, light or dark, and the toolkit's typeface built
  in. It is behind the `image` feature of `navree-ui` and the `ui-image` feature of `navree`, off by
  default.

### Changed

- Disconnecting a provider (`Social::unlink`, `DELETE /api/auth/social/accounts/{provider}`) now
  revokes the stored tokens at the provider first. A provider that cannot be reached answers 502
  and leaves the account linked, to try again. A token the provider refuses for good is audited
  (`social.token_revocation_refused`) and forgotten, and the account is disconnected. An account
  with no stored tokens is disconnected as before.
- An app with an Apple app under `auth.apps` keeps Sign in with Apple's tokens (encrypted)
  whatever `social.store_tokens` says, because deleting an account must revoke them at Apple. An
  app with no Apple app there stores what it stored before.
- The `social` and `notify` modules each add a migration (the client a provider's token was issued
  to, and push devices). Run `navree migrate` after upgrading.
- The Rust library of `navree-cli` (the crate `navree_cli`) is not public API: the commands and
  options of `navree` stay compatible across 1.x, and the library's items, which the tool and its
  tests share, may change in any release. The versioning page says so.

### Fixed

- A small `Donut` drew the figure in its middle at one size whatever the ring's, so at
  `size(96)` a total of five characters reached the ring. The middle is now a box as wide as
  the hole and its words are sized against it: a donut of the default size and larger looks
  as before, and a smaller one, or one with a longer figure, draws it smaller. A figure too
  long for the hole at any size ends in an ellipsis.
- The `openapi.json` of the API and SaaS kits and the web kit's `web/lib/api/schema.d.ts` were
  behind the routes a new app serves since 1.1.0, so a new app's own CI check of its contract
  failed at once. They match now. In an app generated by 1.1.0, run
  `cargo run -- openapi:export openapi.json` and commit the file, and in a SaaS app run
  `pnpm --dir web gen:api` instead, which also writes the web app's types.

### Known limits

- Navree Native (preview): reading the deepest tree in a debug build on Windows. An answer may be up
  to 64 parts deep. Reading one at that limit with `serde_json` in a debug build on Windows takes
  between 1.75 and 2 MiB of stack, which is what a default thread has, so it can overflow there (it
  does with Rust 1.100). The pages of the example apps are 10 to 20 parts deep, a release build needs
  under 512 KiB, and a debug build on Linux is not affected. If a test of yours reads a tree that deep
  on Windows, give its thread 8 MiB. Making each level cheaper is planned.

## [1.1.0] - 2026-11-13

### Added

- Radial charts in `navree::ui::charts`: `Ring` (one value from twelve o'clock, with a second lap
  past its goal), `Rings` (up to six values inside each other), `Gauge` (an open arc on any scale,
  with zones) and `DayClock` (24 wedges by value, category and level, with moments and an hour
  band). Each has its table and summary, and a size per screen width.
- Linear charts: `Meter` (segments of a whole, with shares, a legend and detail lines),
  `MiniColumns` (one stacked column per item), `ColorStrip` (a cell per item in its category's or
  band's colour) and `RangeScale` (a value on a gradient track). `Trend` draws an arrow and a
  signed change, and a `Stat` can carry one.
- Grid charts: `CalendarHeatmap` (a day per cell in weeks, a five-step scale, month labels and a
  "Less … More" legend), `MatrixHeatmap` (a diverging scale over pairs, focusable cells),
  `Scatter` (translucent points, with an identity line) and `RelationList` (pairs ranked by a
  signed value).
- Options for every chart: gradients, theme inks and glow (`Gradient`, `Ink`); colour by value
  or threshold (`ColorScale`); motion that is off by default and off under reduced motion
  (`Motion`, `CountUp`); axis, gridline and tick switches and padded or fixed domains (`Axis`,
  `Gridlines`, `Ticks`, `Domain`); reference levels and bands (`Reference`, `Zone`); point dots,
  an active dot, step curves over named levels and big-value tooltips (`Dots`, `ActiveDot`,
  `Curve`, `TooltipStyle`); `Chart::baseline`, `Chart::lanes` and `NumberFormat::clock`.
  `Sparkline`, `Progress` and `Bars` take the same paint, and draw what they drew before when
  none is set. Each chart family links a stylesheet of its own.
- App blocks: `AppSheet`, `AppFont` and `AppImage` (an app's own stylesheet, font and picture,
  compiled in and served by content hash), a `Stat` that grows into a dashboard tile (icon,
  unit, status, a small chart beside or under the figure, a link), `InfoTip`, `ChartSkeleton`,
  `BreathingGuide`, `Dock` (with `Dock::below`), `DayPager`, `CopyField`, `Grid::ratio` and
  `Grid::fit`. They share one stylesheet and load no script.
- Marketing blocks for a public site, drawn on the server with no script: `SitePage`,
  `SiteHeader`, `Hero`, `Section`, `LogoCloud`, `FeatureGrid`, `FeatureRows`, `StatBand`,
  `BrowserFrame` and `PhoneFrame`, `Testimonials`, `Pricing`, `Faq`, `CtaBand`, `Newsletter`,
  `LegalPage` and `SiteFooter` with its theme toggle. `Picture` writes `srcset`, `sizes`, AVIF and
  WebP sources and light and dark versions.
- `View::seo` writes a page's description, robots, canonical and language links, social cards
  and JSON-LD (escaped so no text can close the block), and `Seo::problems` lists what a search
  result would hold against the page. `Sitemap` and `RobotsTxt` answer as files.
- `AuthPages` draws the sign-in pages in the app's look (its shell's theme, sheets, fonts and
  title template, or `appearance`, `stylesheet`, `font`, `aside` and `view` without one), on
  `AuthLayout`. `AuthPages::sign_up()` adds a sign-up page when `auth.registration` is on, and
  `AuthPages::after_sign_out` sets where a signed-out browser goes.
- `AppPage::topbar` puts a page's own part in the middle of the top bar, and
  `Shell::title_template` with `AppPage::document_title` titles the browser tab apart from the
  heading. `ThemeMenu` shows only the modes when one theme is on offer.
- `RouteDef::on_guest_or`: one address that answers a guest with one handler and a signed-in
  reader with another, such as a public home page and the app's home.
- `csrf::SameOriginOnly`: a module names a path whose posts are checked by their origin in place
  of the CSRF token. `Session::is_resumed` says whether the request came with the session's
  cookie.

### Changed

- Every form of `AuthPages` needs the session's cookie: a state-changing request to those pages
  without it is refused with a 403 before anything runs. A form left open until its session
  expired is drawn again with "Your session expired. Please try again.", keeping nothing that was
  typed.
- `POST /auth/register` takes five requests a minute per client, as the sign-up page does.
- navree-ui's appearance route checks the request's origin in place of the CSRF token, so a
  theme toggle on a page cached for everyone works for a reader with a session too, and it goes
  back only to a path of this site.
- An `on_guest_or` answer to a signed-in reader goes out as `Cache-Control: private, no-store`
  unless its handler kept it private, without the headers a CDN reads in place of
  `Cache-Control`, and with `Vary: Cookie, Authorization`.
- A `ColorScale` on a `Gauge` or a `Ring` reads its thresholds as values in the chart's own units,
  as every other chart does.
- A `RelationList` is a named group of list rows a screen reader walks, not a picture; a `Gauge`
  on a scale that starts above zero says in its summary and table when the value is below or above
  the scale; a list cut at 50 says so under `only_significant()` too.
- Warm chart colours keep their hue in light mode: gradients and vivid stops take a deeper end
  per theme (`--chart-N-vivid`), so orange and amber no longer mix toward brown.

### Fixed

- A region whose answer held a lazy part of its own (a lazy tab inside a lazy tab) replaced the
  whole page with that answer. A page the toolkit draws for a region's fetch is now marked as
  the region's fragment.
- A light and dark toggle, or a theme menu without its themes, turned a page of another theme
  into the default theme: the appearance cookie now keeps only what was chosen.

### Security

- Login CSRF from a sibling subdomain, or from a browser that doesn't say where it posts from,
  is closed by refusing a sign-in page post without the session's cookie. Every such refusal is
  logged on `navree::security` and audited as `csrf.mismatch`.
- A signed-in reader's page at an `on_guest_or` address is kept out of shared caches whatever its
  handler set. A CDN or proxy in front must still skip its cache for requests that carry the
  session cookie, since several ignore `Vary: Cookie`; the docs say so.
- The security docs describe a risk that remains: someone can register an account with another
  person's address before that person signs up, and the account keeps their password after the
  owner verifies it. Keep registration closed, or refuse password sign-in for an unverified
  address with a sign-in policy, until a setting for it ships.

## [1.0.2] - 2026-11-12

### Security

- Navigator's `query_database` and Lighthouse's tools could be made to run more than the one
  read-only statement they checked, and so to change the development database or write files:
  through hex strings (`X'..'`), custom type modifiers and, on SQLite, variables (`$a::..`), which
  the guard and the database read differently; on PostgreSQL through functions called in `FROM`
  (`pg_read_file`, `dblink`, `pg_terminate_backend`) and functions that run SQL text of their own
  (`ts_stat`, `query_to_xml`); and on a PostgreSQL server with `standard_conforming_strings` off,
  through a backslash before a quote. The database engine now holds the line. On SQLite the file
  is opened read-only, SQLite itself prepares the text and refuses anything after the first
  statement, refuses a statement it says writes (which covers `VACUUM`), and an authorizer allows
  only reading (no `PRAGMA` but the `data_version` FTS5 reads, no `ATTACH`, no transactions). On
  PostgreSQL each query is a single prepared statement in a read-only transaction, in a session
  that pins `standard_conforming_strings = on`, checks it, and pins it again inside the
  transaction (behind a pooler in transaction mode another client's `SET` could otherwise reach
  it). The statement guard also refuses those literals, types, parameters and functions, sends a
  statement only when it reads back unchanged, and refuses statements over 64 KB or nested over
  1,000 expressions deep, which could crash Navigator.
- On PostgreSQL, `query_database` and Lighthouse's tools now refuse to run as a superuser, as a
  role that can become one (a member of a superuser role, or a superuser session with a lesser
  `role`), or as a member of `pg_read_server_files`, `pg_write_server_files`,
  `pg_execute_server_program`, `pg_signal_backend` or `pg_signal_autovacuum_worker`, since such a
  role reaches the server's files, programs and other sessions from a query. They also refuse a
  role that may execute, whatever its privilege on the schema, a `SECURITY DEFINER` function of
  the database's own (not an extension's), a function in an untrusted language (`plpython3u`,
  `plperlu`, `pltclu`, or C outside an extension), or a function of an extension that reaches
  files, programs, other servers or the network (any extension with a foreign-data wrapper,
  `dblink`, `adminpack`, `http`, `pg_net`, `pg_background`, `pg_cron`, `pgagent`, `plproxy`,
  `orafce`, `aws_s3`, `aws_lambda`, `aws_commons`, `azure_storage`, `azure_ai`,
  `google_ml_integration`, `pgml`); the support functions of an aggregate it may execute count
  too (PostgreSQL checks `EXECUTE` on them against the aggregate's owner), and so does a foreign
  table it may `SELECT` from, directly or through views. The refusal names what it found. What
  an ordinary role can still reach is what the other extensions installed in the database give
  it (their C functions, and their own `SECURITY DEFINER` functions: PostGIS, pgcrypto,
  TimescaleDB, pgvector), a table read by a view it may read (the view reads its tables with
  its owner's rights; a foreign table there is refused, as above), and any extension Navigator
  doesn't know that adds a function reaching the network or a file.
- A query could make Navigator hold gigabytes: `printf('%.*c', 400000000, 'x')`, a recursive
  `zeroblob(..)` or `json_group_array` on SQLite, `repeat('x', 900000000)` or an `EXPLAIN` plan
  on PostgreSQL. SQLite now refuses to make a string or blob over 1 MB, and `navree mcp` caps
  SQLite's heap at 256 MB for its process (code that embeds Navigator sets its own cap with
  `database::limit_sqlite_heap`). PostgreSQL cuts each value to 4 KB before sending it (its own
  work ends with the 5 second timeout), and `EXPLAIN` is refused there. A query may answer at
  most 100 columns; every value over 4 KB comes back cut and ending with `… [cut]`, and an
  answer stops at about 1 MB of JSON, with `truncated` set (a single row that large keeps its
  first values and cuts the rest). Error messages are cut to 2 KB in what the tools return
  (PostgreSQL still sends the whole message, up to its 1 GB limit, and Navigator reads it once
  before cutting it). Lighthouse's tools read their own tables whole, up to 8 MB a value, so
  histograms and backtraces stay complete.
- `describe_schema` on PostgreSQL could list every table instead of the one asked for, given a
  table name with a backslash and a quote on a server with `standard_conforming_strings` off.
- The pgvector store wrote the field name of a comparison filter (`Filter::gt`, `gte`, `lt`,
  `lte`) into its SQL unescaped. Field names are bound parameters now.
- The UI runtime refuses a `data-ui-form` whose action is on another origin before sending it,
  and applies nothing from an answer that was redirected to another origin. One case is left:
  the browser follows a redirect before the runtime sees it, so on a page served without
  Navree's content security policy, a same-origin action that redirects to another origin
  (an open redirect in the app) sends the request there, with the session's `x-xsrf-token`
  header and, after a 307 or 308, the form's body, if that origin answers the browser's
  preflight. Navree's policy (`connect-src 'self'`) stops that request in the browser.

### Added

- `navree dock up` keeps a read-only role, `navree_reader`, in the PostgreSQL database, for
  Navigator. When Dock creates it, it may connect, use `public` and read its tables, now and
  later; Dock never grants it anything again, so a `REVOKE` stays. On every `up` it is made a
  plain login role whose sessions start read-only with a 5 second statement timeout (role
  defaults a session may change) and may write at most 64 MB of temporary files. Its password
  is its own, derived from the service's, and Dock sends the server only its SCRAM verifier.
  Like any role, it also has what PostgreSQL gives `PUBLIC`: `CONNECT`, `TEMP`, and `EXECUTE` on
  functions, extension C functions included.
- `NAVREE_MCP_DATABASE_URL`: the database `navree mcp` reads instead of the app's
  `database.url`, such as the same database through a read-only role.
- `NAVREE_MCP_ALLOW_PRIVILEGED_DATABASE_ROLE=1`: lets `navree mcp` query as a refused
  PostgreSQL role, with a warning each time it starts.
- `navree_navigator::DatabaseOptions`, `Navigator::with_database` and `run_stdio_with`, which
  carry those two settings for code that embeds Navigator, and
  `navree_navigator::database::limit_sqlite_heap` with `SQLITE_HEAP_LIMIT`, `MAX_VALUE_BYTES`,
  `MAX_ANSWER_BYTES`, `MAX_COLUMNS`, `MAX_MESSAGE_BYTES` and `CUT_MARK`.

### Changed

- Upgrading with Dock: run `navree dock up` once. It creates `navree_reader` in your running
  database (nothing is restarted), and from then on Navigator's `query_database`,
  `describe_schema` and Lighthouse's tools read the Dock database as that role. Until you do,
  they fail to connect and say that `navree dock up` creates the role. Dock's own user,
  `navree`, is a superuser, which `query_database` now refuses.
- Upgrading without Dock: on PostgreSQL, `navree mcp`'s `query_database` and Lighthouse's tools
  refuse a privileged role, and a development database often connects as a superuser. Create a
  read-only role (the refusal prints the SQL; the Navigator docs have it too) and set
  `NAVREE_MCP_DATABASE_URL` to its URL in your agent's MCP configuration, or set
  `NAVREE_MCP_ALLOW_PRIVILEGED_DATABASE_ROLE=1` to keep querying as before. A role that may
  execute `SECURITY DEFINER`, untrusted-language or network and file extension functions is
  refused too: revoke `EXECUTE` on the functions the refusal names. `describe_schema` is not
  affected.
- On SQLite, `query_database` no longer reads pragma table functions (`pragma_table_info`):
  `describe_schema` answers what they would. R*Tree tables can't be queried through
  `query_database` either: opening one prepares a write. FTS5 tables can.
- On PostgreSQL, `query_database` refuses `EXPLAIN`: the plan holds the query's constants at any
  size. Run it in `psql`, or ask `describe_schema` about the tables and indexes. SQLite's
  `EXPLAIN QUERY PLAN` still works.
- Dock refuses a `dock.toml` whose PostgreSQL `user` is `navree_reader`.
- Navigator's docs and tool descriptions say that hiding columns with secret-looking names in
  query results is a convenience, not a protection: a query can rename or wrap a column.

## [1.0.1] - 2026-11-11

### Fixed

- `navree dev` on Linux restarted the server again and again with nothing edited: it took a file
  being opened or read (the server reading `.env` as it starts, `cargo build` reading `Cargo.toml`)
  for an edit. Only edits start a rebuild now, and a server busy writing `storage/` no longer delays one.

### Security

- The development install of `@navree/nuxt` takes node-forge 1.4.3, for the four advisories fixed in it.
  Only Nuxt's development HTTPS certificates use it; the published package does not depend on it.
- The fuzzing workspace takes rustix 1.1.6, for RUSTSEC-2026-0486; the main workspace already had it.

### Changed

- Dependencies: the minor and patch updates of the Rust crates and of the front-end packages.

## [1.0.0] - 2026-11-09

First release. Read what it includes in the [release notes](https://navree.com/docs/prologue/release-notes/).

[Unreleased]: https://github.com/NavreeHQ/navree/compare/v1.8.1...HEAD
[1.8.1]: https://github.com/NavreeHQ/navree/releases/tag/v1.8.1
[1.8.0]: https://github.com/NavreeHQ/navree/releases/tag/v1.8.0
[1.7.0]: https://github.com/NavreeHQ/navree/releases/tag/v1.7.0
[1.6.0]: https://github.com/NavreeHQ/navree/releases/tag/v1.6.0
[1.5.0]: https://github.com/NavreeHQ/navree/releases/tag/v1.5.0
[1.4.0]: https://github.com/NavreeHQ/navree/releases/tag/v1.4.0
[1.3.0]: https://github.com/NavreeHQ/navree/releases/tag/v1.3.0
[1.2.4]: https://github.com/NavreeHQ/navree/releases/tag/v1.2.4
[1.2.3]: https://github.com/NavreeHQ/navree/releases/tag/v1.2.3
[1.2.2]: https://github.com/NavreeHQ/navree/releases/tag/v1.2.2
[1.2.1]: https://github.com/NavreeHQ/navree/releases/tag/v1.2.1
[1.2.0]: https://github.com/NavreeHQ/navree/releases/tag/v1.2.0
[1.1.0]: https://github.com/NavreeHQ/navree/releases/tag/v1.1.0
[1.0.2]: https://github.com/NavreeHQ/navree/releases/tag/v1.0.2
[1.0.1]: https://github.com/NavreeHQ/navree/releases/tag/v1.0.1
[1.0.0]: https://github.com/NavreeHQ/navree/releases/tag/v1.0.0
