# navree-ui components, and the design elements they take

Phases 3 and 5. Every component here exists in `crates/navree-ui`
(`src/components`, `src/dates`, `src/flow`, `src/pages`, `src/form.rs`,
`src/select`, `src/sortable`, `src/table`, `src/theme`, `src/shell.rs`),
imported from `navree::ui` (or `navree::ui::prelude::*`). A design element
maps to one row. When no row fits, the element is a gap: record it with the
"Coming" table at the end, never build a stand-in from raw elements, a
stylesheet or a script. The skill [`navree-ui`](../../navree-ui/SKILL.md)
teaches building the pages themselves, and has the full index of components.

Each component is a Rust struct with builder methods that becomes a
`Node`. Variants are enums, so a typo doesn't compile. Components carry no
outer margin: spacing between them comes from `Stack`, `Row` and `Grid`.
The toolkit's stylesheet reads only `data-*` attributes: a `class` does
nothing unless the app's own stylesheet (`AppSheet`) styles it, and `style`
is dropped.

## The frame

| Design element | navree-ui | Notes |
|---|---|---|
| App frame: sidebar, top bar, content | `Shell` (registered once), `AppShell` (extractor), `AppPage` | `shell.page(title).crumb(..).actions(..).body(..)` |
| Sidebar group, link, nested link, count | `NavGroup::new(label)`, `NavGroup::plain()`, `NavItem::new(label, href).icon(..).count(..).sub(..)` | `NavItem::current(true)` when several links differ only in their query |
| Product name, environment tag | `Shell::new(name)`, `.context("Production")`; `.badge(Badge::new("Internal").variant(BadgeVariant::Solid))` at the end of the brand row, `AppShell::badge(..)` for one request | the context is a line under the name; a badge takes its place and hides when the sidebar folds |
| The app's mark | `Shell::logo(src)`, `.logo_dark(src)` for a dark sidebar, `.logo_style(LogoStyle::Bare)` for the mark alone (22 px, no tile, a 30 px row) | the name takes the theme's `brand` text style |
| Search in the top bar | `Shell::search(node)` | a form with `Input::search`, or a command palette: `Node::list((Command::trigger(id, label), palette))` |
| A bell in the top bar with the signed-in person's notifications (a count, the latest, mark read) | `NotificationBell::new().live()` in `Shell::search(..)` (feature `notify`); its title, link, words and time are the theme's `card_title`, `body`, `small` and `caption` steps and its padding the card's, and with `TimeModule` each time is on the reader's clock with its offset | an app does not write the panel by hand |
| User at the foot of the sidebar | `UserMenu::new(name, email).link(..).action(..)`; `AppShell::user_menu(menu)` for one request; the row's height, sides and gap are the theme's `SidebarSizes::user_height`, `user_padding_x` and `user_gap` | `action` posts; `.avatar(Avatar::initials(name).shape(AvatarShape::Circle))` in place of the person icon, `.chevron(false)` for a row with no chevron; the name takes the theme's `sidebar_user` text and the second line `shell_muted` |
| A tile at the foot of the sidebar, above the user (seats, a plan) | `Shell::footer_slot(node)`; `AppShell::footer_slot(node)` for one request | 12 px above the user, hidden when the sidebar folds; the tile is the app's composition (`Card`, `Stat`, `Button`) |
| A workspace switcher under the app's name | `Shell::header_slot(node)`; `AppShell::header_slot(node)` for one request | `navree_workspace::WorkspaceSwitcher` is the node; a two-line card with the organisation's tile is `.variant(SwitcherVariant::Card).media(Avatar::initials(name).solid()).description("City · Role")`, in the theme's `card` colour and `field` corner, lined up with the sidebar's rows |
| Breadcrumbs | `AppPage::crumb(label, href)`; on a plain page `Breadcrumb::new().link(..).current(..)` | a last part that differs from the title is `AppPage::current_crumb(label)`, a code in mono `.current_crumb_mono()` (`Breadcrumb::current_mono`); the theme's `breadcrumb` text sets the size and the last part's weight |
| Page title and page buttons | `shell.page(title)`, `.actions(..)` | one primary action per page; buttons at the end of the top bar are `.topbar_actions(..)` |
| Badges beside the title, a line under it, a title in mono | `.title_aside((Badge::new(..), ..))`, `.subtitle(text or nodes)`, `.title_face(Face::Mono)` | the subtitle is the shell's muted text, 6 px under the title |
| No fold button and no separator in the top bar | `Shell::collapse(Collapse::Never)` | the separator goes with the button on wide screens |
| A page outside the shell (sign-in, receipt) | `View::new(title).body(..)` | |
| A module's own frame (a tool page) | `Shell::for_request(path, &headers)` | |
| Sidebar layouts, folding | `Shell::layout(ShellLayout::Sidebar \| Inset \| Floating \| Header)`, `Shell::collapse(Collapse::Icons \| Offcanvas \| Never)` | the choice is a cookie read on the server |
| Light and dark switch, theme picker | `Shell::appearance(Appearance::new(Theme::OCEAN, Mode::System))`, `Shell::theme_menu()` | see "Themes and modes" below |

## Layout

| Design element | navree-ui |
|---|---|
| Vertical rhythm | `Stack::gap(n).align(..).children(..)` |
| A row of things, toolbars | `Row::gap(n).align(..).justify(..).wrap()` |
| Columns, card grids, dashboards | `Grid::cols(1..=6).gap(n)`; a child spans with `.span(2)` (cards and other root-method components) |
| A centred column of fixed width | `Container::new().size(ContainerSize::Sm \| Md \| Lg \| Full)` |
| Right to left | `Direction::rtl(..)`, or the page language; the table mirrors itself |
| Hide below 768 px | `data-hide-mobile` (`TableHead::hide_on_mobile`, `#[col(hide_on_mobile)]`) |
| Two panes side by side | a `Grid` with `data-pane` on the pane that scrolls on its own |
| Resizable panes (a list, a thread, a detail) | `SplitPane::new(id).pane(Pane::new(id, label).size(30).min(22).max(45)).pane(Pane::fill(id, label))`, `.stack_below(SplitWidth::Md)`, `.save_to(url)` for sizes kept on the server |

