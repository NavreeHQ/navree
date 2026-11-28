---
name: navree-ui
description: "Builds Navree UI pages from scratch, with no design to start from: turns on `UiModule`, registers one `Shell`, writes page routes (`AppShell`, `AppPage`) with an access attribute each, forms from `#[derive(Validate, Form)]` read back with `Submit<T>` (rejected forms and field errors under the inputs), lists with `DataTable` and `#[derive(TableRow)]` (filters, sorting, bulk actions, CSV export, cursor pages), regions that load, poll or follow a stream, long work shown with `Progress`, error pages (`ErrorPage`, `SignInRequired`, `Forbidden`, `NotFound`, `EmptyState`, the `page` and `json_only` marks on a route), themes in light, dark and system mode with the theme menu, dates and times (`Calendar`, `DatePicker`, `DateRangePicker`, `TimePicker`, `DateTimePicker`), the selects (`Select`, `Combobox`, `MultiSelect`, `Command`), `PhoneInput`, `LazyList`, `SplitPane`, `Timeline`, `ActivityFeed`, `Sortable`, the wizard, stepper, toolbar, tree and slider, components of your own (`UiExtension`, `FieldControl`, `EditCell::control` and `kit`), the page policy (`ui.policy`, `PageSources`, `.fresh()`), and page tests with `TestView` and no browser. Use when asked to add a page, a list page, a form, a table, a dashboard or a settings screen in Navree UI (`navree-ui`, `navree::ui`), to change one, or to find which Navree UI component fits a need. Do not call a component missing before checking the index in this skill. For a job that starts from a design, mock-up or screenshots, use `navree-design-to-ui`."
---

# Build Navree UI pages

Navree UI (`navree::ui`, the `navree-ui` crate) draws screens in Rust on the
server. A handler returns typed components, the toolkit renders them to
HTML, and a page with nothing interactive ships no JavaScript. This skill
builds pages from nothing: a shell, a page, a list, a form, and the parts
around them.

- A design, mock-up or screenshots to match: use
  [`navree-design-to-ui`](../navree-design-to-ui/SKILL.md). It maps every
  element of a design to the components listed here and checks the pages
  beside the design.
- Screens in React or Vue: use `navree-frontend-next` or
  `navree-frontend-nuxt`. Both talk to the same API.
- The pages of an admin panel: `navree-helm` draws them for you.

## The rules

1. **Use components that exist.** The index at the end of this skill lists
   every one. A need that is not in it is a gap: say so, and do not make a
   stand-in from raw elements, a stylesheet or a script. When the app needs
   the part anyway, build it as a component of your own (see "Your own
   components" below), never as a stand-in. The toolkit's
   stylesheet reads only `data-*` attributes, so a `class` does nothing
   unless the app's own stylesheet (`AppSheet`) styles it, and `style` is
   dropped. The content security policy refuses inline script and style.
2. **Every route has an access attribute.** A page route still needs
   `#[public]`, `#[authenticated]`, `#[roles(..)]`, `#[permissions(..)]` or
   `#[can(..)]`, or it does not compile.
3. **The server decides.** Lists page, sort, filter and search on the
   server. Options for a large set come from a route that searches. Every
   rule runs on the server, even when the browser also shows it.
4. **A page route starts with `!`** (`#[get("!/contacts")]`), so it sits at
   the site's root. A route without `!` sits under `http.api_prefix`
   (`/api`), where errors are JSON.
5. **Corners are the theme's.** 4 px on controls and 6 px on surfaces by
   default; a theme of the app's own gives each kind of part its own corner,
   pills included, with its shape (`Theme::with_shape`,
   `references/themes.md`). Surfaces are flat unless the theme's shape says
   `Elevation::Soft`. Initials are `Avatar::initials`. No glow, and no
   stylesheet that restyles a component: a value the design needs goes in
   the theme.
6. **Every page has its other states**: empty, loading, failed, read-only and
   forbidden. Build them with the components below.
7. **Test each page** with `TestView` (no browser), and look at it at 1440
   and at 390 pixels wide.

## 1. Turn it on

The `ui` feature of `navree` is on by default. Add `UiModule::from_config()`
after `HttpModule::from_config()`, and register one `Shell` as a provider.
Name `UiModule` yourself: it serves the toolkit's files, answers each
`Reply` the way the request asked, and draws error pages. A module that
borrows the toolkit with `UiOnDemand` keeps JSON errors.

```rust
use navree::ui::{NavGroup, NavItem, Shell, UiModule, UserMenu, icons};

/// The app's one shell: the sidebar, the top bar and the user menu.
pub fn shell() -> Shell {
    Shell::new("Sutlej CRM")
        .context("Production")
        .group(
            NavGroup::new("Sales")
                .item(NavItem::new("Home", "/").icon(icons::LAYOUT_DASHBOARD))
                .item(NavItem::new("Contacts", "/contacts").icon(icons::USERS)),
        )
        .user(
            UserMenu::new("Gurpreet Singh", "gurpreet@example.com")
                .link("Profile", "/profile")
                .action("Sign out", "/sign-out"), // a POST: a hover fetches nothing that signs anyone out
        )
}

#[module(register = Self::wire)]
pub struct FrameModule;

impl FrameModule {
    fn wire(&self, m: &mut ModuleBuilder) {
        m.factory(Factory::<Shell>::new(|_| async { Ok(Arc::new(shell())) }))
            .exports::<Shell>();
    }
}

/// The app root: the toolkit comes after the HTTP module.
pub fn app(sources: ConfigSources) -> AppBuilder {
    Navree::app()
        .module(ConfigModule::for_root(sources))
        .module(HttpModule::from_config())
        .module(UiModule::from_config())
        .module(FrameModule)
}
```

Give every top-level `NavItem` an icon: the collapsed sidebar shows only
that. `Shell::search(node)` puts a search form or a command palette in the
top bar. A module that serves pages of its own and must not register a
shell for the whole app builds its own `Shell` and uses
`Shell::for_request(path, &headers)`.

## 2. A first page

A handler takes the `AppShell` extractor and returns an `AppPage`.

```rust
use navree::ui::{AppPage, AppShell, Button, Card, Text};

#[injectable]
pub struct HomePages;

#[controller]
impl HomePages {
    #[get("!/")]
    #[public]
    async fn home(&self, shell: AppShell) -> Result<AppPage> {
        Ok(shell
            .page("Home")
            .actions(Button::primary("Contacts").href("/contacts"))
            .body(Card::titled("Welcome").body(Text::new("Sutlej Supply's customers, in one place."))))
    }
}

#[module(controllers = [HomePages])]
pub struct HomeModule;
```

`shell.page(title)` builds the page; `.crumb(label, href)` adds a
breadcrumb, `.actions(..)` the buttons beside the title (one primary action
per page) and `.body(..)` the content. `.topbar_actions(..)` puts buttons at
the end of the top bar, `.title_aside(..)` badges after the title,
`.subtitle(text or nodes)` a muted line under it (a node can hold a link or `Text::mono()`), `.title_face(Face::Mono)` a title in
mono, and `.current_crumb(label)` (with `.current_crumb_mono()`) a last crumb
other than the title. A page outside the shell (a sign-in
page, a receipt) is `View::new(title).body(..)`. Add `HomeModule` to the app
root with `.module(HomeModule)`. Components carry no outer margin: space
between them comes from `Stack`, `Row` and `Grid`.

## 3. A list page and a form page

The order of work for a screen that lists records and adds new ones:

1. The model and its migration (`navree-orm`, `navree-migrations`).
2. Who may read and create it (`navree-access-control`).
3. A `TableRow` struct for the list and a `Form` struct for the form. Keep
   them apart when the list shows less than the model, or names from other
   tables.
4. The page controller, the module that lists it, and a link in the shell.
5. Tests, then a look at the page at 1440 and 390 pixels.

```rust
use navree::access::{Accessible, Create, Read};
use navree::datetime::Timestamp;
use navree::db::Uow;
use navree::http::response::{IntoResponse, Response};
use navree::orm::Record;
use navree::orm::access::AccessibleQuery as _;
use navree::ui::form::{FormView, Options as _, Rejected};
use navree::ui::{
    AppPage, AppShell, Button, Card, DataTable, Empty, Form, Options, Reply, Submit, TableQuery,
    TableRow, ToastTone, Validate, icons,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Where a contact lives. The value stored is the snake case name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Options)]
#[serde(rename_all = "snake_case")]
pub enum City {
    #[default]
    Ludhiana,
    Jalandhar,
    Amritsar,
    Chandigarh,
    Jaipur,
    Delhi,
}

#[derive(Model, Clone, Debug, Default, Serialize)]
#[model(table = "contacts", timestamps, subject = "Contact", permission_prefix = "contacts")]
pub struct Contact {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    #[model(cast = "string_enum")]
    pub city: City,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The city filter's choices: the values stored, with their labels.
pub const CITIES: &[(&str, &str)] = City::OPTIONS;

/// A contact as the list shows it. The columns say what each can do.
#[derive(Clone, TableRow)]
#[table(sort = "name", per = 25, per_pages(10, 25, 50, 100))]
pub struct ContactRow {
    #[col(skip)]
    pub id: Uuid,
    /// Name
    #[col(sortable, search, sticky, strong, filter = text, link = "/contacts/{id}")]
    pub name: String,
    /// Email
    #[col(sortable, search, filter = text)]
    pub email: String,
    #[col(sortable, filter = multi, options = CITIES)]
    pub city: &'static str,
    /// Added
    #[col(sortable, hide_on_mobile)]
    pub created_at: Timestamp,
}

impl ContactRow {
    pub fn from_record(record: Record<Contact>) -> Self {
        let contact = record.into_inner();
        Self {
            id: contact.id,
            name: contact.name,
            email: contact.email,
            city: contact.city.option_value(),
            created_at: contact.created_at,
        }
    }
}

/// The new-contact form. Doc comments are the labels, types pick the
/// controls, and the rules run in the browser and again on the server.
#[derive(Debug, Deserialize, Validate, Form)]
pub struct ContactInput {
    /// Full name
    #[validate(length(min = 1, max = 120))]
    #[form(placeholder = "Gurpreet Singh", autofocus, wide, error = "Enter the contact's name.")]
    pub name: String,
    /// Email
    #[validate(email)]
    #[form(widget = email, placeholder = "gurpreet@example.com", error = "Enter an email address like gurpreet@example.com.")]
    pub email: String,
    /// City
    #[validate(skip)]
    pub city: City,
}

/// The new-contact page, empty or sent back with errors.
fn form_page(shell: &AppShell, form: FormView<ContactInput>) -> AppPage {
    shell
        .page("New contact")
        .crumb("Contacts", "/contacts")
        .body(Card::new().body(form.post("/contacts").submit("Add contact").cancel("Cancel", "/contacts")))
}

#[injectable]
pub struct ContactPages;

#[controller]
impl ContactPages {
    /// The list: search, filters, sort and pages live in the address.
    #[get("!/contacts")]
    #[can(Read, Contact)]
    async fn index(
        &self,
        shell: AppShell,
        uow: Uow,
        scope: Accessible<Contact, Read>,
        query: TableQuery<ContactRow>,
    ) -> Result<AppPage> {
        let page = query.load_as(scope.query(), &uow, ContactRow::from_record).await?;
        Ok(shell
            .page("Contacts")
            .actions(Button::primary("New contact").icon(icons::PLUS).href("/contacts/new"))
            .body(
                DataTable::new("contacts", &query, &page)
                    .caption("Contacts")
                    .sticky_header()
                    .empty(
                        Empty::new("No contacts yet")
                            .icon(icons::USERS)
                            .description("Contacts you add show here.")
                            .actions(Button::primary("New contact").href("/contacts/new")),
                    ),
            ))
    }

    #[get("!/contacts/new")]
    #[can(Create, Contact)]
    async fn new(&self, shell: AppShell) -> Result<AppPage> {
        Ok(form_page(&shell, FormView::new()))
    }

    /// Saves the form. With errors, the same page again, each message under its field.
    #[post("!/contacts")]
    #[can(Create, Contact)]
    async fn store(
        &self,
        shell: AppShell,
        uow: Uow,
        submit: Result<Submit<ContactInput>, Rejected<ContactInput>>,
    ) -> Result<Response> {
        match submit {
            Ok(Submit(input)) => {
                let contact = Contact::create(
                    &uow,
                    Contact {
                        id: Uuid::now_v7(),
                        name: input.name,
                        email: input.email,
                        city: input.city,
                        ..Contact::default()
                    },
                )
                .await?;
                Ok(Reply::redirect("/contacts")
                    .toast(ToastTone::Success, format!("{} added", contact.name))
                    .into_response())
            }
            Err(rejected) => Ok(rejected.respond(|form| form_page(&shell, form))),
        }
    }
}

#[module(
    imports = [AccessModule::for_feature::<Contact>()],
    controllers = [ContactPages],
)]
pub struct ContactsModule;
```

What each part does:

- `TableQuery<ContactRow>` reads `search`, `sort`, `page`, `per_page` and the
  filters (`filter[..]`) from the address. `load_as` runs them on your scoped query, so the user
  sees only the rows they may read. Back, forward, reload and a shared link
  restore the list, with JavaScript on or off.
- `Submit<ContactInput>` refuses a body from another site (403), a body
  that is not a form (415) and a `GET` (405). It also refuses (403) a post
  that carries a cookie, sends neither `Sec-Fetch-Site` nor `Origin` and has
  no CSRF token the session's check took; a post with no cookie, or with its
  token, is taken. It reads only the struct's own fields. `Rejected` draws your page again with what was typed and each
  error under its field: `422` with the page when JavaScript is off, `422`
  with an `errors` op when it is on.
- `Reply::redirect` stays on this site, and `.toast(..)` shows on the next
  page, with JavaScript on or off.
- Behind a session, give the form its token for the case of JavaScript off:
  `FormView::csrf(session.csrf_token())`. The runtime sends the token as a
  header itself. The page writes the token masked afresh in every answer (a
  different string each time, which the session's check takes as it takes the
  token); in markup you write yourself use
  `navree::http::csrf::page_token(&session.csrf_token())`. A form whose
  method is `get` writes no token.
- A page that needs a company picked from thousands of rows, an edit page
  and a detail page with a part that loads later are built in
  [`building-pages.md`](../navree-design-to-ui/references/building-pages.md),
  in code that compiles.

## 4. Errors on a page route

`UiModule` registers the renderer of error pages (the `ErrorPages` trait of
navree-http, contributed with `m.error_pages(..)`). A request for a page that
ends in a 401, 403, 404, 405, 409, 410, 413, 419, 422, 429, a 5xx or a refused
CSRF token gets a page, in the shell for a signed-in user, with the next step
and a reference to quote. An API route keeps Navree's JSON error. A route's
mark decides; for a route with no mark the `Accept` header decides.

| The request | The answer |
|---|---|
| A route marked `#[json_only]` (`RouteDef::json_only()`) | the JSON error, for every client |
| A client that asks for JSON alone | the JSON error |
| A route under `http.api_prefix` with no `#[page]` mark | the JSON error, even for a browser |
| A route marked `#[page]` (`RouteDef::page()`) | a page, unless the client asks for JSON alone |
| A browser opening a page | a page |
| A region fetching its content | the state alone, where the region was |
| A form posted through the runtime | an ops answer with one toast |

```rust
use navree::ui::{AppPage, AppShell, Text};
use uuid::Uuid;

#[injectable]
pub struct ExportPages;

#[controller]
#[page]
impl ExportPages {
    /// Marked `#[page]` for the whole controller: its errors are pages.
    #[get("!/exports")]
    #[authenticated]
    async fn index(&self, shell: AppShell) -> Result<AppPage> {
        Ok(shell.page("Exports").body(Text::new("Your exports show here.")))
    }

    /// A download inside a page controller. Its errors stay JSON.
    #[get("!/exports/{id}/file")]
    #[authenticated]
    #[json_only]
    async fn file(&self, Path(id): Path<Uuid>) -> Result<String> {
        Ok(format!("export {id}"))
    }
}
```

Set where "Sign in" and "Home" lead, and the words, when you add the module.
The `[ui]` section of the configuration (`sign_in`, `sign_in_redirect`,
`debug`) overrides the options. A 5xx never shows its source, SQL or paths.
In `production` and `staging` the development details are never shown, and an
app with no configuration shows them only when the code calls
`PagesOptions::debug(true)`.

```rust
use navree::ui::UiModule;
use navree::ui::pages::PagesOptions;