## Text and display

| Design element | navree-ui |
|---|---|
| Headings | `Heading::h1..h4(text)`: the level is the document's |
| Paragraph, secondary text, lead, code | `Text::new`, `Text::muted`, `.variant(TextVariant::Lead)`, `Text::code` (a chip); `.inline()` |
| An alert, a callout or a band: a tint of its tone, in info, success, warning or danger, with no icon, with the title and the words on a line and a button at the end | `Alert::new(AlertTone::Info \| Success \| Warning \| Danger)` with `.tinted()`, `.without_icon()`, `.inline()` and `.actions(..)` |
| A code panel with no header bar, a "Copy" button at its corner, wrapped lines and no token colours, on the inverse surface | `CodeBlock::new(lang, code).without_bar().copy_text("Copy").wrap().plain().inverse()` |
| An id, a code or an amount in running text or a cell, plain mono with no chip; the medium weight | `Text::new(..).inline().mono()`, `.strong()` |
| Panel, card, tile | `Card::new()` / `Card::titled(..)`, `.description(..)`, `.action(..)`, `.body(..)`, `.footer(..)`; `.raised()` for the theme's soft shadow under it |
| A status as a dot and a word with no chip ("Awaiting signature") | `StatusDot::new(word).tone(Tone::Success)` |
| Dark card or band on a light page (a light one on a dark page), with a white button on it | `Card::titled(..).variant(CardVariant::Inverse)`: the inverse surface, everything in it reading the flipped colours; a `Button::primary` on it is the surface's text colour with the surface's colour as its text. Its colours are the theme's `Roles::inverse` |
| Code panel, dark on a light page, with a copy button | `CodeBlock::new(lang, code).copy_button().inverse()` |
| Status label, tag, chip | `Badge::new(text).variant(BadgeVariant::Neutral \| Outline \| Success \| Warning \| Danger).icon(..)`: the theme's corners, a pill when its shape says `Corners::badge(Corner::Pill)`; `.compact()` (or `.size(Size::Sm)`) for an 11 px marker (the theme's `badge_compact_height` and `badge_compact_padding_x`); `.size(Size::Lg)` for a 24 px pill beside a record's title |
| Inline message, banner | `Alert::new(AlertTone::Neutral \| Success \| Warning \| Danger).title(..).body(..)` |
| A figure tile as a tint of a tone, or a hero figure of 32 to 42 px (mono) | `Stat::new(..).tone(..).variant(StatVariant::Tinted)`, `.hero()` with the theme's `TypeScale::stat_hero(TextStyle::px(36).face(Face::Mono))` |
| Figure with label and change | `Stat::new(label, value).trend(text, good)`; a dark tile on a light page: `.variant(StatVariant::Inverse)` |
| Small bar chart | `Bars::new(description, &[values])`: SVG on the server |
| Line chart, area chart or bar chart (several series, stacked, to 100%, horizontal) | `Chart::line(title)` / `Chart::area(title)` / `Chart::bar(title)` with `.days(..)`, `.categories(..)` or `.times(..)`, `.series(Series::new(name, values))`, `.stacked()`, `.horizontal()`, `.toggles()`, `.annotation(..)`; a table of the same numbers comes with it |
| Donut chart, pie | `Donut::new(title).part(name, value)`, `.part_tone(name, value, tone)`, `.pie()`, `.center(big, small)` |
| Funnel | `Funnel::new(title).stage(Stage::new(name, count))` |
| Waterfall: a settlement after fees, profit after costs, each bar floating at the running total | `Waterfall::new(title).start(label, amount).step(label, signed_amount).total(label)`, `.colors(added, deducted, total)`, `.format(NumberFormat::currency("₹"))` |
| Trend beside a figure | `Stat::new(..).chart(Sparkline::new(title, values))` |
| A report over a date window (Reports) | `Report::from_query(..)`, `report.chart(Chart::bar(title)).series(..)` |
| A ring of progress, a score in a circle | `Ring::new(title, value).max(goal).label(..).sublabel(..)`; several against their goals: `Rings::new(title).ring(RingValue::new(name, value).max(goal))` |
| A speedometer, a dial with bands | `Gauge::new(title, value).min(..).max(..).sweep(degrees).zone(Zone::new(from, to).label(..))` |
| A day round a clock face | `DayClock::new(title).values(24 values).category(..).moment(Moment::new(hour, name))` |
| A bar split into parts, sleep stages, time in zones | `Meter::new(title).segment(Segment::new(name, value).ink(..))`, `.minutes()`, `.compact()` in a table cell |
| Small stacked columns per item | `MiniColumns::new(title).part(name, ink).column(MiniColumn::new(name, [values]))` |
| A strip of coloured cells over time | `ColorStrip::new(title)` with `.category(..)` and `.cells(..)`, or `.colors(ColorScale)` and `.readings(..)`; strips stacked under one legend: `.hide_legend()` on all but one, the same categories declared on each |
| A reading on a scale between two ends | `RangeScale::new(title, value).range(min, max).ends(low, high).track(Gradient)` |
| A change with an arrow, green or red | `Trend::new(change)`, `.up_is_bad()`, on a figure with `Stat::change(..)` |
| A waffle of cells coloured by a few categories (capacity: booked, free, held) with a legend | `Heatmap::new(title).category(name, Ink::slot(n))..category_row(row, [..]).waffle()`: square 20 px cells, no names along the grid, the table has them |
| The stages of a release as bars on one time axis, each starting where the last ended | `Waterfall::new(title).format(NumberFormat::number().max_decimals(1).suffix(" s")).start(..).step(..).total(..)`: a waterfall of durations; stages that overlap are not drawn |
| A grid of rows by columns (days by hours, people by weeks, stores by days), one legend for all rows | `Heatmap::new(title).columns(..).row(name, values)`, `.range(low, high)` and `.ink(..)` for five steps, `.colors(ColorScale)` for bands (a soft ink is a light band: diverging scales), `.category(name, ink)` and `.category_row(name, names)` for categories, `.row_summary(RowSummary::Average)`; a missing cell is hollow |
| A habit calendar, a contribution grid | `CalendarHeatmap::new(title).days((date, Some(value)))`, `.steps(HeatSteps::at(a, b, c))`; a missing day is hollow |
| A correlation matrix, ranked pairs | `MatrixHeatmap::new(title).metrics(..).relation(a, b, Relation::new(r))`, `RelationList::new(title).relation(..)` |
| A scatter plot | `Scatter::new(title).series(PointSeries::new(name, pairs))` |
| Gradient strokes, glow, colour by band, marks growing in | `Gradient`, `Ink`, `ColorScale`, `.glow()`, `Motion`; see `navree-ui`'s `references/charts.md` |
| A chart as a picture, where only an image shows: a home-screen widget, an email, a link preview (chart pictures) | `ChartImage::for_tile(&tile).mode(Mode::Dark).png(&tile.into())` with `Tile::new(TileSize::Medium).block(Block::ring(label, value, max))`, `Block::sparkline(..)`, `Block::stat(..)`; `ChartImage::respond` serves it with an `ETag` and `Cache-Control: private, no-cache` (`.cache_control(..)` sets another); the `ui-image` feature, in `navree::ui::image` |
| A chart-shaped placeholder while loading | `ChartSkeleton::ring(size)`, `gauge`, `line`, `bars`, `heat_map`, `matrix`, `meter` |
| A "?" or (i) beside a heading that explains it | `InfoTip::new(id, about).title(..).body(..)` |
| A floating bar of icon links at the bottom (phones) | `Dock::new(label).below(Screen::Md).item(DockItem::new(label, href).icon(..).current())` |
| Previous day, the date, next day | `DayPager::new(id, day).previous(href).next(href).scores(..)`, in the top bar with `AppPage::topbar(..)` |
| A link or key with a Copy button | `CopyField::new(id, label, value)`; `.inverse()` for a dark box on a light page |
| A paced breathing circle | `BreathingGuide::new(id, title)` |
| A responsive image, light and dark screenshots | `Picture::new(src, alt, width, height).srcset(..).webp(..).dark(..)` |
| Person or organisation picture, letter tile | `Avatar::image(src, alt)`, `Avatar::initials(name)`, `Avatar::placeholder(label)`; `.tone(Tone::Info)` for a tinted tile, `.solid()` for a tile filled with the accent, `.solid_in(Tone::Info)` for one filled with a tone (white or dark ink chosen to pass contrast), `Sizes::avatar(30)` for another default size in the theme, `.shape(AvatarShape::Circle)` for a round one | the initials are the first letters of the first and last words; the theme's `Corners::avatar` rounds every avatar, `AvatarShape::Circle` only this one (an 8 px organisation tile beside round people) |
| People side by side, the rest as `+N` | `AvatarGroup::new(label).max(3).total(count).children((Avatar::initials(..), ..))` |
| List row with media and actions | `Item::new(title).media(..).description(..).actions(..).href(..)`, `ItemVariant` |
| File tile | `Attachment::new(name).meta(..).icon(..).href(..).action(..)` |
| Chat | `Message::new(BubbleSide::Start \| End).avatar(..).header(..).content(..)`, `Bubble`, `Marker` |
| Keyboard key | `Kbd::new("K")` |
| Progress bar, spinner | `Progress::new(value, max, label)`, `Progress::indeterminate(label)`, `Spinner::new(label)` |
| Placeholder while loading | `Skeleton::new(SkeletonShape::Line \| Short \| Block)` |
| Nothing here yet | `Empty::new(title).icon(..).description(..).actions(..)`; for a list, `EmptyState::nothing_yet(what)`, `EmptyState::no_results().clear_filters(url)` and `EmptyState::caught_up()`; in a table, `.row(columns)` |
| A part the user may not see, a record that is gone, a part that needs sign-in | `Forbidden::new().what(..)` (never says whether the thing exists), `NotFound::new().what(..)`, `SignInRequired::new(sign_in_url).what(..)`; each also `.compact()` for one line |
| A whole error page (401, 403, 404, 500, ...) | `UiModule` draws it for every page route; your own is `ErrorPage::not_found()` or `ErrorPage::of(StateKind::..)` |
| Session ended notice | `SessionEnded::new()` |
| Facts about one thing: a muted key and a value per row (settings, a plan, a server, the lines of a price) | `KeyValues::new().variant(KeyValuesVariant::Plain \| Divided \| Summary).rows([KeyValue::new(key, value)])`; the value is any node, `.mono()` draws it in the mono face, `.note(..)` is a muted line under the key, `.total()` the total row. The rhythm is `Spacing` steps (7, 8, 9, 10, 12, 14, 16 px): `.spacing(..)` between rows (a divided row's padding), `.gap(..)` between key and value, `.total_spacing(..)`; `.key_color(KeyColor::Text)`, `.values_beside()`, `.large_total()`, `.strong_total_line()`. Underneath it is a `dl`: never two `Text`s in a `Row` |
| A short list of lines each led by a tick, a status badge or nothing (what is done, what a plan includes, what a sign-in page offers) | `Checklist::new().variant(ChecklistVariant::Compact \| Body \| Large).items([ChecklistItem::new(text), ChecklistItem::status(Badge::new(..), text), ChecklistItem::plain(text)])`; `.spacing(Spacing::..)` between lines. Compact is the label's size with a 14 px tick in the text colour, Body a 16 px tick in the success colour, Large a 18 px tick and lines centred on it. On a dark card put it in `CardVariant::Inverse`: the tick reads the other palette's bright success colour. Never a `Stack` of `Row`s with an icon |
| Figure with a label and a detail | `FactCard::new(label, value).detail(..)` in a `FactGrid`; `.min_tile(px)` for tiles narrower than 14 rem (eight in a row: 128); the text is the theme's `TypeScale::fact_label`, `fact_value` and `fact_detail` |
| History of events, in a time zone | `Timeline::new(id, label).time_zone("Asia/Kolkata", 19_800).event(TimelineEvent::new(..).at(secs).tone(Tone::Success).detail(..).meta(Meta::icon(..)))`; a plain log with no rail or dots (a time column, a bold title, a muted detail): `.variant(TimelineVariant::Plain)`, its column `Sizes::timeline_time_width` (44 px) and its text `TypeScale::timeline_time`, `timeline_title` and `timeline_detail` (13 px) |
| Steps of a run: an agent, an import, a deploy | `Trace::new(title).step(TraceStep::new(title).description(..).state(TraceState::Done \| Running \| Pending \| Failed).detail(..))` |
| Recent activity feed | `ActivityFeed::new(id, label).summary(..).item(ActivityItem::new(who, what).object(..).tone(..).icon(..).time_text(..))` |
| Divider | `Separator::horizontal()`, `Separator::vertical()` |
| Picture held to a shape | `AspectRatio::new(Ratio::Square \| Video \| Photo \| Wide, content)` |
| A small static table | `Table::new().caption(..).head(..).rows(..)` with `TableHead`, `TableRowEl`, `TableCell` |
| Page links under a static list | `Pagination::new(page, pages, href_fn)` |
| Icon | `icons::NAME` on a component (`.icon(..)`); `icon(icons::NAME)` as a node, hidden from screen readers |

Icons are lucide's, all 2,019 of them, in `src/icons/lucide.rs`
(`icons::PLUS`, `icons::HANDSHAKE`, ...; `lucide!("mail-open")` takes a
name as lucide.dev writes it). An icon the design uses that isn't lucide's is
the app's own: `icon_file!` and `icon_set!` compile it from an SVG file
(https://navree.com/docs/ui/icons/).

## Actions

| Design element | navree-ui |
|---|---|
| Button | `Button::primary`, `Button::outline`, `Button::ghost`, `Button::destructive`, `Button::new(..).variant(ButtonVariant::Secondary \| Link \| DestructiveOutline)` (DestructiveOutline: danger text with a faint danger line, no fill: "Delete deal", "Refund"; a white button on a dark card is `primary` inside `CardVariant::Inverse`); `.size(Size::Xs \| Sm \| Md \| Lg)`, `.icon(..)`, `.icon_end(..)`, `.block()`, `.disabled(..)`, `.pending(..)` |
| Link styled as a button | `Button::...(..).href(url)`; `.prefetch()` for safe links; `.current(true)` on the link to the page shown (`aria-current="page"`, drawn raised) |
| Icon-only button | `Button::icon_only(icons::NAME, "Accessible name")` |
| Button that opens a dialog | `.opens_dialog(id)`, `.closes_dialog(id)` |
| Button group | `ButtonGroup::new(label).children(..)`, `.vertical()`, `.block()` (fills the width, shared equally) |
| Segmented control of links, a pill track between two places (Mine / Team) | `ButtonGroup::new(label).segmented().children((Button::new(..).href(..).current(true), ..))`: a track in `segment-track`, the current link raised in `segment-on` with `shadow-raised`, the toggle corner; items stay links, no script. Item height is the control height less the track's 6 px |
| Two-state button | `Toggle::new(name, label).pressed(..)`: a checkbox underneath, so it posts |
| Cards for one choice of a few, each a link or a button, the chosen one marked (a plan, a role, a case in a queue) | `ChoiceCards::new(label).variant(ChoiceCardsVariant::Tile \| Large \| Row \| List).cards([ChoiceCard::link(title, href).chosen(..)])`; `ChoiceCard::button(title).submit(name, value)` posts with no script; `.index(..)`, `.badge(..)`, `.description(..)`, `.line(..)`, `.icon(glyph, tone)`, `.amount(..)`. Tile has a head row and lines, Large an icon tile and a check, Row a radio ring and an amount, List flush rows with a bar at the start edge. The chosen card is `aria-current` or `aria-pressed`, drawn by the server. Never `Stack`s of `Button`s |
| Option cards in a form: a card per choice with a radio, a title, a line, an icon, a badge or an amount | `#[form(widget = option_cards)]` (tiles, an icon on top) or `option_rows` (rows, a radio ring and an amount) on an `Options` enum whose variants say `#[option(description = .., badge = .., amount = .., unit = .., icon = ..)]`; `FormView::cards(field, [OptionCard::new(value, title)..])` for what is known at run time; `OptionCards` outside a derive. Real radios under the field's label, help and error |
| Segmented choice or chips in a form | `#[form(widget = segmented)]` or `chips` (`Many<T>` for chips that are on and off); by hand `ToggleGroup::single(name, label).variant(ToggleVariant::Segmented \| Chips)`, `.item_padding(Spacing::Px12 \| Px13 \| Px14 \| Px16)`. A track in `segment-track` with the chosen segment raised in `segment-on`; chips filled with the accent |
| Segmented control, view switch | `ToggleGroup::single(name, label).item(ToggleItem::new(value, label))`, `.value(..)`, `.variant(ToggleVariant::Outline)`, `.joined()`; `ToggleGroup::multiple(..)` for several on. Radios and checkboxes underneath, so it posts |
| Menu from a button | `DropdownMenu::new(id, label).item(MenuItem::link(..) \| action(..) \| post(..))`, `.separator()`, `.group(MenuGroup::new(..))`, `.checkbox(..)`, `.radios(..)`, `.submenu(MenuSub::new(..))`; `DropdownMenu::icon(id, icon, label)` for a row's menu, `.align(PopupAlign::End)` |
| Behaviour with no request (show, hide, copy, focus, toast) | `.on_click(Cmd::toggle(id))` and the rest of `Cmd`: a closed list, no script |
| Answer from a server action | `Reply::redirect(..)`, `Reply::ops(..)`, `.morph(target, node)`, `.toast(ToastTone, text)`, `.toast_with(Toast::new(tone, text).title(..).action(ToastAction::post(label, url)))` |

## Overlays

| Design element | navree-ui |
|---|---|
| Modal | `Dialog::new(id, title).description(..).body(..).footer(..)` |
| Confirmation | `AlertDialog::new(id, title, description).cancel(..).action(..)` |
| Side panel | `Sheet::new(id, title).side(SheetSide::Right \| Left \| Top \| Bottom)` |
| Bottom drawer on phones | `Drawer::new(id, title)` |
| Popover | `Popover::new(id, trigger).side(..).align(..).body(..)`; `.trigger_label(..)` names the button when it shows a count; `Popover::icon_only(id, icons::BELL, "Notifications")` for an icon button that opens it |
| Tooltip | `Tooltip::new(id, trigger, text).side(..)` |
| Hover card | `HoverCard::new(id, trigger).body(..)` |
| Tabs | `Tabs::new(id, label).tab(Tab::new(key, label).panel(..))`, `.active_from(query.tab)`, `.variant(TabsVariant::Segmented)`, `.vertical()`; `Tab::lazy(src)` loads a panel when first shown |
| Toast | `Toast`, `Toaster` and `Reply::toast`; four tones, a title, one action, a time, a stack |
| Accordion, disclosure | `Accordion::new().item(..).open_item(..).exclusive(name)`, `Collapsible::new(title).open(..).body(..)` |
| Scrolling panel | `ScrollArea::new(label).children(..)` |
| Command palette (Ctrl or Cmd and K) | `Command::new(id).placeholder(..).recent(n).group(CommandGroup::new(label).item(..))`; items are `CommandItem::link`, `post`, `run` and `disabled`, each with `.icon(..)`, `.shortcut("mod+shift+n")` and `.keywords(..)`; `Command::trigger(id, label)` is its button; `.source(url)` adds results from the server; `.csrf(token)` for posted items with script off |

## Forms

A design's form is one struct with `#[derive(Deserialize, Validate,
Form)]`, drawn by `FormView` and read back by `Submit<T>`
(`building-pages.md`). Don't place inputs one by one unless the design's
form can't be a struct.

| Data the field holds | Control | From |
|---|---|---|
| Short text | text input | `String`; `#[form(widget = email \| url \| tel \| password \| search)]` |
| Long text | textarea | `#[form(widget = textarea, rows = 5)]` |
| Whole number, decimal | number input | an integer or float type; `range` rules set `min`, `max` |
| Money | amount input, typed `12,500.50` | `Money` (minor units); its currency in an `addon` |
| Calendar day | date picker: a typed date or a calendar, a native date field with JavaScript off | `Date` with `widget = date_picker` (the plain `date` widget is the browser's own) |
| Time of day | time picker: typed or from a list, a native time field with JavaScript off | `Time` with `widget = time_picker` |
| Day and time together | a date picker and a time picker side by side, or the browser's own input | two fields; `widget = datetime` for the native one |
| A window of days, for a report | date range picker with presets, its two dates in the address | `DateRangePicker` in a `GET` form, read back with `DateRangeQuery` |
| A month grid to browse, or to pick days | calendar | `Calendar::new(id)`, `.mode(CalendarMode::Multiple \| Range)`, `.rules(DateRules::new()..)` for days that can't be chosen |
| A phone number | phone input: a country list and the number, formatted as typed | `PhoneInput::new(name).country("IN")`; a `Phone` or `PhoneNumber` field, or `widget = phone` on a `String` (E.164) |
| A colour | colour field, with a hex field and swatches when a script runs | `ColorPicker::new(name).value("#ff9933").swatch(hex, name)`; it posts `#rrggbb`, and `ColorPicker::parse` checks what came |
| A number on a scale, a range | slider | `Slider::new(name).max(100).step(5)`, `Slider::range(name)`; `SliderSpec` holds the post to the same grid |
| Yes or no | checkbox, or switch | `bool`; `widget = switch` |
| One of a small fixed set | radio buttons when all of them are worth seeing, else a select | an enum with `#[derive(Options)]`: `widget = radio`; with no hint, the browser's select (`NativeSelect`); `widget = listbox`, the styled `Select` |
| One of a short list the server holds (a few dozen at most) | select | `String` with `widget = select` or `listbox`; choices from `FormView::options(field, ..)` |
| One of a large or growing set | combobox, searched on the server | `String` with `widget = combobox`; `FormView::search(field, url)`; the route answers `OptionQuery` with a `ChoiceList` built by `OptionSource` (below) |
| Several of a set | multi-select, shown as chips | `Many<T>` (a multi-select with no hint); `#[form(max = n)]` limits it; options and search as for a combobox |
| Something with a prefix or unit | input group | `#[form(addon = "other_field")]`, or `InputGroup::new(input).start(..).end(..)` |
| A file | upload | `String` with `widget = file`: the form posts `multipart/form-data` and `Submit<T>` stores the file through the app's `Uploads`, giving the handler its path (a field holds the first file posted under its name); `FormView::upload(field, Upload::new(..).send_to(route))` sends it first, and the route answers with `Received::into_keyed_response_for(&signer, owner.as_str())`, where `owner: UploadOwner` is the signed-in person's id (nothing for a guest): the field takes a file key only from that person, for a file directly in its own `Uploads` folder and still within its limits (`file_key` keys are not taken by a form's file field) |
| A hidden value | hidden input | `widget = hidden`, or `#[form(skip)]` to keep it off the client |
| A band that scrolls a list of short items sideways without end (a recent-activity ticker) | `marketing::Ticker::new(label).item(..).speed(TickerSpeed::Slow)`: pauses on hover and focus, stands still as a wrapped row under reduced motion, its second copy hidden from assistive technology |
| A form drawn as one line (a search bar, a subscribe form): fields and the button in a row | `FormView::<T>::new().post(..).submit(..).inline()`; each field keeps its label and the row wraps on a phone |
| A feature tile or a call-to-action band on the inverse surface (a dark one on a light page) | `Feature::new(..).inverse()` in a `FeatureGrid`, `CtaBand::new(..).inverse()`; the theme's `Inverse` gives its colours |
| A stepper with an icon in each circle | `Stepper::new(..).step(Step::new(..).icon(icons::LOCK))`: an icon in the indicator in place of the number (a done step shows its tick) |
| A number nudged with a minus and a plus button, the value large in mono (a price, a count of seats) | `NumberStepper::new(Input::number(name).attr("min", ..).attr("step", ..)).words("Lower ..", "Raise ..")`; in a derived form `#[form(stepper)]` on the number; the value reads the theme's `TypeScale::stepper_value`, the buttons the theme's outline buttons | the buttons need the script; without it the value is typed, and the server checks it as any number |
| A group of fields under a heading and a line of help inside one form (Billing, Team) | a headed `fieldset` | `#[form(section = "Billing", section_help = "..")]` on the first field of each group; the fields after it follow it up to the next section; the heading reads the card title's step and the line the small one |
| An ID, a tax or account number, a key, in mono | text input in the mono face | `#[form(mono)]` on a field typed into; the face is the theme's `Face::Mono` font |
| A limit that warns rather than stops (a sender name phones cut at 30) | text input with no `maxlength` | `#[form(type_past_max)]` with `#[validate(length(max = ..))]`: typing runs past, the server refuses and the field's error shows |
| Taller fields than the page's (44 px inputs on a sign-in form) | the theme's field step | `#[form(size = lg)]` on the struct (or a field), with the theme's `FieldSizes::lg`; inputs, selects, addons and pickers take it |
| The submit button in another look (outline, pill, full width, an icon) | the form's submit button | `FormView::submit_variant(ButtonVariant::Outline)`, or `FormView::submit_button(Button::outline(..).size(Size::Lg).block())`; `FormView::without_actions()` for buttons elsewhere (`form_id()`) |
| A choice drawn as a toggle group, chips or segments inside the form | a control of the app's own in the field's place | a `FieldControl` given with `#[form(control = PATH)]` whose `draw` returns the component (`ToggleGroup`, `RadioGroup`, `Checkbox`es) under the field's name, and whose `check` holds the value on the server. Never markup. A group outside the form: `ToggleGroup::form(form_id)` |

A form too long for one screen, one question at a time (an onboarding, a
survey): `Questionnaire::new(action).question(Question::single(name, text)
.choice(value, label).required()).step(n).answers(..)`, with
`Question::multiple` and `Question::text`. The server reads `_step` and
`_move` (`QuestionnaireMove::parse`) and draws the next question.

By hand, when a form isn't a struct: `Field::new(id, label).help(..)
.error_opt(..).required().control(..)`, `FieldSet::new(legend)`, `Label`,
`Input::text(name)` (and `email`, `password`, `search`, `number`, `date`,
`Input::new(InputKind::..)`), `Textarea`, `NativeSelect::new(name)
.option(..).options(..).selected(..).prompt(..)`, `Select::new(name)
.option(..).placeholder(..).selected(..).clearable()`, `Combobox::new(name)
.options(..).selected(..)`, `MultiSelect::new(name).options(..)
.selected_values(..).max(n)`, `Checkbox`, `Switch`, `RadioGroup`.

### Pickers over a large or growing set

A picker over records the server holds is searched on the server, never
filled with every row. Four parts, with the code in `building-pages.md`:

- **The field:** `widget = combobox` (or a `Many<T>` multi-select) and
  `FormView::search(field, "/companies/options")`. An edit form also gives
  the chosen record's label with `FormView::options(field, [(id, name)])`;
  without it the picker shows the id.
- **The route:** it takes `OptionQuery` (the text, a limit of at most 50
  and an offset; it never fails) and answers `ChoiceList`.
  `OptionSource::new(value_column, label_column).search_in(&[..])` runs the
  search on the caller's own scoped query (`Accessible<M, Read>`), so
  workspace scoping and row-level security hold. The columns come from the
  code, never from the request.
- **The check on save:** a form reads the picked value as text and doesn't
  know it is one of the options. The handler asks
  `OptionSource::all_pickable(scoped_query, values, &uow, OptionSource::as_uuid)`
  (`as_int` and `as_text` too) with the same scoped query, and answers a
  failure with `Rejected::after_decode(&value, errors, &parts)`. For a
  fixed list in the page, `Choice::all_among(values, &choices)` is the same
  check. Never trust what the page showed.
- **Without script:** a searched combobox shows its chosen option and can't
  change it, because there is nothing to ask. A page that must work with
  script off uses a select, which holds a short list, and says so in its
  page spec.

Options in the page (a `Select`, or a `Combobox` with `.options(..)`) suit
lists up to about a thousand; past that, search on the server. A `Choice`
can carry `.description(..)`, `.icon(..)`, `.avatar(src)` (a URL on this
site) and `.keywords(..)`. `.creatable()` and `.create_url(url)` let the
person add an option the list lacks; the route behind `create_url` must
check that the caller may create.

## Lists

A design's data table is `#[derive(TableRow)]` and `DataTable`
(`building-pages.md`; the toolkit's README has every option). Search,
filters, sort, pages, selection, bulk actions and export run on the server.

| Design element | `DataTable` |
|---|---|
| Column headers that sort | `#[col(sortable)]`; several at once in the URL (`sort=-amount,title`) |
| Search box over the table | `#[col(search)]` on the searched columns |
| Filter per column | `#[col(filter = text \| range \| date \| select \| multi \| boolean \| relation)]`; choices `options = LIST` or `.options(col, Vec<FilterOption>)` from the server |
| A filter row under the headers | `.filter_row()` |
| Filters in a bar over the table | `.filter_bar()` for the columns' filters, as buttons that open each |
| A toolbar of filters of the page's own: chips, selects, a tick, a sort select | `#[derive(FilterBar)]` and `TableQuery<Row, Filters>`: chips `#[filter(multi)]` on `Option<Many<T>>`, a select an `Option<T>` enum or `#[filter(options = LIST)]` (`options = page` with `.options(name, ..)` for choices from the database), a tick `#[filter(boolean)]` on `Option<bool>`, a select that always holds a value `#[filter(default = "...")]`; the page applies `query.filter()`. Name a sort select `order`, not `sort`, which is the table's own |
| The chosen row (the one whose detail the page shows) | `.current_row(fn)`, drawn in the theme's `Roles::selected_row` (#F6F9FE in the design gives it); not `.bulk` selection |
| Header text (12 px, 500, muted) | the theme's `TypeScale::table_head(TextStyle::px(12).weight(500))` and `.muted_header()` on the table |
| Rows 46 px high, a heading 37 px, cells padded 12 px and 16 px | the theme's `Sizes::tables(TableSizes::new().row_height(46).head_height(37).padding_x(16).padding_y(12))` |
| A table's body in the card's colour, inside a card | `.on_card()` (the headings keep the page's colour) |
| No toolbar over the table; no footer when there is one page | `.without_toolbar()`; `.without_footer_on_one_page()` |
| Pages and page size | `#[table(per = 25, per_pages(10, 25, 50, 100))]`; `#[table(cursor)]` for huge tables |
| Status column | `#[col(badge = tone_fn)]` |
| Link in a cell, whole-row link | `#[col(link = "/deals/{id}")]`, `.row_href(fn)` |
| Row menu | `.row_actions(fn)` with `RowAction::link`, `RowAction::post`, `.destructive()` |
| A visible "Open" or "Revoke" button in the row, with no "..." menu | `RowAction::link(..).in_row()`, `RowAction::post(..).destructive().in_row()` |
| Select rows, bulk actions | `.bulk(url, [BulkAction::new(..).confirm(..)])`, `BulkRequest` on the server |
| Expand a row | `.detail(fn)` |
| Columns shown, hidden, pinned, resized | `#[col(hidden, locked, sticky, sticky_end, width = 240)]`; the user's choice is in the URL. `hidden` says how a column starts and is not a permission: a column a person may not use is taken away in the handler with `TableQuery::without_columns([..])` or `only_columns([..])` (also on `BulkRequest` and `ViewPost`) |
| Density | the user's choice, in the URL |
| Export | `.export(url)`; the route's `export_csv` writes at most 100,000 rows unless `TableQuery::export_limit(n)` raises it, and says `x-navree-truncated` when it cut; throttle that route. Excel through `navree-sheets` |
| Saved views | `.views(&views, url)` with `SavedViewModel`; an owner keeps at most 50 per table, and an app with workspaces puts the workspace into the owner string |
| Cells drawn from the whole row | `#[col(cell = draw)]`, `.cell(name, fn)` |
| Edit in the cell | `EditCell::text`, `number`, `date`, `select` |
| Live data | `.live(every)`, `.live_from(url)`, `.refreshable()` |
| Empty, loading, failed | `.empty(Empty::..)`, `.loading()`, `.failed(msg)` |

One table per URL: its state is in the query string. A second table on
the page gets its own route or a `Region`.

Other lists and moves:

| Design element | navree-ui |
|---|---|
| An inbox, a conversation, a feed: a stream read in one order | `LazyList::new(id, label, src).items(..).more_after(url)`; the source reads `LazyQuery` and answers `LazyPage` |
| Drag to reorder, a board of columns | `Sortable::new(id, label).board().post(url).list(SortList::new(key, title).item(SortItem::new(key, title)))`; the server holds each `Move` to the lists with `Move::check`, in `Move::transaction_scoped` with a `ListScope` of the caller's workspace or board when list keys are not unique per workspace |
| Tiles people put in their own order and take away: a personal dashboard, the blocks of a widget | `SortableGrid::new(id, label).post(url).columns(n).tile(GridTile::new(key, title))`, `.fit(GridFit::Medium)`, a tile that stays with `GridTile::fixed()`; the server reads the whole order with `GridOrder` and `arrange` |

## Steps and trees

| Design element | navree-ui |
|---|---|
| Step bar | `Stepper::new(label).step(Step::new(..).state(StepState::Error)).current(n)`, `.vertical()`, a step that is a link: `Step::new(..).link(href)` |
| Setup progress as bordered tiles (done tinted green with a tick, current outlined) | `Stepper::new(..).variant(StepperVariant::Tiles)`: card corner, success tint, 1.5 px accent line on the current tile; every name kept on a phone |
| A thing's place in its life as an inline track (dots joined by hairlines, current dot green, later ones hollow) | `Stepper::new(..).variant(StepperVariant::Track)`: a muted box with the panel corner, 8 px dots, 24 px hairlines, 13 px names, the current one 600; names only, always a row |
| A form in steps, with a review | `Wizard::new(id).base(url).step(WizardStep::of::<T>(id, label)).review()`; each step is a `Form` struct, progress is a `Draft` on the server (`DraftStore`) |
| Tree of folders, links or choices | `Tree::new(id, label).node(TreeNode::branch(..) \| leaf(..) \| lazy(id, label, src))`, `.select(TreeSelect::Single \| Multiple)`, `.cascade()` |
| Row of tools with a More menu | `Toolbar::new(id, label).item(ToolbarItem::button(..) \| icon_toggle(..) \| radios(..) \| link(..) \| group(..) \| separator())` |

## Parts that load later

`Region::new(id).src(url).lazy()` fetches a part after the page paints;
`.poll(every)` refreshes it while visible; `.feed(..)` follows a stream;
`.live_from(url)` refetches when a server-sent event stream speaks.
The handler returns a `View` of just that part, or answers with
`navree::ui::pages::region_answer(node)` for a part of a page alone. The
source must be a `LocalHref` (an address on this site): any other leaves the
region with no source, drawn once and never fetched. A poll is held to one
second at the most.

## Themes and modes

| Design element | navree-ui |
|---|---|
| A light design, a dark design, "follow the device" | `Mode::Light`, `Mode::Dark`, `Mode::System` in `Appearance::new(theme, mode)` |
| Brand colours, other corners, density or font | a built-in theme (`Theme::NAVREE`, `NEUTRAL`, `OCEAN`, `VIOLET`, `SUNSET`, `ROSE`, `CONTRAST`), or a theme of the app's own from the theme builder (`Theme::custom`); see `tokens.md` |
| A theme per workspace or per person | `shell.workspace(ThemeSetting)` (`.locked()`), `shell.user_theme(ThemeSetting)`, `Shell::theme_menu()` |
| A brand typeface, a backdrop or rhythm a theme can't say, the app's logo | `AppFont`, `AppSheet` and `AppImage`, compiled in and served by the toolkit; `Shell::font(..)`, `.stylesheet(..)`, `.logo(..)` |
| How the browser's tab reads | `Shell::title_template("{} · App")`, `AppPage::document_title(..)` |
| Sign-in and sign-up pages with the app's panel beside the form | `AuthPages` with `.sign_up()`, `.aside(..)`, `.theme_menu()`; a guest page of your own in an `AuthLayout` |
| A sign-in board with the panel on the right, inset from the edges with large corners, dark on a light page | `AuthLayout::aside_end()`, `.aside_inset()` (corner from the theme's `Corners::panel`), `.aside_inverse()` (colours from `Roles::inverse`) |
| A brand above the sign-in form that stays on a phone, a footer line under it, a narrower form column | `AuthLayout::brand(Brand::new(..).mark(..).mark_dark(..))` (the dark mark shows on a dark page and in a panel on the inverse surface of a light one; the same brand in the panel shows the other), `.footer(..)`, `.body_width(400)` (and `.wide_body(560)` for 520, 560 or 640), `.header(..)` for a bar across the top, `.aside_top()` and `.aside_foot(..)`, `.type_steps()` for the page's own text in the theme's `auth_*` steps (a 32 px heading, a 15 px lead and input); on `AuthPages`, the same through `.layout(\|l\| l.brand(..)..)` |
| A sign-in page with its own heading and line, "Work email", no card around the form, no product-name line, links as ghost buttons | `AuthPages::words(AuthWords::new().sign_in(title, lead).email_label("Work email"))`, `.form_style(AuthForm::Plain)`, `.app_name_line(false)`, `.links_as(ButtonVariant::Ghost)` |

## Public pages

A public website from the same app: the blocks of `navree::ui::marketing`,
with no script. `navree-ui`'s `references/app-and-site-blocks.md` has the code.

| Design element | navree-ui |
|---|---|
| The whole page, skip link and landmarks | `SitePage::new().header(..).section(..).footer(..)` |
| Header with links, buttons and a phone menu | `SiteHeader::new(Brand::new(name, href)).link(..).action(..)` |
| A hero: headline, lead, buttons, a screenshot | `Hero::new(title).eyebrow(..).lead(..).action(..).note(icon, text).media(..)`; `accent(..)` for the coloured half of a headline |
| A section with its heading | `Section::new(id).heading(SectionHeading::new(title).eyebrow(..).lead(..))` |
| Customer logos | `LogoCloud::new().title(..).logo(..)` or `.wordmark(..)` |
| Feature cards, a bento grid | `FeatureGrid::new().cols(3).feature(Feature::new(title, text).icon(..))`, `.wide()` and `.media(..)` for a large tile |
| Features beside pictures, alternating | `FeatureRows::new().row(FeatureRow::new(title).text(..).point(..).media(..))` |
| A band of big numbers | `StatBand::new().stat(value, label)` |
| A screenshot in a browser window or a phone | device frames: `BrowserFrame::new(content).address(..)`, `PhoneFrame::new(content)`, each `.mode(..)` |
| Quotes with names and stars | `Testimonials::new().item(Testimonial::new(quote).author(..).role(..).rating(5))` |
| A pricing table, monthly and yearly | `Pricing::new(id).plan(Plan::new(name).monthly(..).yearly(..).feature(..).action(..))` |
| Questions and answers | `Faq::new(id).item(question, answer)`; `faq_page(url)` for its structured data |
| A closing call to action | `CtaBand::new(id, title).action(..)` |
| A sign-up form in a band | `Newsletter::new(id, title).form(FormView::<T>::new()..)` |
| Privacy policy, terms | `LegalPage::new(title).section(LegalSection::new(id, title).text(..))` |
| Footer with columns and a theme switch | `SiteFooter::new(brand).column(FooterColumn::new(..)).legal(..).theme_toggle(ThemeToggle::new(mode))` |
| Search and link previews | `View::seo(Seo::new(description).canonical(..).image(..).json_ld(..))`, `Sitemap`, `RobotsTxt` |

## Errors and states

A request for a page that ends in a 401, 403, 404, 405, 409, 410, 413, 419,
422, 429 or a 5xx gets a page in the shell, with the next step and a
reference to quote. `UiModule` draws it; a design needs nothing more than
the sign-in address (`[ui] sign_in`) and, for its own words,
`PagesOptions::labels`. A route marked `#[page]` (`RouteDef::page()`) always
answers a browser with a page; a route marked `#[json_only]`
(`RouteDef::json_only()`) always answers with Navree's JSON error, and so
does a route under `http.api_prefix` that is not marked. The states inside
a page (`Forbidden`, `NotFound`, `SignInRequired`, `EmptyState`) are in
"Text and display".

## Coming

What navree-ui doesn't offer yet. A design element that needs one of these
is a `gap` row in `GAPS.md` with an interim form the owner picks, or it
waits.

| Module | Covers in a design | Interim form, if the owner accepts one |
|---|---|---|
| Rich text | a formatted text editor | a textarea |

A client-side widget of the app's own (a map, an editor) is an `Island`:
`Island::new(id, &SCRIPT).props(..).fallback(..)`, the script an
`IslandScript` compiled into the app (https://navree.com/docs/ui/islands/).

Also not there yet:

- Static files past the app's own stylesheet, fonts and pictures: the
  content security policy loads styles, scripts, fonts and images only from
  the app's own origin, and the toolkit serves an `AppSheet`, `AppFont` or
  `AppImage` the app compiles in.

Check `crates/navree-ui/README.md`, `src/components/mod.rs` and
`src/select/mod.rs` before naming a gap: the list shrinks as modules land.