pub fn ui() -> impl Module {
    UiModule::with_pages(PagesOptions::default().sign_in("/sign-in").home("/contacts").redirect_guests(false))
}
```

A signed-in user gets the error page inside the shell. An app that builds
its shell for each request contributes an `ErrorShell`, which gets the
request's `ErrorContext` and has one second to answer:

```rust
use navree::ui::{ErrorShell, NavGroup, NavItem, Shell, icons};
use uuid::Uuid;

async fn shell_for(user: Option<Uuid>) -> Option<Shell> {
    user.map(|_| {
        Shell::new("Sutlej CRM")
            .group(NavGroup::plain().item(NavItem::new("Contacts", "/contacts").icon(icons::USERS)))
    })
}

#[module(register = Self::wire)]
pub struct ErrorsModule;

impl ErrorsModule {
    fn wire(&self, m: &mut ModuleBuilder) {
        m.contribute(ErrorShell::new(|request| async move { shell_for(request.user).await }));
    }
}
```

The `ErrorContext` names the user and, during an impersonation, the user
acting as them (`request.impersonator`): an `ErrorShell` that sees one adds
`.action("Stop impersonating", "/impersonate/stop")` to the `UserMenu`.

A guest's page, and a 401, 429 or 503 for anyone, stands on its own in
Navree's own look unless you ask. `shell_look()` gives it the registered
`Shell`'s look (default appearance, offered themes, stylesheets, typefaces,
title template), with the reader's theme cookie and `?theme=`/`?mode=` over
it; an app with an `ErrorShell` gives `appearance(..)`, `stylesheet(..)` and
`font(..)` instead. `offer_sign_in(true)` adds Sign in beside a guest's
own actions. `stop_impersonating(path)` makes an error page seen during an
impersonation say so and offer a Stop impersonating form, in the shell and
on its own. An error page in the shell reads the address's query, so
`?mode=light` holds there as on every page.

```rust
pub fn ui_in_the_apps_look() -> impl Module {
    UiModule::with_pages(
        PagesOptions::default()
            .shell_look()
            .offer_sign_in(true)
            .stop_impersonating("/impersonate/stop"),
    )
}
```

The same markup fits places inside a page. `Forbidden` is for a card, tab
or row the user may not see (it never says whether the thing exists),
`NotFound` for a record that is gone, `SignInRequired` for a part that
needs a user, `EmptyState` for a list with nothing in it, and `ErrorPage`
for a whole page. In a table, `.row(columns)` on a state draws it as a row.

```rust
use navree::ui::{Button, Card, EmptyState, Forbidden, NotFound, SignInRequired, Stack, icons};

pub fn states() -> Stack {
    Stack::gap(4).children((
        Card::titled("Revenue").body(Forbidden::new().what("report")),
        Card::titled("Owner").body(NotFound::new().what("deal")),
        Card::titled("Your deals").body(SignInRequired::new("/sign-in").what("your deals")),
        EmptyState::nothing_yet("deals")
            .description("Create a deal to start tracking your pipeline.")
            .action(Button::primary("New deal").icon(icons::PLUS)),
        EmptyState::no_results().clear_filters("/deals"),
    ))
}
```

Your sign-in page reads `next` with `ReturnTo`, which accepts only a path on
your site. A 419 is the page-expired state: return `AppError::page_expired()`
for a 419 of your own. The JSON side is in `navree-errors-and-responses`.

## 5. Forms

One struct is the form, its rules, its errors and its input. The field type
picks the control:

| Field type | Control |
|---|---|
| `String` | a text input; `widget = email \| url \| tel \| password \| search \| textarea` change it |
| integers, floats, `Decimal` | a number input |
| `bool` | a checkbox; `widget = switch` |
| `Money` | an amount typed like `1,00,000.50`, stored in its smallest unit |
| `Date`, `Time`, `DateTime` | the browser's own input; `widget = date_picker` or `time_picker` for the pickers ([`pickers-and-dates.md`](references/pickers-and-dates.md)) |
| `Phone`, `PhoneNumber` | a `PhoneInput` (same file) |
| an enum with `#[derive(Options)]` | a select of its variants; `widget = radio` for radio buttons |
| `String` with `widget = select`, `listbox` or `combobox` | a select over choices from `FormView::options`, or a searched list |
| `Many<T>` | a `MultiSelect` |
| `Option<T>` | the same control, and it may be left empty |

`#[form(...)]` takes `label`, `placeholder`, `help`, `prompt`, `error`
(replaces any failed rule's message), `addon = "field"`, `rows`, `max`,
`autofocus`, `wide`, `mono` (a field typed into, in the theme's mono face),
`stepper` (a number as a button, a large mono value and a button),
`size = xs | sm | md | lg` (the theme's field height of that step; on the
struct, for every field), `section = "Heading"` with `section_help = "A
line"` (starts a headed group of fields here, up to the next such field) and
`skip` (never drawn, never read). `FormView`
draws the form: `.post(url)`, `.submit(label)`, `.cancel(label, href)`,
`.options(field, choices)`, `.choices(field, choices)`, `.search(field,
url)`, `.one_column()`, `.label(field, text)` (a label chosen at run time,
from words the app knows, never a reader's text), `.csrf(token)` and
`.id_prefix(prefix)`, which keeps
two forms of one type on a page (two dialogs) from repeating their ids; call
`Rejected::id_prefix` with the same prefix when you answer a refusal.

The submit button takes another look with `.submit_variant(ButtonVariant)`,
or is a `Button` of your own with `.submit_button(button)` (the form makes it
submit); `.without_actions()` draws no buttons, for a dialog's footer that
names `form_id()`. One choice of a few as cards, segments or chips is a
widget of the derive, with real radios or checkboxes underneath and the
field's label, help and error around it: `#[form(widget = option_cards)]`
(tiles) or `option_rows` (rows), with what each card says as
`#[option(description = .., badge = .., amount = .., unit = .., icon = ..)]`
on the variants or `FormView::cards(field, cards)`; `segmented` (joined
segments on a track) and `chips` (a `Many<T>` field is checkboxes). A field
none of these draws is a `FieldControl` given with
`#[form(control = PATH)]`: never write markup for a control the form can't
draw.

A picker reads back as text, and the form does not know the value was one of
the options. Check it on the server before you save:
`OptionSource::all_pickable(scoped_query, values, &uow, OptionSource::as_uuid)`,
or `Choice::all_among(values, &choices)` for a list held in the page, and
answer a failure with `Rejected::after_decode`. `building-pages.md`
(linked above) has the whole route.

A rejected form keeps what was typed, never writes a password back and
holds names and errors, not values, in its `Debug`. Rules run once every
field has the right type, so type errors come first.

## 6. Tables

`DataTable` draws a `TableQuery` and a `TablePage`. `#[derive(TableRow)]`
says what each column can do, and the same definition parses the address,
builds the query with an allow-list, draws the table, exports the file and
checks bulk actions.

| Ask | Use |
|---|---|
| Sort, several columns at once | `#[col(sortable)]`; the address holds `sort=-amount,title` |
| Search box | `#[col(search)]` on the searched columns |
| A toolbar of the search box only | `.without_columns_picker()` and `.without_density_switch()`: the table draws its starting columns and the default density, and ignores `cols` and `density` |
| Filter per column | `#[col(filter = text \| range \| date \| select \| multi \| boolean \| relation)]`, choices from `options = LIST` or `.options(col, Vec<FilterOption>)` |
| Filters under the headers or in a bar | `.filter_row()` or `.filter_bar()` |
| Filters of the page's own in the toolbar (not a column's) | `#[derive(FilterBar)]` on a struct of `Option` fields, `TableQuery<Row, Filters>`: an enum is a select, `#[filter(search)]` a search box, `#[filter(multi)]` on `Option<Many<T>>` chips, `#[filter(boolean)]` on `Option<bool>` a checkbox, `#[filter(options = LIST)]` or `options = page` (with `.options(name, Vec<FilterOption>)`) the choices, `#[filter(default = "...")]` a select that always holds one; the page applies `query.filter()` itself, and a name is never one the table reads (`search`, `sort`, `page`...) |
| The row whose details the page shows beside the table | `.current_row(fn)`: `aria-current="true"` and the theme's `Roles::selected_row` colour; a mark, not a selection |
| Column headings in the muted colour | `.muted_header()`; their size, weight and face are the theme's `TypeScale::table_head` |
| A table in a card whose body takes the card's colour, with no toolbar, no footer on one page | `.on_card()` (the body on `Roles::card`), `.without_toolbar()` (the filters' form stays), `.without_footer_on_one_page()`; row and heading height and cell padding are a theme's `TableSizes` |
| Page size | `#[table(per = 25, per_pages(10, 25, 50, 100))]` |
| Huge tables | `#[table(cursor)]` for keyset pages; `capped = n` or `no_count` to stop counting |
| Status badge, link, row link | `badge = fn`, `link = "/contacts/{id}"`, `.row_href(fn)` |
| Row menu | `.row_actions(fn)` with `RowAction::link`, `RowAction::post`, `.destructive()`; `.in_row()` draws one as a visible button in the row (a ghost link, a small form, or a destructive outline button) and leaves the menu out when none is left |
| Select rows, act on them | `.bulk(url, [BulkAction::new(id, label)..])` and `BulkRequest` |
| Export | `.export(url)` and `TableQuery::export_csv` |
| Saved views | `.views(&views, url)`; the table `navree_ui_table_views` comes from your migration |
| Empty, loading, failed | `.empty(..)`, `.loading()`, `.failed(message)` |

Build the table after the handler's last `.await`: it keeps its row
functions as closures that need not be `Send`, so a table held across an
`.await` makes the handler's future not `Send` and the route fails to
compile ("future cannot be sent between threads safely ... `DataTable`").
Load first, then build the table and return the page.

```rust
use http::StatusCode;
use navree::ui::{BulkAction, BulkRequest, RowAction, TablePage};

fn contact_actions(row: &ContactRow) -> Vec<RowAction> {
    vec![
        RowAction::link("Edit", format!("/contacts/{}/edit", row.id)),
        RowAction::post("Delete", format!("/contacts/{}/delete", row.id)).destructive(),
    ]
}

/// The list page with its filters in a bar, a menu on each row, bulk delete and an export.
pub fn contacts_page(shell: &AppShell, query: &TableQuery<ContactRow>, page: &TablePage<ContactRow>) -> AppPage {
    shell.page("Contacts").body(
        DataTable::new("contacts", query, page)
            .caption("Contacts")
            .filter_bar()
            .export("/contacts/export")
            .bulk(
                "/contacts/bulk",
                [BulkAction::new("delete", "Delete").destructive().confirm("Delete {n} contacts?")],
            )
            .row_actions(contact_actions)
            .keyboard_grid(),
    )
}

#[injectable]
pub struct ContactTools;

#[controller]
impl ContactTools {
    /// The rows of the current search, filters and sort, as a CSV file.
    #[get("!/contacts/export")]
    #[can(Read, Contact)]
    async fn export(
        &self,
        uow: Uow,
        scope: Accessible<Contact, Read>,
        query: TableQuery<ContactRow>,
    ) -> Result<Response> {
        Ok(query
            .export_csv(scope.query(), &uow, "contacts.csv", ContactRow::from_record)
            .await?)
    }

    /// Acts on the selection. `resolve` runs the table's own definition on your scoped
    /// query and refuses when the count the user saw has changed.
    #[post("!/contacts/bulk")]
    #[can(Delete, Contact)]
    async fn bulk(
        &self,
        uow: Uow,
        scope: Accessible<Contact, Delete>,
        request: BulkRequest<ContactRow>,
    ) -> Result<Reply> {
        let target = match request.resolve(scope.query(), &uow).await? {
            Ok(target) => target,
            Err(refusal) => return Ok(request.refused(StatusCode::CONFLICT, refusal.message())),
        };
        let count = target.delete(&uow).await?;
        Ok(request.done(format!("Deleted {count} contacts.")))
    }
}
```

Facts to keep in mind:

- **One table per URL.** Its state lives in plain query parameters. Give a
  second table its own route or a `Region`.
- **Keep it paged.** 25 rows a page is the default. A table that must hold
  millions of rows uses `#[table(cursor)]` and an index per sort column.
- **A bulk action writes with one statement** over the selected rows. A
  statement like that skips the change events the audit log records (see
  `navree-orm`). When the log must see each change, load the records and save
  or delete each one through the unit of work.
- **NULL is the smallest value** on every store: ascending puts NULLs first.
- **`#[col(hidden)]` is not a permission.** It says how a column starts; a
  URL can still show it (`cols=`), filter, sort by or search it. For a column
  a person may not use, call `query.without_columns(["pay"])` (or
  `only_columns([..])`) in the handler, and the same on the `BulkRequest`
  and the `ViewPost`: the column is then gone from the table, the menu, the
  filters, saved views that are applied, the cells and the export.
- **An export is capped.** `export_csv` writes at most 100,000 rows
  (`DEFAULT_EXPORT_ROWS`); `query.export_limit(n)` raises it up to
  `MAX_EXPORT_ROWS`. A result cut at the limit says so in
  `x-navree-truncated`. It never pages by `OFFSET`, and a sort by a column of
  a joined table writes the file in the order of the key. Throttle the
  route that serves it and keep it behind a sign-in and an ability.
- **Saved views**: an owner keeps at most 50 per table (`MAX_SAVED_VIEWS`;
  `save_view` refuses another with `TooManyViews`, `ViewPost::refused`
  answers with the reason). In an app with workspaces put the workspace into
  the owner string.
- **Excel**: hand the rows from `export_rows` to `navree-sheets`.
- **A cell drawn by you**: `#[col(cell = draw)]` or `.cell(name, fn)`;
  `EditCell::text`, `number`, `date` and `select` edit in place.

## 7. The rest of the toolkit

Each file below has code that compiles, for the components it names.

| Need | Read |
|---|---|
| A part of a page that loads after paint, polls or follows a stream (`Region`); what a button does with no request (`Cmd`); what an action answers with (`Reply`, ops, toasts); long work followed with `Progress` | [`references/updating-parts.md`](references/updating-parts.md) |
| Light, dark and the device's mode; the seven themes and the theme menu; shell layouts; your own theme; icons and flags | [`references/themes.md`](references/themes.md) |
| `Select`, `Combobox`, `MultiSelect`, the `Command` palette; `Calendar`, `DatePicker`, `DateRangePicker`, `TimePicker`, `DateTimePicker`; `PhoneInput` | [`references/pickers-and-dates.md`](references/pickers-and-dates.md) |
| `LazyList`, `SplitPane`, `Timeline`, `ActivityFeed`; `Sortable` lists and boards; `Wizard`, `Stepper`, `Slider`, `TreeView`, `Toolbar` | [`references/display-and-flow.md`](references/display-and-flow.md) |
| Rings, gauges and the day clock; meters, mini columns, colour strips and range scales; heat maps, the relation list and the scatter chart; gradients, colour by value, motion, axes, reference lines and zones | [`references/charts.md`](references/charts.md) |
| The app's own stylesheet, fonts and mark; figure tiles, the info tip, chart skeletons, the breathing guide, the dock, the day pager, the copy field, page titles; a marketing site, its SEO, sitemap and robots file; one address for guests and signed-in readers; the sign-in pages in the app's look | [`references/app-and-site-blocks.md`](references/app-and-site-blocks.md) |

## 8. Test without a browser

`TestView` drives a page in a plain test: what it shows, where a click goes,
what a form would post, and the form read back as your struct. Build the
page from a function that takes the shell, so a test can make one with
`Shell::for_request`.

```rust
use http::HeaderMap;
use navree::ui::form::FormView;
use navree::ui::test_view::Clicked;
use navree::ui::{Button, Empty, Shell, TestView};

#[test]
fn the_contact_form_refuses_a_bad_email_and_reads_a_good_one() {
    let app_shell = shell().for_request("/contacts/new", &HeaderMap::new());
    let page = TestView::of(&form_page(&app_shell, FormView::new()).to_view());
    assert!(page.sees("Full name"));

    let bad = page.clone().fill("name", "Gurpreet Singh").fill("email", "not an email");
    assert!(bad.submit_as::<ContactInput>().unwrap_err().contains_key("email"));

    let good = page
        .fill("name", "Gurpreet Singh")
        .fill("email", "gurpreet@example.com")
        .submit_as::<ContactInput>()
        .unwrap();
    assert_eq!(good.name, "Gurpreet Singh");
}

#[test]
fn the_empty_list_offers_the_first_action() {
    let view = Shell::new("Sutlej CRM")
        .page("Contacts", "/contacts")
        .body(Empty::new("No contacts yet").actions(Button::primary("New contact").href("/contacts/new")))
        .to_view();
    let page = TestView::of(&view);
    assert!(page.sees("No contacts yet"));
    assert_eq!(page.click("New contact"), Clicked::Link("/contacts/new".to_owned()));
}
```

`shows_error(Some("email"))` says whether a field shows an error, and
`TestView::of_node(node)` tests a part of a page. Routes, access and the
database get HTTP tests with `TestApp` (`navree-testing`): each page as each
role answers 200, 403 or 404, each form posts and redirects, each bulk action
refuses a stale count. What only a browser can prove (layout, focus, the
phone width) belongs to `navree-browser-testing`.

## Checks to run

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
navree check          # the module graph, then the conformity checks
navree routes         # every route with its access rule
navree dev            # then open the page, at 1440 and at 390 pixels wide
```

For each page, also check: the keyboard reaches every control in order with
a visible focus ring; the list works with JavaScript off; the empty, failed,
read-only and forbidden states show; nothing scrolls sideways at 390 pixels.

## Signing in, workspaces and the person in the shell

A browser signs in on the session cookie, through the same steps as a token
client (the throttle, two-factor authentication, the sign-in policies, the
audit trail). Add the pages to the app root:

```rust,ignore
use navree::auth::{AuthModule, AuthPages};
use navree::session::SessionModule;

Navree::app()
    // ConfigModule, CryptoModule, HttpModule, DatabaseModule ...
    .module(UiModule::from_config())
    .module(SessionModule::from_config())
    .module(AuthModule::from_config())
    .module(AuthPages::new().app_name("Sutlej CRM"))
```

`AuthPages` draws `/sign-in` (with "remember me"), `/sign-in/two-factor`,
`/forgot-password`, `/reset-password`, `POST /sign-out`, the setup page
`/account/two-factor` (a secret to scan, the first code, recovery codes shown
once; a user a two-factor policy requires it of is sent there after signing
in) and `POST /impersonate/stop`. With `auth.magic_link.enabled`,
`auth.otp.enabled` or `auth.passkeys.enabled` it adds `/sign-in/link` (a
mailed link that opens a page with one button), `/sign-in/code` and
`/sign-in/passkey`, and the sign-in page links to them. Settings that matter:
`auth.password_reset.url` (the reset page's address), `auth.magic_link.url`
(`https://app.example.com/sign-in/link/verify`), `session.secure = true` and
`session.host_prefix` in production, `ui.sign_in_redirect = true` so a guest
who asks for a page is sent to sign in and back. A page route is
`.authenticated().page()`; its forms carry the session's token (`FormView::csrf`).

A single-page app that keeps its browser on the cookie posts JSON to
`POST /api/auth/session/login` (`{email, password, remember?}`; the answer is
the user, or `{"two_factor_required": true}`) and
`POST /api/auth/session/2fa/verify`, with the `X-XSRF-TOKEN` header; no token
is issued. An administrator with the impersonation permission calls
`POST /api/auth/impersonate/{user}` from a signed-in browser and the session
becomes the user's (the shell shows "Stop impersonating", a post to
`/impersonate/stop`).

Workspaces: add `WorkspaceModule::from_config()` and set
`workspace.resolvers = ["session", "header"]` and
`workspace.session_default = true` (a browser that has chosen none is in the
first workspace its account belongs to). `WorkspaceSwitcher` is an
extractor and a component: put it in the sidebar's header with
`AppShell::header_slot(switcher)`, as a two-line card with the workspace's
picture if you like (`.variant(SwitcherVariant::Card).media(..).description(..)`),
or beside the page heading (`AppPage::actions(switcher)`); `CurrentWorkspace`
gives the workspace, the role and `has_permission`; read and write a
workspace's rows through `WorkspaceRepo::<Model>`.

The shell is registered once and static, so draw the person and the
workspace per request: take the `AppShell` extractor and set
`.context(workspace.name.clone())` (the line below the app's name) and
`.user_menu(UserMenu::new(name, email).link("Profile", "/profile")
.action("Sign out", "/sign-out"))` on it; the registered `Shell` stays as it
is. Do not clone the `Shell` and apply it with `Shell::for_request`: that draws
none of the links other modules add with `m.nav_item`, which a shell built with
`.contributed()` draws through `AppShell` for the readers who may open them. An
app made by `navree new` does this in one extractor, `Desk`
(`src/ui/shell.rs`): take `Desk` where this skill says `AppShell`. On the
`AppShell`, `header_slot(node)` puts a workspace switcher under the app's name
(`Shell::header_slot` for every page) and `csrf(token)` gives the shell's own
forms the session's token. `footer_slot(node)` (on `Shell` or `AppShell`)
puts a tile above the person, such as the plan's seats;
`UserMenu::avatar(Avatar::initials(name).shape(AvatarShape::Circle))` draws
the person's initials in place of the icon and `UserMenu::chevron(false)`
leaves out the chevron. The brand row takes the app's
mark (`Shell::logo(src)`, `.logo_dark(src)` for dark mode,
`.logo_style(LogoStyle::Bare)` for the mark alone with no tile) and a badge
at its end in place of the context line (`Shell::badge(..)`,
`AppShell::badge(..)` for a request:
`Badge::new("Internal").variant(BadgeVariant::Solid).compact()` for an 11 px marker).

## What is not shipped

Do not stand in for these with raw elements. Tell the owner they are not
shipped; where the app needs one, build it as a component of your own (the
next section).

- **A rich text editor.** None is shipped; build one as a component of your
  own (`FieldControl`, the docs page `ui/your-own-components`), its HTML
  cleaned on the server.
- **Static files past the app's own stylesheet, fonts and pictures.** The
  content security policy loads styles, scripts, fonts and images only from
  the app's own origin: an `AppSheet`, `AppFont` or `AppImage` is compiled in
  and served by the toolkit (see
  [`references/app-and-site-blocks.md`](references/app-and-site-blocks.md)).
  A plugin's own files are a `UiExtension`, and a source outside the app is
  the owner's line in `ui.policy`.

Navigator (`navree-navigator`) reads the UI docs through `search_docs` and
`read_doc` (slugs such as `ui/forms` and `components/date-picker`),
`list_components` lists the components of the toolkit, `list_routes` with
`pages_only` lists the pages, and `render_page` outlines what a page draws
for a guest.

## Your own components

Build one when the app or a plugin needs a part the index below lacks and the
part is its own: a map of the delivery area, a rating that posts to a route, a
field with a check of its own. A part every app would want belongs in Navree
UI itself: tell the owner, and propose it as a pull request to the toolkit.
[`ui/your-own-components`](https://navree.com/docs/ui/your-own-components/)
builds one from start to end, and
[`ui/extension-contract`](https://navree.com/docs/ui/extension-contract/) is
what its script is given and may do.

A component is a struct with its root `Element` in a field called `el`.
`navree::ui::component_methods!` gives it the methods every root has (`id`,
`attr`, `on`, `hotkey`, `hotkey_within`, `span`), and
`navree::ui::component_node!` turns it into a `Node` through an `into_node`
method you write. The root's slot is the namespace, a colon and a word:
`app:rating` in an app, the plugin's own namespace in a plugin.

```rust
use navree::ui::{Element, Node, el};

/// A rating out of five, in the app's namespace.
pub struct Rating {
    el: Element,
    stars: u8,
}

navree::ui::component_methods!(Rating);
navree::ui::component_node!(Rating);

impl Rating {
    pub fn new(stars: u8) -> Self {
        Self { el: el("div").slot("app:rating"), stars: stars.min(5) }
    }

    fn into_node(self) -> Node {
        self.el
            .attr("role", "img")
            .attr("aria-label", format!("{} out of 5", self.stars))
            .child("★")
            .into()
    }
}
```

A stylesheet and a script of its own are a `UiExtension` under the namespace.
It needs the facade's `ui-extension-files` feature in the crate's `navree`
dependency, which turns on `extension_script!` and `extension_sheet!`: they
read, check and hash the files when the crate compiles, and scope the
stylesheet to the namespace.

```rust,ignore
use navree::ui::{UiExtension, extension_script, extension_sheet};

static RATING: UiExtension = UiExtension::new("app", "rating")
    .script(extension_script!("assets/rating.js", 16 * 1024))
    .sheet(extension_sheet!("assets/rating.css", "app", 8 * 1024))
    .contract(1)
    .routes(&["/ratings/"]);

// In `into_node`: `self.el.extension_with(&RATING, &props)`, with props that
// implement `Serialize`. In the module that ships it: `m.contribute(RATING)`.
```

- The sheet is refused for a selector that can style outside the component
  (`&` must appear once, never inside `:is()`, `:where()`, `:not()` or
  `:has()`), an at-rule outside its list, a global name outside the namespace
  (`app--pulse`, `--app--size`) and a `url()` that is not `data:`.
- The script is a module that exports `contract` (`1`) and
  `mount(el, props, ui)`. It draws only inside an element the server marked
  `data-ui-keep`, which the runtime seals before the script loads, and it
  reaches the server only through `ui.call` and `ui.get`, at the routes the
  extension names and the exact addresses `Element::extension_call` writes.
- A plugin names its own namespace in `UiExtension::new`; a namespace that is
  not the plugin's stops the boot. The files are inside the crate, read
  relative to its `Cargo.toml`.

A form field of your own is a `FieldControl`: `draw` draws a form field named
`field.name`, and `check` is the server's check of what it posts, run where
Navree UI reads a form (`Submit`, a wizard step, `Draft::read_for`,
`check_controls`, `EditedValue::read`; with no app and no configuration in
`decode`, `Draft::read` and `TestView::submit_as`). `navree::http::Form`,
`Json`, `Query`, `Rejected::values` and `Draft::value` never run it, so read a
form with a control through `Submit`. `cx.config()` reads the configuration
files, and `cx.app()` the app. A control whose value is a secret says so with
`fn secret(&self) -> bool { true }`. Keep the control in a `static` and name it
in a derived form with `#[form(control = RATING_FIELD)]`, on a field of one
value.

```rust
use navree::ui::{Control, ControlCx, ControlField, FieldControl, Form, Validate};
use serde::Deserialize;

pub struct RatingControl;

impl FieldControl for RatingControl {
    fn name(&self) -> &'static str {
        "app.rating"
    }

    fn draw(&self, field: &ControlField<'_>) -> Node {
        el("input")
            .attr("type", "number")
            .attr("name", field.name.to_owned())
            .attr("min", "1")
            .attr("max", "5")
            .attr_opt("value", field.value.map(str::to_owned))
            .flag("disabled", field.disabled)
            .into()
    }

    fn check(&self, value: &str, _cx: &ControlCx<'_>) -> Result<(), String> {
        match value.trim().parse::<u8>() {
            Ok(1..=5) => Ok(()),
            _ => Err("Choose a rating from 1 to 5".to_owned()),
        }
    }
}

pub static RATING_FIELD: RatingControl = RatingControl;

#[derive(Debug, Deserialize, Validate, Form)]
pub struct Feedback {
    /// How was the delivery?
    #[validate(skip)]
    #[form(control = RATING_FIELD)]
    pub stars: u8,
}
```

An inline editor in a table cell is `EditCell::control`. Read its post with
`EditedValue<T>`: `read(Control::new(&RATING_FIELD), &language)` runs the
control's check before it reads the value, and `refused.reply(back)` answers a
refusal with 422 and a toast. `read_built_in` is for the four built-in editors
only, never for a control's cell.

```rust
use navree::http::Extension;
use navree::ui::form::Language;
use navree::ui::table::EditCell;
use navree::ui::{EditedValue, Reply};

fn rating_cell(stars: u8, id: u64) -> EditCell {
    EditCell::control(stars, format!("/deliveries/{id}/rating"), Control::new(&RATING_FIELD))
        .label("Rating")
}

async fn edit_rating(Extension(ctx): Extension<AppContext>, edit: EditedValue<u8>) -> Reply {
    let language = Language::of(Some(&ctx)).await;
    match edit.read(Control::new(&RATING_FIELD), &language) {
        Ok(stars) => {
            let _ = stars; // store it, then answer with the row
            Reply::ops(vec![])
        }
        Err(refused) => refused.reply("/deliveries"),
    }
}
```

Test a component with no browser through `navree::ui::kit`: `assert_component`
fails with what breaks the component rules, `assert_control` with what breaks a
control's, and `stored_twin` draws the node again as stored content, for a
browser test that checks the twin is never mounted.

```rust
use navree::ui::kit;

#[test]
fn the_rating_follows_the_rules() {
    kit::assert_component(&Rating::new(4).into());
    kit::assert_control(&RATING_FIELD);
}
```

## The page policy

Every page carries a strict policy (`PAGE_CSP`): scripts, styles, fonts and
requests from the app's own origin. Only the app's configuration widens it,
never a plugin: the `ui.policy` section (`config/ui.policy.toml`) allows
sources by the plugin's namespace for `img_src`, `media_src`, `connect_src` and
`font_src`, and one `wasm` switch allows WebAssembly for every script. A
script, style, worker or frame source cannot be allowed.

```toml
[allow.geo]
img_src = ["https://tile.openstreetmap.org"]
```

A plugin says what its components need with `PageSources`, and the boot logs
what was asked and what the app allowed. A component that needs a source the
app did not allow draws its fallback: `PagePolicy::allows(directive, source)`
tells it. A page that takes a password, a code or a PIN is marked `.fresh()` on
its `View` or `AppPage`: in an app with extensions or allowed sources it starts
from a clean document, keeps the strict policy and mounts no component.

```rust
use navree::ui::{Directive, PageSources, View, el};

// In the plugin's module: asking allows nothing; the app's `ui.policy` decides.
fn register(m: &mut ModuleBuilder) {
    m.contribute(PageSources::new().ask(Directive::ImgSrc, "https://tile.openstreetmap.org", "map tiles"));
}

fn sign_in_page() -> View {
    View::new("Sign in").fresh().body(el("p").child("Enter your password."))
}
```

Read [`ui/page-policy`](https://navree.com/docs/ui/page-policy/) for the forms a
source takes and the pages that are fresh.

## Every component

Check this index before you call anything missing. The group and the page
come from the component catalog of the docs
(https://navree.com/docs/components/overview/).

| Group | Components |
|---|---|
| Actions | `Button`, `ButtonGroup`, `Toggle`, `ToggleGroup`, `DropdownMenu`, `ContextMenu`, `Menubar` |
| Inputs | `Field`, `Input`, `InputGroup`, `Textarea`, `NativeSelect`, `Select`, `Combobox`, `MultiSelect`, `Checkbox`, `Switch`, `RadioGroup`, `OptionCards`, `PhoneInput`, `InputOtp`, `ColorPicker`, `Upload`, `Questionnaire`, and Forms (`FormView`, `Submit`) |
| Date and time | `Calendar`, `DatePicker`, `DateRangePicker`, `TimePicker`, `DateTimePicker` |
| Display | `Card`, `Badge`, `StatusDot`, `Avatar`, `AvatarGroup`, `Item`, `KeyValues`, `Checklist`, `ChoiceCards`, Heading and Text, `Kbd`, `Attachment`, Message and Bubble, `Timeline`, `ActivityFeed`, `Trace`, FactCard and FactGrid, `Markdown`, `CodeBlock` |
| Feedback | `Alert`, `Toast`, `Empty`, `EmptyState`, `ErrorPage`, `Forbidden`, `NotFound`, `SignInRequired`, `Progress`, `Skeleton`, `Spinner` |
| Overlays | `Dialog`, `AlertDialog`, `Sheet`, `Drawer`, `Popover`, `Tooltip`, `HoverCard` |
| Layout | Stack, Row, Grid and Container, `SplitPane`, `Accordion`, `Collapsible`, `ScrollArea`, `Separator`, `AspectRatio`, `Direction`, `Carousel` |
| Navigation | the App shell (`Shell`, `AppShell`, `AppPage`), `Tabs`, `Breadcrumb`, `Pagination`, `Command`, `NavigationMenu` |
| Steps, ranges and trees | `Stepper`, `Wizard`, `Slider`, `TreeView`, `Toolbar` |
| Data | `Table`, `DataTable`, `LazyList`, Stat and Bars, `Sortable`, `SortableGrid` |
| App blocks | App styles (`AppSheet`, `AppFont`, `AppImage`), the figure tile (`Stat` with a `Trend`), the info tip (`InfoTip`), the chart skeleton (`ChartSkeleton`), the breathing guide (`BreathingGuide`), `Dock`, the day pager (`DayPager`), the copy field (`CopyField`), the auth layout (`AuthLayout`), `Picture` |
| Marketing site | `SitePage`, `SiteHeader`, `Hero`, `Section`, `LogoCloud`, `FeatureGrid`, `FeatureRows`, `StatBand`, device frames (`BrowserFrame`, `PhoneFrame`), `Testimonials`, `Pricing`, `Faq`, `CtaBand`, `Newsletter`, `LegalPage`, `SiteFooter`; in `navree::ui::marketing` |
| Page SEO | `View::seo` with `Seo`, JSON-LD (`JsonLd`, `Organization`, `WebSite`, `FaqPage`), `Sitemap`, `RobotsTxt`; in `navree::ui::seo` |
| Sign-in pages | `AuthPages` (navree-auth): sign-in, sign-up, two-factor and password pages in the app's look, in an `AuthLayout` |
| Assistant | `Conversation`, `ChatMessage`, `PromptInput`, `ToolCallCard` and `Reasoning`, `ApprovalCard`, `SurfaceFrame`, `Suggestions`, `Sources` and `Citation`, `ThreadList` (the parts of a page where people talk with an assistant; see https://navree.com/docs/ai/generative-ui/) |
| Charts | the line chart, area chart and bar chart (`Chart::line`, `area`, `bar`), the donut chart (`Donut`, and a pie), `Funnel`, the waterfall (`Waterfall`), `Sparkline`, and Reports (`Report`, for a date window); radial: `Ring`, `Rings`, `Gauge`, the day clock (`DayClock`); linear: `Meter`, mini columns (`MiniColumns`), a colour strip (`ColorStrip`), a range scale (`RangeScale`); grids: the heat map of rows by columns (`Heatmap`), the calendar heat map (`CalendarHeatmap`), the matrix heat map (`MatrixHeatmap`), the relation list (`RelationList`), the scatter chart (`Scatter`); in `navree::ui::charts`. Chart pictures (`ChartImage`, `Tile`, `Block`): a chart drawn as a PNG on the server; the `ui-image` feature, in `navree::ui::image` |
| Foundations | Foundations (tokens, sizes), Themes, the Theme builder, Icons, Flags, Commands (`Cmd`, `Reply`, `Op`), Regions, Islands (`Island`, `IslandScript`), Errors and states |

Notes on a few: `Tabs` panels can load on first show with `Tab::lazy(src)`;
`ButtonGroup::segmented()` draws buttons with an `href` as a segmented control
between places (two halves of an app), each a real link and the one you are on
`Button::current(true)` (`aria-current="page"`), in the same colours, corner and
shadow as segmented tabs; `CardVariant::Inverse`, `StatVariant::Inverse` and
`CodeBlock::inverse()` draw a card, a figure tile or a code panel on the inverse
surface (a dark card on a light page), everything in them reading the flipped
colours; `CodeBlock::without_bar()` (the copy button over the corner),
`.copy_text("Copy")` (a word, not an icon), `.wrap()` and `.plain()` (no token
colours) draw a code panel with no header; `KeyValues::new().rows([KeyValue::new(key, value)])` is the facts of one thing as a description list, in a
`Plain`, `Divided` or `Summary` look, with `Spacing` steps for the rhythm: use it, not `Row`s of two
`Text`s; `ChoiceCards::new(label).cards([ChoiceCard::link(title, href).chosen(..)])`
is cards for one choice, links (`aria-current`) or buttons (`aria-pressed`)
in a `Tile`, `Large`, `Row` or `List` look; in a form use `OptionCards`;
`Checklist::new().item(ChecklistItem::new(text))` is a short list of lines each led by a tick
(`ChecklistItem::status(badge, text)` by a badge, `plain(text)` by nothing), in a `Compact`, `Body` or
`Large` look: use it, not a `Stack` of `Row`s with an icon; `StatusDot::new(word).tone(..)` is a dot and a word with no chip;
`Timeline::variant(TimelineVariant::Plain)` a log with no rail or dots;
`FactGrid::min_tile(px)` tiles narrower than 14 rem; `Card::raised()` the
theme's soft shadow under a card; `Popover::icon_only(id, icon, label)` and
`Popover::trigger_label(..)` name the button that opens a popover;
`ThreadList::group(label, threads)` lists conversations under "Today" and
"Earlier";
`Alert` has `AlertTone::Info` (the info colour), `.tinted()` (the surface and the
border a tint of the tone, the words in the tone toward the text, checked for contrast),
`.without_icon()` and `.inline()` (title and words on a line, the actions at the
end), where a design has a coloured band: use them, not a `Card` in a colour;
A `Meter` in a card that already has a title takes `.hide_title()`, `.table(TableMode::ScreenReader)`
(no title and no "Show table", the table kept for a screen reader) and `.pill()` with `.height(12)`; a
segment's `Ink::tone(..).soft()` is half its colour mixed into the surface;
`Toast` has four tones, a title and one action; `Message` and `Bubble` draw
a chat; `Empty` is the plain version of `EmptyState`; `Table` is the small
static table and `DataTable` the paged, sorted, filtered one; `Pagination`
puts page links under a static list; `Stat` shows a figure with its change
and `Bars` a small bar chart drawn on the server; `Text::tone(Tone::Danger)`
(or `Success`, `Warning`, `Info`) colours a figure or a phrase, in a table
cell too, where a `Badge` pill would say too much. `Text::mono()` draws an id, a code or an
amount in the mono face with no chip behind it (`Text::code` is the chip), and
`Text::strong()` the medium weight; use them in a sentence, a cell or a card's
line, not a `Text::code`. A real chart is a
`Chart` (line, area or bar, with series, stacks and a table of the same
numbers), a `Donut`, a `Funnel` or a `Sparkline` under a `Stat`; a `Report`
reads its window from the address and counts per period.
`Avatar::initials(name)` draws a person's or an organisation's initials,
with `.tone(..)` for a tint, `.solid()` for the accent's fill, `.solid_in(tone)`
for a tone's fill with the page's own ground as its ink (a blue or teal
organisation tile; every tone the stylesheet names passes contrast) and
`.shape(AvatarShape::Circle)` for a round one; `Sizes::avatar(px)` sets the
default avatar's side in the theme; `AvatarGroup`
overlaps avatars and counts the rest in a `+N` tile; `Trace` lists the steps
of a run (an agent, an import) with a spoken state each; `ColorPicker` is the
browser's colour field, posting `#rrggbb`; `DateTimePicker` puts a date and a
time side by side and posts one value (`2026-11-12T14:30`); `Questionnaire` asks one question
at a time, each drawn again by the server, so it needs no script. A `Ring`
shows one score or a value toward a goal, `Rings` up to six against their
own goals, a `Gauge` a value on an open arc whose scale may start above zero,
and the day clock a value per hour round a face; a `Meter` splits one whole
into parts, mini columns split several items the same way, a colour strip
colours each slot of time and a range scale places one reading between two
ends; the calendar heat map shows a habit over months, the matrix heat map
and the relation list how measures move together, and the scatter chart a
cloud of pairs ([`references/charts.md`](references/charts.md)). A
`SortableGrid` is one grid of tiles that people put in their own order and
take away (a dashboard's tiles, the blocks of a home-screen widget): it posts
the whole order a moment after the last change, and the server reads it with
`GridOrder` and `arrange`, which trusts nothing in the post
(https://navree.com/docs/components/sortable-grid/); for moves between lists,
or a long list, use `Sortable`. Chart pictures are for a place that shows only
an image (a home-screen widget, an email, a link preview): `ChartImage` draws
a ring, rings, a gauge, a sparkline or a `Tile` of blocks as a PNG in the
theme's colours and answers with an `ETag` and `Cache-Control: private,
no-cache` (`.cache_control(..)` says another); it is the `ui-image` feature of
`navree`, off by default (https://navree.com/docs/components/chart-image/). An
`Island` is a part of a page that a script of your own draws in the browser (a
map, an editor): the script is an `IslandScript` compiled into the app with a
size ceiling the compiler checks, and the server writes the island's props
and what shows before the script runs (https://navree.com/docs/ui/islands/). The
marketing blocks draw a public site from the same app with no script, and
`View::seo` writes its head
([`references/app-and-site-blocks.md`](references/app-and-site-blocks.md)).

## Common mistakes

- A page route without the `!` prefix: it lands under `/api`, and its
  errors are JSON.
- No `UiModule` in the app root, or `UiOnDemand` standing in for it: there
  are no toolkit files and no error pages.
- `style=""`, a `class`, an `on*` attribute or a `<script>` in a page. They
  are dropped or refused. Use a component, a `Cmd`, a component of your own
  (a `UiExtension`), or record a gap.
- Drawing every row of a big table into the page. Page it, or use a
  `LazyList`.
- Two `DataTable`s on one page. They would share the address. Give the
  second its own route or a `Region`.
- Putting every option of a growing set in a `Select`. Search on the server
  with a `Combobox`.
- Trusting the option a form posted. Check it with `all_pickable`.
- Using `Timestamp::now()` for "today" in a picker. Pass the date in, in the
  person's zone (`navree-time-zones`).
- Marking a link `.prefetch()` whose `GET` changes something.
- Reading a redirect target from the request without `ReturnTo`: it is an
  open redirect. For a link or a region source that holds an address your own
  code wrote, use `LocalHref`; for one taken from a request, `ReturnTo`
  (one absolute path of this site). Both refuse white space, a control or an
  invisible character at the start, and an address that has one becomes `#`
  through `From`, so percent-encode what a request gave before it goes into an
  address.
- Showing rich text from the database with no wrapper: wrap it in an element
  marked `data-ui-stored` (`el("div").flag("data-ui-stored", true)
  .child(SafeHtml::trusted(html))` with the toolkit's `SafeHtml`, on text
  already cleaned by `navree-validation`), as `Markdown` is. The runtime acts on no
  hook inside it. An `HtmlPolicy` that allows `data-ui-*`, `data-genui*`,
  `form`, `formaction`, `formmethod`, `formenctype`, `formtarget`, `popover`,
  `popovertarget`, `popovertargetaction`, `command`, `commandfor`,
  `autofocus`, `accesskey` or `contenteditable` is refused at boot.
- A region, lazy tab or lazy sidebar group whose source is not a `LocalHref`,
  or a `poll` under one second: it has no source, and a poll is held to one
  second.
- Skipping the empty, failed, read-only and forbidden states.
- Telling the owner a component is missing without checking the index and
  `crates/navree-ui/README.md`.

## Docs

- https://navree.com/docs/ui/overview/
- https://navree.com/docs/ui/choosing-a-ui/
- https://navree.com/docs/ui/app-shell/
- https://navree.com/docs/ui/forms/
- https://navree.com/docs/ui/data-table/
- https://navree.com/docs/ui/regions/
- https://navree.com/docs/ui/commands-and-ops/
- https://navree.com/docs/ui/errors-and-states/
- https://navree.com/docs/ui/themes/
- https://navree.com/docs/ui/theme-builder/
- https://navree.com/docs/ui/dates/
- https://navree.com/docs/ui/drag-and-drop/
- https://navree.com/docs/ui/foundations/
- https://navree.com/docs/ui/icons/
- https://navree.com/docs/ui/flags/
- https://navree.com/docs/ui/app-styles/
- https://navree.com/docs/ui/your-own-components/
- https://navree.com/docs/ui/extension-contract/
- https://navree.com/docs/ui/page-policy/
- https://navree.com/docs/ui/marketing-sites/
- https://navree.com/docs/ui/seo/
- https://navree.com/docs/components/overview/
- https://navree.com/docs/basics/errors/
