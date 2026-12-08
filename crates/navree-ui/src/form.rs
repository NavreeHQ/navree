//! Forms from a validated struct: [`Form`] (derived), [`FormView`] (draws it)
//! and [`Submit`] (reads it back).
//!
//! The struct is the one source: its doc comments are the labels, its types
//! pick the widgets, and its `#[validate]` rules set `required`, `maxlength`,
//! `min` and, when a rule says `browser`, `pattern` in the browser, and run again on
//! the server.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::marker::PhantomData;
use std::panic::RefUnwindSafe;
use std::sync::Arc;

use http::header::{ALLOW, CONTENT_TYPE, COOKIE, ORIGIN};
use http::request::Parts;
use http::{HeaderValue, Method, StatusCode};
use navree_config::Config;
use navree_datetime::{Date, Time};
use navree_http::body::{BodyLimit, read_body};
use navree_http::csrf::TokenChecked;
use navree_http::extract::{FromRequest, Request, urlencoded};
use navree_http::response::{IntoResponse, Response};
use navree_http::{AppError, HttpOptions};
use navree_kernel::AppContext;
use navree_validation::{AppMessages, Rule, Validate, Violations, check_async_rules};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

pub use navree_validation::{FieldRules, RuleTable};

use crate::charts::Grouping;
use crate::components::{
    Alert, AlertTone, Button, ButtonVariant, Checkbox, Field, Input, InputGroup, InputKind,
    NativeSelect, RadioGroup, Size, Switch, Textarea,
};
use crate::dates::{DateLocale, DatePicker, DateTimePicker, TimePicker};
use crate::html::Href;
use crate::localize::ReaderWords;
use crate::node::{Element, Node, Uses, el};
use crate::op::{Envelope, Op};
use crate::shell::AppShell;
use crate::view::View;

impl Widget {
    /// Whether the field holds a list of values: a multi select or chips that are on and off.
    pub(crate) const fn is_list(self) -> bool {
        matches!(self, Self::Multi | Self::MultiChips)
    }

    /// Whether the field is one choice of a few the toolkit lists, drawn as cards, segments
    /// or chips: a post is held to its choices.
    pub(crate) const fn is_listed_choice(self) -> bool {
        matches!(
            self,
            Self::OptionCards | Self::OptionRows | Self::Segmented | Self::Chips | Self::MultiChips
        )
    }
}

/// How a field is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Widget {
    /// A single-line input.
    Input(InputKind),
    /// A multi-line input.
    Textarea {
        /// Its height in rows.
        rows: u32,
    },
    /// The browser's select.
    Select,
    /// A styled listbox over a native select ([`Select`](crate::Select)).
    Listbox,
    /// A searchable list ([`Combobox`](crate::Combobox)): the options are the form's
    /// options, or are searched on the server with [`FormView::search`].
    Combobox,
    /// Many choices as chips ([`MultiSelect`](crate::MultiSelect)), for a field of the
    /// type [`Many`].
    Multi,
    /// Radio buttons.
    Radio,
    /// One choice of a few as cards, one real radio per card
    /// ([`OptionCards`](crate::OptionCards)): the title, description, icon, badge and
    /// amount of each card come from the field's type (`#[option(description = ..)]`), or
    /// from [`FormView::cards`].
    OptionCards,
    /// The same as [`Widget::OptionCards`], drawn as rows one under another, each led by a
    /// radio ring and ended by a badge or an amount.
    OptionRows,
    /// One choice of a few as joined segments on a track, real radios underneath
    /// (a [`ToggleGroup`](crate::ToggleGroup) in its `Segmented` look).
    Segmented,
    /// One choice of a few as chips, real radios underneath (a
    /// [`ToggleGroup`](crate::ToggleGroup) in its `Chips` look).
    Chips,
    /// Many choices as chips that are on and off, real checkboxes underneath, for a field
    /// of the type [`Many`]. `#[form(widget = chips)]` on a `Many<T>` is this.
    MultiChips,
    /// A checkbox.
    Checkbox,
    /// A switch.
    Switch,
    /// An amount of money, typed like `12,500.50`.
    Money,
    /// A date from a calendar in a popover, typed by the locale's rules; a native
    /// date field with JavaScript off.
    DatePicker,
    /// A time of day typed or chosen from a list; a native time field with
    /// JavaScript off.
    TimePicker,
    /// A date and time of day together ([`DateTimePicker`]): a
    /// date box with its calendar and a time box with its list; a native
    /// `datetime-local` field with JavaScript off.
    DateTimePicker,
    /// A phone number with a country picker (a [`PhoneInput`](crate::PhoneInput)
    /// with the `phone` feature, else a `tel` input). It posts the number as
    /// typed and the country as `{name}_country`, and the server reads the
    /// number in that country.
    Phone,
    /// The phone input on a text field (`#[form(widget = phone)]` on a
    /// `String`): the field gets the number in E.164, and a number that isn't
    /// valid, or has an extension (which E.164 has no room for), is refused.
    PhoneText,
    /// A [`Slider`](crate::Slider) on a number (`#[form(widget = slider)]`). Its grid
    /// is the field's `slider` function, or the field's `range` rule (0 to 100 without
    /// one) in steps of 1, and [`decode`] refuses a value off the grid.
    Slider,
    /// A file, drawn as an [`Upload`](crate::Upload) (`#[form(widget = file)]` on a
    /// `String` or an `Option<String>`): the field gets the stored file's path on its
    /// disk. With [`FormView::upload`] and [`Upload::send_to`](crate::Upload::send_to)
    /// the module sends a chosen file at once and the form posts its key
    /// ([`file_key_for`](crate::upload::file_key_for)); with no script the form is a
    /// multipart form and [`Submit`] stores the file through the app's `Uploads`. A key is
    /// refused unless the app signed it for the person posting and for the folder of the
    /// field's `Uploads`, it has not expired, and its file still fits the field's limits.
    File,
    /// A field drawn by a control of your own ([`FieldControl`], written
    /// `#[form(control = PATH)]` on a derived form): the control draws it, and the value it
    /// posts is held to the control's own check before the field's type reads it, wherever the
    /// toolkit reads the form ([`FieldControl`] lists where).
    Control(Control),
}

impl Widget {
    /// Whether it is the phone input, on a phone type or on text.
    pub fn is_phone(self) -> bool {
        matches!(self, Widget::Phone | Widget::PhoneText)
    }
}

/// A form field of your own: what draws it, and the server's check of the value it posts.
///
/// A control is a plain value of a type you write, kept in a `static` so that a form can name
/// it: `#[form(control = PIN_CODE)]` on a field of a derived form that holds one value (on a
/// field whose type is written with [`Many`] it stops the build; the derive reads how the type is
/// written and does not see through a type alias), [`Widget::Control`] on a form described at run
/// time, and [`EditCell::control`](crate::table::EditCell::control) in a table cell. Its
/// [`name`](FieldControl::name) is the namespace of the plugin that ships it, a dot and a name of
/// its own: `geo.location`.
///
/// What a control draws is one form field named as the field is, drawn inside the field's own
/// box, which gives it its label, its help and its error. When that field is hidden, the
/// control marks the part a person uses `data-field-control` and labels it. A control keeps to
/// the rules of the toolkit's parts: its own parts are elements with a slot of its namespace, a
/// colon and a word, and every form field inside it is disabled when the field is.
/// [`kit::assert_control`](crate::kit::assert_control) checks them in a test.
///
/// A control whose value is a secret, such as a password or a one-time code, says so with
/// [`secret`](FieldControl::secret), and the toolkit keeps the value as it keeps a password
/// input's: it is never shown again, given back or kept in a draft.
///
/// The check runs where the toolkit reads a form, before the field's type reads the value. What
/// reads the form decides what the check is given:
///
/// - The app and its configuration: a derived form read with [`Submit`], which finds them
///   itself, and, given a [`Language`] made by `Language::of`, [`decode_for`],
///   `TestView::submit_as_for`, a step of a [`Wizard`](crate::Wizard), a draft read back with
///   [`Draft::read_for`](crate::Draft::read_for), a described form through [`check_controls`],
///   and an inline edit through [`EditedValue::read`](crate::table::EditedValue::read).
/// - Neither, so a check that needs them refuses: [`decode`], [`decode_with`],
///   [`Draft::read`](crate::Draft::read), `TestView::submit_as`, and those above given a
///   [`Language`] made with `new` or `english`, as a wizard's own language is.
/// - No check at all: the HTTP crate's own `Form<T>` (`navree::http::Form`), `Json<T>` and
///   `Query<T>`, which know nothing of controls; the text [`Rejected::values`] and
///   [`Draft::value`](crate::Draft::value) give back as it was posted; and
///   [`EditedValue::text`](crate::table::EditedValue::text) and `read_built_in`.
///
/// So read a form that has a control in one of the ways the first item lists.
///
/// A control is one value for the life of the program, shared by every request, so it is
/// `Send`, `Sync` and [`RefUnwindSafe`]: a form that holds one can cross a caught panic as a
/// form without one can. A unit struct, as below, is all three. A control that keeps state
/// behind a lock that is not `RefUnwindSafe`, such as a cache from another crate, wraps it in
/// [`AssertUnwindSafe`](std::panic::AssertUnwindSafe).
///
/// ```
/// use navree_ui::form::{Control, ControlCx, ControlField, FieldControl};
/// use navree_ui::{Node, el};
/// use navree_validation::AppMessages;
///
/// /// A six-digit pin code, typed in one box.
/// struct PinCode;
///
/// impl FieldControl for PinCode {
///     fn name(&self) -> &'static str {
///         "app.pin-code"
///     }
///
///     fn draw(&self, field: &ControlField<'_>) -> Node {
///         el("input")
///             .attr("type", "text")
///             .attr("name", field.name.to_owned())
///             .attr("inputmode", "numeric")
///             .into()
///     }
///
///     fn check(&self, value: &str, _cx: &ControlCx<'_>) -> Result<(), String> {
///         if value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_digit()) {
///             Ok(())
///         } else {
///             Err("Enter a six-digit pin code".to_owned())
///         }
///     }
/// }
///
/// static PIN_CODE: PinCode = PinCode;
///
/// let control = Control::new(&PIN_CODE);
/// let messages = AppMessages::default();
/// let cx = ControlCx::new(&messages, None, None);
/// assert!(control.check("141001", &cx).is_ok());
/// assert_eq!(control.check("14100", &cx), Err("Enter a six-digit pin code".to_owned()));
/// ```
pub trait FieldControl: Send + Sync + RefUnwindSafe {
    /// The control's name: the namespace of the plugin that ships it, a dot and a name of its
    /// own, like `geo.location`.
    fn name(&self) -> &'static str;

    /// Draws the control. What posts is a form field named `field.name`, drawn outside the
    /// control's owned bodies: it is the element a person uses, or the control marks that one
    /// `data-field-control`. The field's box (its label, help and error) is drawn around what
    /// this returns, and the first form field in it, or the first part marked
    /// `data-field-control`, gets the field's id and its `aria-describedby`: the control sets
    /// neither on that part.
    fn draw(&self, field: &ControlField<'_>) -> Node;

    /// The server's check of a posted value, before the field's type reads it: `Err` is the
    /// message shown. It is called only through [`Control::check`], where the trait's own docs
    /// say and nowhere else, and runs once for each posted pair of the field (or once on empty
    /// text when a required field is left out). In a form, when the check refuses a text that the
    /// field's type cannot read either, the check's message is the field's one error; a text the
    /// check accepts and the type cannot read gets [`parse_error`](Self::parse_error) when it
    /// returns `Some`, else the form's own words for a value that is not valid.
    ///
    /// A check that cannot do its work without the app or the configuration (`cx.app()` or
    /// `cx.config()` is `None`) refuses the value: a value that could not be checked is not
    /// accepted. [`decode`] and [`decode_with`] give a check neither, and neither does a
    /// [`Language`] made with `new` or `english`, so a form whose controls need them is read
    /// with a [`Language`] made by `Language::of`, as [`Submit`] reads it. The default check
    /// accepts every value.
    fn check(&self, value: &str, cx: &ControlCx<'_>) -> Result<(), String> {
        let _ = (value, cx);
        Ok(())
    }

    /// What to say when [`check`](Self::check) accepted `value` and the field's type could not
    /// read it, in a form or in a table cell (`EditedValue::read`): `Some` is the message shown
    /// in place of the form's own words for a value that is not valid, unless the field sets its
    /// own `error`. `None` keeps the form's words.
    fn parse_error(&self, value: &str, cx: &ControlCx<'_>) -> Option<String> {
        let _ = (value, cx);
        None
    }

    /// Whether the value is a secret, such as a password or a one-time code. A secret is kept as
    /// a password input's is: a refused form never shows it again, [`Rejected::values`] never
    /// gives it back, a [`Wizard`](crate::Wizard) never keeps it in its draft, and `draw` is
    /// given no value, in a form and in a table cell alike. A field drawn by a control under a
    /// password's name (`password`, `new_password`) is a secret whatever this says. By default,
    /// it is not one.
    fn secret(&self) -> bool {
        false
    }

    #[doc(hidden)]
    fn __navree_control_type(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
}

/// What a control's check may read: the app's validation messages, and, when the value arrives
/// through an app, the app and its configuration.
///
/// `config()` is the whole of the app's configuration, every section, not only the plugin's
/// own. A check is given no request: nothing of who posts the value or in which workspace, so a
/// rule that depends on them belongs in the handler. And it runs synchronously while the form is
/// read: it reads what is in memory and waits on nothing, since input or output of its own
/// would hold the thread that reads the form.
///
/// ```
/// use navree_ui::form::ControlCx;
/// use navree_validation::AppMessages;
///
/// // A check run with no app, as `decode` runs it.
/// let messages = AppMessages::default();
/// let cx = ControlCx::new(&messages, None, None);
/// assert!(cx.app().is_none());
/// assert!(cx.config().is_none());
/// ```
pub struct ControlCx<'a> {
    messages: &'a AppMessages,
    app: Option<&'a AppContext>,
    config: Option<&'a Config>,
}

impl<'a> ControlCx<'a> {
    /// A context for a control's own tests, and for a reader that has no [`Language`].
    pub fn new(
        messages: &'a AppMessages,
        app: Option<&'a AppContext>,
        config: Option<&'a Config>,
    ) -> ControlCx<'a> {
        ControlCx {
            messages,
            app,
            config,
        }
    }

    /// The app's validation messages, in the reader's language.
    pub fn messages(&self) -> &AppMessages {
        self.messages
    }

    /// The app, when the value arrives through one: [`Submit`], `EditedValue::read`, a wizard
    /// step, a draft read with `read_for`, [`check_controls`]. `None` from [`decode`] and
    /// [`decode_with`], and from a [`Language`] made with `new` or `english`.
    pub fn app(&self) -> Option<&AppContext> {
        self.app
    }

    /// The app's configuration, read synchronously (`Config::section`), when the app has one.
    /// It reads the configuration files: options a module sets in code reach a check through
    /// `app()` and its `contributions` method, which is synchronous too.
    pub fn config(&self) -> Option<&Config> {
        self.config
    }
}

/// A control of your own, as a form names it: a copy of a reference to a value of a type that
/// implements [`FieldControl`], kept in a `static`.
///
/// ```
/// use navree_ui::form::{Control, ControlField, FieldControl, Widget};
/// use navree_ui::{Node, el};
///
/// struct Swatch;
///
/// impl FieldControl for Swatch {
///     fn name(&self) -> &'static str {
///         "app.swatch"
///     }
///
///     fn draw(&self, field: &ControlField<'_>) -> Node {
///         el("input")
///             .attr("type", "color")
///             .attr("name", field.name.to_owned())
///             .into()
///     }
/// }
///
/// static SWATCH: Swatch = Swatch;
///
/// let control = Control::new(&SWATCH);
/// assert_eq!(control.name(), "app.swatch");
/// assert_eq!(Widget::Control(control), Widget::Control(Control::new(&SWATCH)));
/// ```
#[derive(Clone, Copy)]
pub struct Control(&'static dyn FieldControl);

impl Control {
    /// A control for forms to name.
    pub const fn new(control: &'static dyn FieldControl) -> Control {
        Control(control)
    }

    /// The control's name, as [`FieldControl::name`] gives it.
    pub fn name(&self) -> &'static str {
        self.0.name()
    }

    /// The control itself.
    pub fn get(&self) -> &'static dyn FieldControl {
        self.0
    }

    /// The one function a control's check is run through, wherever it runs: `Err` is the message
    /// the field shows.
    pub fn check(&self, value: &str, cx: &ControlCx<'_>) -> Result<(), String> {
        self.0.check(value, cx)
    }

    /// What the control says when [`check`](Self::check) accepted `value` and the field's type
    /// could not read it (`None` keeps the form's own words).
    pub fn parse_error(&self, value: &str, cx: &ControlCx<'_>) -> Option<String> {
        self.0.parse_error(value, cx)
    }

    /// The concrete type name of the control behind the reference.
    pub(crate) fn type_name(&self) -> &'static str {
        self.0.__navree_control_type()
    }
}

/// Two controls are the same when their names and concrete types are.
impl PartialEq for Control {
    fn eq(&self, other: &Self) -> bool {
        self.name() == other.name() && self.type_name() == other.type_name()
    }
}

impl Eq for Control {}

impl std::fmt::Debug for Control {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Control").field(&self.name()).finish()
    }
}

/// What a control is drawn for: one field of a form, or one cell of a table.
///
/// The struct is non-exhaustive, so a field can be added without breaking a control written
/// before it: a control reads the fields it needs, and a caller builds one with
/// [`new`](Self::new) and its setters.
///
/// ```
/// use navree_ui::form::ControlField;
///
/// let field = ControlField::new("drop_at").value("Ludhiana").required(true);
/// assert_eq!(field.name, "drop_at");
/// assert_eq!(field.id, "drop_at");
/// assert_eq!(field.value, Some("Ludhiana"));
/// assert!(field.required);
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct ControlField<'a> {
    /// The name the field's value posts as: the form field the control draws is named so.
    pub name: &'a str,
    /// The id the field gives the part it ties (the first form field in what the control
    /// draws, or the first part marked `data-field-control`): unique per cell in a table.
    pub id: &'a str,
    /// The field's label.
    pub label: &'a str,
    /// The label element's id, for a part that is not an input (`aria-labelledby`). `None` in
    /// a table cell, where the control uses `aria-label` with the label's text.
    pub label_id: Option<&'a str>,
    /// The value the field holds, as text.
    pub value: Option<&'a str>,
    /// Whether the field must be filled in.
    pub required: bool,
    /// Whether an error stands on the field.
    pub invalid: bool,
    /// Whether the field is read-only for this person: every form field the control draws is
    /// disabled.
    pub disabled: bool,
    /// The hint while the field is empty.
    pub placeholder: Option<&'a str>,
    /// The ids of the field's help and error, for the control's parts other than the one the
    /// field ties: the field gives that one its `aria-describedby` itself.
    pub described_by: Option<&'a str>,
}

impl<'a> ControlField<'a> {
    /// A field named `name`, its id and label `name`, nothing else set.
    pub fn new(name: &'a str) -> ControlField<'a> {
        ControlField {
            name,
            id: name,
            label: name,
            label_id: None,
            value: None,
            required: false,
            invalid: false,
            disabled: false,
            placeholder: None,
            described_by: None,
        }
    }

    /// Sets the id the field gives the part it ties.
    pub fn id(mut self, id: &'a str) -> Self {
        self.id = id;
        self
    }

    /// Sets the field's label.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// Sets the value the field holds.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
    }

    /// Sets whether the field must be filled in.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Sets whether an error stands on the field.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets whether the field is read-only.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the id of the label element.
    pub fn label_id(mut self, label_id: Option<&'a str>) -> Self {
        self.label_id = label_id;
        self
    }

    /// Sets the hint while the field is empty.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    /// Sets the ids of the field's help and error.
    pub fn described_by(mut self, described_by: &'a str) -> Self {
        self.described_by = Some(described_by);
        self
    }
}

/// One field of a [`Form`]. The derive writes these, with [`new`](Self::new) and its setters:
/// the struct is non-exhaustive, so a field can be added without breaking a form that was
/// derived before it.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct FormField {
    /// The name it posts as.
    pub name: &'static str,
    /// Its label.
    pub label: &'static str,
    /// How it's drawn.
    pub widget: Widget,
    /// An `Option`: it may be left empty.
    pub optional: bool,
    /// The hint while empty.
    pub placeholder: Option<&'static str>,
    /// The help below it.
    pub help: Option<&'static str>,
    /// A select's empty first choice.
    pub prompt: Option<&'static str>,
    /// The message for any failed rule, in place of the rule's own.
    pub error: Option<&'static str>,
    /// Another field drawn inside this one's input group.
    pub addon: Option<&'static str>,
    /// Takes focus when the page loads.
    pub autofocus: bool,
    /// Takes the whole width of the form.
    pub wide: bool,
    /// Columns to span in a 12-column form grid (`2`, `3`, `4`, `6`, `8`, `9` or `12`).
    /// `None` defaults to half width (`6` columns, two-up), matching the form's two-column layout.
    pub span: Option<u8>,
    /// Server-backed search endpoint for [`Widget::Combobox`] or [`Widget::Multi`]
    /// (`#[form(search = "/options/leads")]`).
    pub search: Option<&'static str>,
    /// Show a clear button on [`Widget::Combobox`] when a value is selected.
    pub clearable: bool,
    /// A select's or radio group's choices: `(value, label)`.
    pub options: &'static [(&'static str, &'static str)],
    /// What each of an option cards field's cards says beyond its title.
    pub cards: &'static [OptionCardSpec],
    /// The most values a [`Many`] field takes: the browser stops at it, and
    /// [`decode`] refuses a post that goes past it.
    pub max: Option<u32>,
    /// A [`navree_datetime::Timestamp`]: the date and time a browser posts have no zone, and are
    /// read as UTC. A value posted with its own offset is read with it, and the year is
    /// held to the calendar in UTC too.
    pub instant: bool,
    /// A `Decimal`: a number with more than 28 decimal places is refused, not rounded.
    pub decimal: bool,
    /// A date picker's rules, from `#[form(date_rules = path)]`: the function that gives the
    /// days that can't be chosen. The picker draws them for the browser, and [`decode`]
    /// holds the posted value to them, so the rules are written once and a value drawn as
    /// off is refused by the server. A `custom` rule is for what the rules can't say.
    pub date_rules: Option<fn() -> crate::dates::DateRules>,
    /// A time picker's rules, from `#[form(time_rules = path)]`, used the same way.
    pub time_rules: Option<fn() -> crate::dates::TimeRules>,
    /// A slider's grid, from `#[form(slider = path)]`: the function that gives its
    /// minimum, maximum and step. The slider draws it for the browser, and [`decode`]
    /// holds the posted value to it.
    pub slider: Option<fn() -> crate::flow::SliderSpec>,
    /// A secret, kept as a password input's is: a refused form never shows it again, a wizard
    /// never keeps it, and a control draws it with no value. The derive sets it on a field drawn
    /// by a control under a password's name (`password`, `new_password`). A password input, and
    /// a field whose control says its value is a secret ([`FieldControl::secret`]), are secrets
    /// without it.
    pub secret: bool,
    /// Its text is drawn in the page's mono face (`#[form(mono)]`): a field typed into, such as
    /// a tax number or a key.
    pub mono: bool,
    /// Its height, a step of the theme's field sizes (`#[form(size = lg)]` on the field, or on
    /// the struct for every field). [`Size::Md`], the default, is the height fields have.
    pub size: Size,
    /// The heading of the section this field starts (`#[form(section = "..")]`): it and the
    /// fields after it, up to the next that starts one, are drawn together under it.
    pub section: Option<&'static str>,
    /// The line of help under the heading of the section it starts (`section_help = ".."`).
    pub section_help: Option<&'static str>,
    /// A number drawn as a [`NumberStepper`](crate::NumberStepper): `#[form(stepper)]`.
    pub stepper: bool,
    /// The browser lets typing run past the length rule's most (`#[form(type_past_max)]`): the
    /// field has no `maxlength`, so a person sees all they typed and the field's error says why
    /// it is too long. The server holds the post to the rule as before. For a most that is a
    /// warning, such as a sender name that phones cut short.
    pub type_past_max: bool,
}

impl FormField {
    /// A field named `name` (as it posts), labelled `label` and drawn as `widget`, with no
    /// hint, rule or choice. The setters below are for the rest.
    pub const fn new(name: &'static str, label: &'static str, widget: Widget) -> Self {
        Self {
            name,
            label,
            widget,
            optional: false,
            placeholder: None,
            help: None,
            prompt: None,
            error: None,
            addon: None,
            autofocus: false,
            wide: false,
            span: None,
            search: None,
            clearable: false,
            options: &[],
            cards: &[],
            max: None,
            instant: false,
            decimal: false,
            date_rules: None,
            time_rules: None,
            slider: None,
            secret: false,
            mono: false,
            size: Size::Md,
            section: None,
            section_help: None,
            stepper: false,
            type_past_max: false,
        }
    }

    /// Sets whether it may be left empty.
    pub const fn optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }

    /// Sets the hint while empty.
    pub const fn placeholder(mut self, placeholder: Option<&'static str>) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Sets the help below it.
    pub const fn help(mut self, help: Option<&'static str>) -> Self {
        self.help = help;
        self
    }

    /// Sets a select's empty first choice.
    pub const fn prompt(mut self, prompt: Option<&'static str>) -> Self {
        self.prompt = prompt;
        self
    }

    /// Sets the message for any failed rule.
    pub const fn error(mut self, error: Option<&'static str>) -> Self {
        self.error = error;
        self
    }

    /// Sets the field drawn inside this one's input group.
    pub const fn addon(mut self, addon: Option<&'static str>) -> Self {
        self.addon = addon;
        self
    }

    /// Sets whether it takes focus when the page loads.
    pub const fn autofocus(mut self, autofocus: bool) -> Self {
        self.autofocus = autofocus;
        self
    }

    /// Sets whether it takes the whole width of the form.
    pub const fn wide(mut self, wide: bool) -> Self {
        self.wide = wide;
        self
    }

    /// Sets how many of a 12-column form grid's columns the field spans (`2`, `3`, `4`, `6`,
    /// `8`, `9` or `12`).
    pub const fn span(mut self, span: Option<u8>) -> Self {
        self.span = span;
        self
    }

    /// Sets the server-backed search URL for a combobox or multi-select field.
    pub const fn search(mut self, search: Option<&'static str>) -> Self {
        self.search = search;
        self
    }

    /// Shows a clear button on a combobox when a value is selected.
    pub const fn clearable(mut self) -> Self {
        self.clearable = true;
        self
    }

    /// Sets a select's or radio group's choices.
    pub const fn options(mut self, options: &'static [(&'static str, &'static str)]) -> Self {
        self.options = options;
        self
    }

    /// Sets what each card of an option cards field says beyond its title.
    pub const fn cards(mut self, cards: &'static [OptionCardSpec]) -> Self {
        self.cards = cards;
        self
    }

    /// Sets the most values a [`Many`] field takes.
    pub const fn max(mut self, max: Option<u32>) -> Self {
        self.max = max;
        self
    }

    /// Sets whether it is a `Timestamp`.
    pub const fn instant(mut self, instant: bool) -> Self {
        self.instant = instant;
        self
    }

    /// Sets whether it is a `Decimal`.
    pub const fn decimal(mut self, decimal: bool) -> Self {
        self.decimal = decimal;
        self
    }

    /// Sets a date picker's rules.
    pub const fn date_rules(mut self, rules: Option<fn() -> crate::dates::DateRules>) -> Self {
        self.date_rules = rules;
        self
    }

    /// Sets a time picker's rules.
    pub const fn time_rules(mut self, rules: Option<fn() -> crate::dates::TimeRules>) -> Self {
        self.time_rules = rules;
        self
    }

    /// Sets a slider's grid.
    pub const fn slider(mut self, grid: Option<fn() -> crate::flow::SliderSpec>) -> Self {
        self.slider = grid;
        self
    }

    /// Sets whether it holds a secret.
    pub const fn secret(mut self, secret: bool) -> Self {
        self.secret = secret;
        self
    }

    /// Whether what it holds is a secret: a password input, a field marked `secret`, or a field
    /// whose control says its value is one.
    pub(crate) fn is_secret(&self) -> bool {
        self.secret
            || self.widget == Widget::Input(InputKind::Password)
            || matches!(self.widget, Widget::Control(control) if control.get().secret())
    }

    /// Sets whether its text is drawn in the mono face.
    pub const fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Sets its height's step.
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Draws a number as a [`NumberStepper`](crate::NumberStepper): `#[form(stepper)]` on a field
    /// that is a number writes it. It changes how the field looks and what it posts not at all.
    pub const fn stepper(mut self, stepper: bool) -> Self {
        self.stepper = stepper;
        self
    }

    /// Sets whether typing may run past the length rule's most, as the field of the same
    /// name says.
    pub const fn type_past_max(mut self, type_past_max: bool) -> Self {
        self.type_past_max = type_past_max;
        self
    }

    /// Starts a section here, under `heading` and, when there is one, a line of `help`: this
    /// field and the ones after it, up to the next that starts a section, are drawn in a group
    /// of their own, in the order the form declares them. It links the looks stylesheet.
    /// `#[form(section = "..", section_help = "..")]` on a field of a derived form writes it.
    pub const fn section(mut self, heading: &'static str, help: Option<&'static str>) -> Self {
        self.section = Some(heading);
        self.section_help = help;
        self
    }
}

/// A struct that can be drawn as a form. `#[derive(Form)]` implements it.
pub trait Form {
    /// The form's id.
    const ID: &'static str;
    /// Its fields, in order.
    const FIELDS: &'static [FormField];
    /// Its rules.
    const RULES: &'static [FieldRules];

    /// The current values, as text, for an edit form.
    fn values(&self) -> Vec<(&'static str, String)>;

    /// The database rules (`unique`, `exists`) [`Submit`] runs once the form's own rules
    /// pass, in the request's unit of work, as `ValidAsync` runs them for an API: a
    /// failed one is a field error under its field, in the app's words. `#[derive(Form)]`
    /// gives the type's own `navree_validation::AsyncRules` here, so a struct that
    /// implements them needs nothing more (a generic struct doesn't get them). None by
    /// default.
    fn database_rules(&self) -> Vec<navree_validation::AsyncRule> {
        Vec::new()
    }
}

/// What `#[derive(Form)]` uses to find a type's `AsyncRules`: the rules of a type
/// that implements them, and none for one that doesn't. Not public API.
#[doc(hidden)]
pub mod __rules {
    pub use navree_validation::AsyncRule;
    use navree_validation::AsyncRules;

    /// A form's value, asked for its database rules.
    pub struct Probe<'a, T>(pub &'a T);

    /// Chosen when the type implements `AsyncRules`.
    pub trait ViaRules {
        /// The type's rules.
        fn navree_database_rules(&self) -> Vec<AsyncRule>;
    }

    impl<T: AsyncRules> ViaRules for Probe<'_, T> {
        fn navree_database_rules(&self) -> Vec<AsyncRule> {
            self.0.async_rules()
        }
    }

    /// Chosen otherwise.
    pub trait NoRules {
        /// No rules.
        fn navree_database_rules(&self) -> Vec<AsyncRule>;
    }

    impl<T> NoRules for &Probe<'_, T> {
        fn navree_database_rules(&self) -> Vec<AsyncRule> {
            Vec::new()
        }
    }
}

/// An enum whose variants are a select's choices. `#[derive(Options)]`
/// implements it.
pub trait Options {
    /// `(value, label)` for each variant.
    const OPTIONS: &'static [(&'static str, &'static str)];

    /// What each variant's card says beyond its title, from `#[option(description = ..,
    /// badge = .., amount = .., unit = .., icon = ..)]`, for a field drawn as
    /// [`Widget::OptionCards`]. Empty for a type whose variants say none of it.
    const CARDS: &'static [OptionCardSpec] = &[];

    /// This variant's value.
    fn option_value(&self) -> &'static str;
}

/// What an option card says beyond its title, written on a variant of an enum with
/// `#[derive(Options)]`: `#[option(description = "..", badge = "..", amount = "..",
/// unit = "..", icon = icons::HANDSHAKE)]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct OptionCardSpec {
    /// The value the card posts.
    pub value: &'static str,
    /// A muted line under the title.
    pub description: Option<&'static str>,
    /// A badge at the end of the card.
    pub badge: Option<&'static str>,
    /// An amount at the end of the card.
    pub amount: Option<&'static str>,
    /// The unit under the amount.
    pub unit: Option<&'static str>,
    /// An icon before the title.
    pub icon: Option<crate::icons::Icon>,
}

impl OptionCardSpec {
    /// A card that posts `value` and says nothing more.
    pub const fn new(value: &'static str) -> Self {
        Self {
            value,
            description: None,
            badge: None,
            amount: None,
            unit: None,
            icon: None,
        }
    }

    /// Sets the description.
    pub const fn description(mut self, description: Option<&'static str>) -> Self {
        self.description = description;
        self
    }

    /// Sets the badge.
    pub const fn badge(mut self, badge: Option<&'static str>) -> Self {
        self.badge = badge;
        self
    }

    /// Sets the amount and its unit.
    pub const fn amount(
        mut self,
        amount: Option<&'static str>,
        unit: Option<&'static str>,
    ) -> Self {
        self.amount = amount;
        self.unit = unit;
        self
    }

    /// Sets the icon.
    pub const fn icon(mut self, icon: Option<crate::icons::Icon>) -> Self {
        self.icon = icon;
        self
    }
}

/// A value as a form shows it. `None` leaves the field empty.
pub trait FieldValue {
    /// The text of the value.
    fn field_value(&self) -> Option<String>;

    /// The texts of a value that is several: one for each. A single value gives its own.
    fn field_values(&self) -> Vec<String> {
        self.field_value().into_iter().collect()
    }
}

impl<T: FieldValue> FieldValue for Option<T> {
    fn field_value(&self) -> Option<String> {
        self.as_ref().and_then(FieldValue::field_value)
    }

    fn field_values(&self) -> Vec<String> {
        self.as_ref()
            .map(FieldValue::field_values)
            .unwrap_or_default()
    }
}

/// What separates the values of a [`Many`] while a form is read: a control character
/// no person types, so no value can hold it. A value that does is left out.
pub(crate) const SEPARATOR: char = '\u{1f}';

/// The most values one list field takes from a post.
pub const MAX_MANY: usize = 1000;

/// A field with several values, for a [`MultiSelect`](crate::MultiSelect): the form
/// reads every value posted under the field's name, in order, up to [`MAX_MANY`].
/// Nothing posted is an empty list, so no `#[serde(default)]` is needed.
///
/// The values are read as text: strings, enums with `#[derive(Options)]`, UUIDs and
/// dates. A list of numbers is a list of strings you parse.
///
/// ```
/// use navree_ui::form::Many;
///
/// let tags: Many<String> = vec!["a".to_owned(), "b".to_owned()].into();
/// assert_eq!(tags.len(), 2);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Many<T>(pub Vec<T>);

impl<T> Default for Many<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> From<Vec<T>> for Many<T> {
    fn from(values: Vec<T>) -> Self {
        Self(values)
    }
}

impl<T> std::ops::Deref for Many<T> {
    type Target = Vec<T>;

    fn deref(&self) -> &Vec<T> {
        &self.0
    }
}

impl<T> std::ops::DerefMut for Many<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> {
        &mut self.0
    }
}

impl<T> IntoIterator for Many<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<T: FieldValue> FieldValue for Many<T> {
    fn field_value(&self) -> Option<String> {
        None
    }

    fn field_values(&self) -> Vec<String> {
        self.0.iter().flat_map(FieldValue::field_values).collect()
    }
}

impl<T: Serialize> Serialize for Many<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

/// Reads a [`Many`] from what a form holds (the values joined by the separator) and
/// from what it writes (a list), so it reads back what it serialized.
impl<'de, T: serde::de::DeserializeOwned> Deserialize<'de> for Many<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::{Error as _, IntoDeserializer, SeqAccess, Visitor};

        struct Values<T>(PhantomData<fn() -> T>);

        impl<'de, T: serde::de::DeserializeOwned> Visitor<'de> for Values<T> {
            type Value = Many<T>;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a list of values, or the values of a form field joined together")
            }

            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Many<T>, E> {
                if text.is_empty() {
                    return Ok(Many(Vec::new()));
                }
                text.split(SEPARATOR)
                    .map(|piece| {
                        T::deserialize(
                            IntoDeserializer::<serde::de::value::Error>::into_deserializer(piece),
                        )
                        .map_err(E::custom)
                    })
                    .collect::<Result<Vec<T>, E>>()
                    .map(Many)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Many<T>, A::Error> {
                let mut values = Vec::new();
                while let Some(value) = seq.next_element::<T>()? {
                    if values.len() == MAX_MANY {
                        return Err(A::Error::custom("too many values"));
                    }
                    values.push(value);
                }
                Ok(Many(values))
            }
        }

        deserializer.deserialize_any(Values(PhantomData))
    }
}

macro_rules! display_values {
    ($($type:ty),+ $(,)?) => {
        $(impl FieldValue for $type {
            fn field_value(&self) -> Option<String> {
                Some(self.to_string())
            }
        })+
    };
}

display_values!(
    String,
    bool,
    i8,
    i16,
    i32,
    i64,
    isize,
    u8,
    u16,
    u32,
    u64,
    usize,
    f32,
    f64,
    uuid::Uuid,
    navree_datetime::Date,
    navree_datetime::Time,
    rust_decimal::Decimal,
);

#[cfg(feature = "phone")]
impl FieldValue for navree_validation::Phone {
    fn field_value(&self) -> Option<String> {
        Some(self.as_str().to_owned())
    }
}

#[cfg(feature = "phone")]
impl FieldValue for navree_phone::PhoneNumber {
    fn field_value(&self) -> Option<String> {
        Some(self.as_str().to_owned())
    }
}

/// A date and time as the browser's field holds it: to the minute, or to the second when
/// the seconds are not zero, so editing a value does not drop them.
fn moment_text(at: &navree_datetime::DateTime) -> String {
    let format = if at.time().second() == 0 && at.time().nanosecond() == 0 {
        "%Y-%m-%dT%H:%M"
    } else {
        "%Y-%m-%dT%H:%M:%S"
    };
    at.format(format).to_string()
}

impl FieldValue for navree_datetime::DateTime {
    fn field_value(&self) -> Option<String> {
        Some(moment_text(self))
    }
}

/// An instant is shown in UTC, and read back as UTC.
impl FieldValue for navree_datetime::Timestamp {
    fn field_value(&self) -> Option<String> {
        Some(moment_text(&self.date_time_utc()))
    }
}

impl FieldValue for navree_datetime::Zoned {
    fn field_value(&self) -> Option<String> {
        Some(self.to_rfc3339())
    }
}

/// An amount of money in its smallest unit, typed as `12,500.50`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(pub i64);

impl Money {
    /// Reads `12,500.50`, `12,34,567`, `12500` or `-3.5`. Commas separate groups:
    /// the last of three digits, the others of two or three. More than two
    /// decimals, or too large a number, is `None`.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let (negative, text) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        if (whole.is_empty() && fraction.is_empty()) || fraction.len() > 2 || !grouped(whole) {
            return None;
        }
        let digits = whole.replace(',', "");
        if !digits
            .bytes()
            .chain(fraction.bytes())
            .all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        // Wider than the result, so the most negative amount reads back.
        let whole: i128 = if digits.is_empty() {
            0
        } else {
            digits.parse().ok()?
        };
        let fraction: i128 = match fraction.len() {
            0 => 0,
            1 => fraction.parse::<i128>().ok()? * 10,
            _ => fraction.parse().ok()?,
        };
        let cents = whole.checked_mul(100)?.checked_add(fraction)?;
        i64::try_from(if negative { -cents } else { cents })
            .ok()
            .map(Self)
    }

    /// `1250050` as `12,500.50`.
    pub fn display(self) -> String {
        self.display_grouped(Grouping::Thousands)
    }

    /// The amount with its digits grouped as a reader of a language groups them:
    /// `123456750` is `1,234,567.50` with [`Grouping::Thousands`] and `12,34,567.50`
    /// with [`Grouping::Indian`] (lakhs and crores). [`Grouping::None`] writes no commas.
    /// [`Money::parse`] reads all three back.
    ///
    /// ```
    /// use navree_ui::Money;
    /// use navree_ui::charts::Grouping;
    ///
    /// assert_eq!(Money(123_456_750).display_grouped(Grouping::Indian), "12,34,567.50");
    /// assert_eq!(Money(1_000_000_000).display_grouped(Grouping::Indian), "1,00,00,000.00");
    /// assert_eq!(Money(123_456_750).display_grouped(Grouping::Thousands), "1,234,567.50");
    /// ```
    pub fn display_grouped(self, grouping: Grouping) -> String {
        let cents = self.0.unsigned_abs();
        let whole = (cents / 100).to_string();
        let mut out = String::with_capacity(whole.len() + whole.len() / 2 + 4);
        if self.0 < 0 {
            out.push('-');
        }
        for (at, digit) in whole.chars().enumerate() {
            if at > 0 && starts_group(whole.len() - at, grouping) {
                out.push(',');
            }
            out.push(digit);
        }
        let _ = write!(out, ".{:02}", cents % 100);
        out
    }
}

/// Whether a comma goes before a digit with `left` digits from it to the end of the
/// whole part (itself included).
fn starts_group(left: usize, grouping: Grouping) -> bool {
    match grouping {
        Grouping::Thousands => left.is_multiple_of(3),
        // Three digits, then pairs: 12,34,567.
        Grouping::Indian => left == 3 || (left > 3 && (left - 3).is_multiple_of(2)),
        _ => false,
    }
}

/// Whether the commas in `whole`, if any, separate groups of digits.
fn grouped(whole: &str) -> bool {
    if !whole.contains(',') {
        return true;
    }
    let groups: Vec<&str> = whole.split(',').collect();
    let last = groups.len() - 1;
    groups.iter().enumerate().all(|(at, group)| match at {
        0 => (1..=3).contains(&group.len()),
        _ if at == last => group.len() == 3,
        _ => (2..=3).contains(&group.len()),
    })
}

impl FieldValue for Money {
    fn field_value(&self) -> Option<String> {
        Some(self.display())
    }
}

impl<'de> Deserialize<'de> for Money {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text)
            .ok_or_else(|| serde::de::Error::custom("enter an amount, like 12,500.50"))
    }
}

/// The rules with an effect in the browser, read once per field.
#[derive(Default)]
struct Native {
    required: bool,
    min_length: Option<usize>,
    max_length: Option<usize>,
    min: Option<&'static str>,
    max: Option<&'static str>,
    kind: Option<InputKind>,
    pattern: Option<&'static str>,
}

fn native_in(rules: &[FieldRules], field: &FormField) -> Native {
    let mut out = Native::default();
    if !field.optional
        && !matches!(
            field.widget,
            Widget::Checkbox
                | Widget::Switch
                | Widget::Multi
                | Widget::MultiChips
                | Widget::Phone
                | Widget::PhoneText
                | Widget::Textarea { .. }
                | Widget::Input(
                    InputKind::Text
                        | InputKind::Email
                        | InputKind::Url
                        | InputKind::Tel
                        | InputKind::Password
                        | InputKind::Search
                        | InputKind::Hidden
                )
        )
    {
        out.required = true;
    }
    let Some(rules) = rules.iter().find(|rules| rules.name == field.name) else {
        return out;
    };
    for rule in rules.rules {
        match rule {
            Rule::Required => out.required = true,
            // Native length counts UTF-16 units, so only a character count maps.
            Rule::Length {
                min,
                max,
                bytes: false,
            } => {
                out.min_length = *min;
                // A field that lets typing run past its most has no `maxlength`: the
                // server still refuses the post, and the field's error says why.
                out.max_length = max.filter(|_| !field.type_past_max);
                if min.is_some_and(|min| min > 0) {
                    out.required = true;
                }
            }
            Rule::Range { min, max } => {
                out.min = *min;
                out.max = *max;
            }
            Rule::Format("email") => out.kind = Some(InputKind::Email),
            Rule::Format("phone") => out.kind = Some(InputKind::Tel),
            Rule::Format("url") => out.kind = Some(InputKind::Url),
            // Only a pattern whose rule says `browser` reaches the page: a Rust regex
            // isn't always a browser's, and a pattern can say more than a page should.
            // The server checks every pattern again.
            Rule::BrowserPattern(pattern) => out.pattern = Some(pattern),
            _ => {}
        }
    }
    out
}

/// What a form is drawn from: a [`Form`]'s id, fields and rules, or those of a form
/// described at run time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FormShape {
    pub(crate) id: &'static str,
    pub(crate) fields: &'static [FormField],
    pub(crate) rules: &'static [FieldRules],
}

impl FormShape {
    /// The shape of `T`.
    pub(crate) const fn of<T: Form>() -> Self {
        Self {
            id: T::ID,
            fields: T::FIELDS,
            rules: T::RULES,
        }
    }
}

/// Draws a [`Form`]: a `<form>` that posts with or without the runtime.
///
/// ```ignore
/// FormView::<NewDeal>::new().post("/deals").submit("Create deal")
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct FormView<T> {
    shape: FormShape,
    hidden: Vec<(String, String)>,
    action: Option<Href>,
    method: &'static str,
    submit: Node,
    cancel: Option<(Node, Href)>,
    values: Vec<(String, String)>,
    errors: BTreeMap<String, Vec<String>>,
    options: BTreeMap<&'static str, Vec<(String, String)>>,
    rich: BTreeMap<&'static str, Vec<crate::select::Choice>>,
    cards: BTreeMap<&'static str, Vec<crate::OptionCard>>,
    searches: BTreeMap<&'static str, Href>,
    uploads: BTreeMap<&'static str, crate::Upload>,
    /// The select drawn inside a field's box before what is typed, by the field's name, from
    /// [`prefix_select`](Self::prefix_select).
    prefixes: BTreeMap<&'static str, &'static str>,
    /// What draws the flag before each choice of a field, by the field's name, from
    /// [`option_flags`](Self::option_flags).
    flags: BTreeMap<&'static str, fn(&str) -> Option<Node>>,
    /// What ends the form: its submit button in a look, a button of the app's own, or none.
    actions: Actions,
    columns: bool,
    inline: bool,
    csrf: Option<String>,
    date_locale: DateLocale,
    slider_labels: crate::flow::SliderLabels,
    today: Option<navree_datetime::Date>,
    /// What goes before every id the form writes, from [`id_prefix`](Self::id_prefix).
    id_scope: Option<String>,
    /// The foot that draws the form in an activity composer's look, from
    /// [`composer`](Self::composer).
    composer: Option<crate::components::ComposerFoot>,
    #[cfg(feature = "phone")]
    phone_region: Option<navree_phone::Region>,
    #[cfg(feature = "phone")]
    phone_flags: Option<fn(navree_phone::Region) -> Node>,
    marker: PhantomData<fn() -> T>,
}

impl<T: Form> FormView<T> {
    /// An empty form.
    pub fn new() -> Self {
        Self::shaped(FormShape::of::<T>())
    }

    /// An empty form drawn from `shape`: the fields of a form described at run time.
    pub(crate) fn shaped(shape: FormShape) -> Self {
        Self {
            shape,
            hidden: Vec::new(),
            action: None,
            method: "post",
            submit: Node::from("Save"),
            cancel: None,
            values: Vec::new(),
            errors: BTreeMap::new(),
            options: BTreeMap::new(),
            rich: BTreeMap::new(),
            cards: BTreeMap::new(),
            searches: BTreeMap::new(),
            uploads: BTreeMap::new(),
            prefixes: BTreeMap::new(),
            flags: BTreeMap::new(),
            actions: Actions::Drawn(ButtonVariant::Primary),
            columns: true,
            inline: false,
            csrf: None,
            date_locale: DateLocale::english(),
            slider_labels: crate::flow::SliderLabels::default(),
            today: None,
            id_scope: None,
            composer: None,
            #[cfg(feature = "phone")]
            phone_region: None,
            #[cfg(feature = "phone")]
            phone_flags: None,
            marker: PhantomData,
        }
    }

    /// The country a phone field starts on when its number has none: the
    /// workspace's or the user's (feature `phone`).
    #[cfg(feature = "phone")]
    pub fn phone_region(mut self, region: Option<navree_phone::Region>) -> Self {
        self.phone_region = region;
        self
    }

    /// Draws the flags in the country lists of the form's phone fields with
    /// `flag`, in place of the flag emoji (feature `phone`). See
    /// [`PhoneInput::flags`](crate::PhoneInput::flags).
    #[cfg(feature = "phone")]
    pub fn phone_flags(mut self, flag: fn(navree_phone::Region) -> Node) -> Self {
        self.phone_flags = Some(flag);
        self
    }

    /// Posts to `action`.
    pub fn post(mut self, action: impl Into<Href>) -> Self {
        self.action = Some(action.into());
        self.method = "post";
        self
    }

    /// Submits as a `GET` query to `action` (omits CSRF token; ideal for filter/search bars).
    pub fn get(mut self, action: impl Into<Href>) -> Self {
        self.action = Some(action.into());
        self.method = "get";
        self
    }

    /// Puts the session's CSRF token in the form as the field `_csrf`, which is
    /// how a plain form with JavaScript off proves it came from this site. The
    /// runtime sends the token as a header itself, so this costs nothing with
    /// JavaScript on.
    pub fn csrf(mut self, token: impl Into<String>) -> Self {
        self.csrf = Some(token.into());
        self
    }

    /// Names the days and times of the form's date and time pickers after a
    /// language and region, and says what today is. Without a day, today is the day
    /// in UTC.
    pub fn dates(mut self, locale: DateLocale, today: navree_datetime::Date) -> Self {
        self.date_locale = locale;
        self.today = Some(today);
        self
    }

    /// [`dates`](Self::dates) with today counted in the reader's zone (navree-time's
    /// `CurrentZone`), on the app's clock.
    #[cfg(feature = "time")]
    pub fn dates_in(self, locale: DateLocale, zone: &navree_time::CurrentZone) -> Self {
        self.dates(locale, zone.today().date())
    }

    /// Draws the form in the reader's language: the date pickers' names and words, the
    /// sliders' words and the submit button's text (set [`submit`](Self::submit) after it for
    /// a button of your own). [`ReaderWords::of`] reads them for the request.
    pub fn words(mut self, words: &ReaderWords) -> Self {
        self.date_locale = words.dates.clone();
        self.slider_labels = words.slider.clone();
        self.submit = Node::from(words.save.to_string());
        self
    }

    /// Sets the submit button's text.
    pub fn submit(mut self, label: impl Into<Node>) -> Self {
        self.submit = label.into();
        self
    }

    /// Adds a link back.
    pub fn cancel(mut self, label: impl Into<Node>, href: impl Into<Href>) -> Self {
        self.cancel = Some((label.into(), href.into()));
        self
    }

    /// Gives the submit button another look, such as [`ButtonVariant::Outline`]: it is primary
    /// unless this says otherwise.
    pub fn submit_variant(mut self, variant: ButtonVariant) -> Self {
        self.actions = Actions::Drawn(variant);
        self
    }

    /// Makes `button` the form's submit button, in the place of the one
    /// [`submit`](Self::submit) labels: its look, size, icon and width are yours. The form
    /// makes it submit, and a link it had is dropped.
    ///
    /// ```
    /// # // In navree-ui's own examples the derive names the crate `crate`: these are its paths.
    /// # use navree_ui::{InputKind, form};
    /// use navree_ui::form::FormView;
    /// use navree_ui::{Button, Form, Size, Validate, render};
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize, Validate, Form)]
    /// struct Start {
    ///     #[validate(email)]
    ///     email: String,
    /// }
    ///
    /// # fn main() {
    /// let form = FormView::<Start>::new()
    ///     .post("/start")
    ///     .submit_button(Button::outline("Continue with email").size(Size::Lg).block());
    /// let html = render(&form.into());
    /// assert!(html.contains(r#"data-variant="outline" data-size="lg" data-block type="submit">Continue with email</button>"#));
    /// # }
    /// ```
    pub fn submit_button(mut self, button: Button) -> Self {
        self.actions = Actions::Own(Box::new(button));
        self
    }

    /// Draws the form in an activity composer's look, for a [`Composer`](crate::Composer)'s
    /// open kind: its text boxes first, borderless and labelled for assistive technology only,
    /// then its other fields in a compact row, then `foot`, whose last part is the submit
    /// button, small and with a check unless [`submit_button`](Self::submit_button) gives one.
    /// A switch the foot names in [`ComposerFoot::pin`](crate::ComposerFoot::pin) is drawn in
    /// the foot as a "Pin" toggle button. A cancel link is not drawn.
    ///
    /// ```
    /// # // In navree-ui's own examples the derive names the crate `crate`: these are its paths.
    /// # use navree_ui::{InputKind, form};
    /// use navree_ui::form::FormView;
    /// use navree_ui::{ComposerFoot, Form, Validate, render};
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize, Validate, Form)]
    /// struct NewNote {
    ///     #[form(widget = textarea)]
    ///     #[validate(length(min = 1))]
    ///     note: String,
    ///     #[form(widget = switch)]
    ///     #[validate(skip)]
    ///     pinned: bool,
    /// }
    ///
    /// # fn main() {
    /// let form = FormView::<NewNote>::new()
    ///     .post("/leads/7/notes")
    ///     .submit("Save note")
    ///     .composer(ComposerFoot::new().pin("pinned", "Pin").hint(vec!["Ctrl", "Enter"], "to save"));
    /// let html = render(&form.into());
    /// assert!(html.contains(r#"<div data-slot="composer-text">"#));
    /// assert!(html.contains(r#"<label data-slot="toggle" data-composer-pin="" data-size="xs">"#));
    /// assert!(html.contains("Save note</button></div></form>"));
    /// # }
    /// ```
    pub fn composer(mut self, foot: crate::components::ComposerFoot) -> Self {
        self.composer = Some(foot);
        self
    }

    /// A composer's fields: its text boxes, then the rest in a row, without the field its
    /// foot draws as the pin toggle, after the errors no field can show.
    fn composer_fields(&self, foot: &crate::components::ComposerFoot) -> Node {
        let mut hidden = Vec::new();
        let mut text = Vec::new();
        let mut row = Vec::new();
        for field in self.shape.fields {
            if foot.pin_field() == Some(field.name) {
                continue;
            }
            let Some(boxed) = self.field(field) else {
                continue;
            };
            match field.widget {
                Widget::Input(InputKind::Hidden) => hidden.push(boxed),
                Widget::Textarea { .. } => text.push(boxed),
                _ => row.push(boxed),
            }
        }
        let whole: Vec<Alert> = self
            .errors
            .iter()
            .filter(|(name, _)| !self.shape.fields.iter().any(|field| field.name == *name))
            .map(|(_, messages)| Alert::new(AlertTone::Danger).title(messages.join(" ")))
            .collect();
        Node::list((whole, hidden, crate::components::composer_fields(text, row)))
    }

    /// Draws the form with no buttons: no submit button and no cancel link. A button elsewhere,
    /// such as in a dialog's footer, submits it by naming [`form_id`](Self::form_id) in its
    /// `form` attribute.
    pub fn without_actions(mut self) -> Self {
        self.actions = Actions::Without;
        self
    }

    /// Fills the form from a value.
    pub fn of(mut self, value: &T) -> Self {
        self.values = value
            .values()
            .into_iter()
            .map(|(name, text)| (name.to_owned(), text))
            .collect();
        self
    }

    /// Fills the form from what was submitted.
    pub fn with_values(mut self, values: Vec<(String, String)>) -> Self {
        self.values = values;
        self
    }

    /// Shows errors under the fields.
    pub fn with_errors(mut self, errors: BTreeMap<String, Vec<String>>) -> Self {
        self.errors = errors;
        self
    }

    /// Sets the choices of a select whose options come from the database.
    pub fn options(
        mut self,
        field: &'static str,
        options: impl IntoIterator<Item = (String, String)>,
    ) -> Self {
        self.options.insert(field, options.into_iter().collect());
        self
    }

    /// Sets the cards of an option cards field (`#[form(widget = option_cards)]`) when they are
    /// known only at run time: a price from the database, a plan that is not offered to
    /// everyone. They replace what the field's type says in `#[option(..)]`; a value a card
    /// posts must be one the field's type reads, or the post is refused.
    pub fn cards(
        mut self,
        field: &'static str,
        cards: impl IntoIterator<Item = crate::OptionCard>,
    ) -> Self {
        self.cards.insert(field, cards.into_iter().collect());
        self
    }

    /// Sets the choices of a picker field as [`Choice`](crate::Choice)s, for a list
    /// that shows more than a label: an icon or a picture before it, a line under
    /// it, words it is found by. A browser's own `select` shows only the labels.
    pub fn choices(
        mut self,
        field: &'static str,
        choices: impl IntoIterator<Item = crate::select::Choice>,
    ) -> Self {
        self.rich.insert(field, choices.into_iter().collect());
        self
    }

    /// Searches a combobox or multi-select field on the server: the runtime asks `url`
    /// with `?q=text` and shows the answer, a [`ChoiceList`](crate::ChoiceList). Give
    /// the field's current choices with [`options`](Self::options), so an edit form can
    /// show their labels.
    pub fn search(mut self, field: &'static str, url: impl Into<Href>) -> Self {
        self.searches.insert(field, url.into());
        self
    }

    /// Draws the select field `select_field` inside the box of the field `field`, before what is
    /// typed, as its picker: the currency of an amount, split from the amount by a hairline as a
    /// phone field's country is. The select has no box of its own and posts under its own name
    /// as any field does; its label names it for assistive technology. Draw it as the browser's
    /// select (`#[form(widget = select)]`), which needs no script. It links the record parts
    /// stylesheet.
    ///
    /// ```
    /// # // In navree-ui's own examples the derive names the crate `crate`: these are its paths.
    /// # use navree_ui::{InputKind, form, table};
    /// use navree_ui::form::FormView;
    /// use navree_ui::{Form, Money, Options, Validate, render};
    /// use serde::Deserialize;
    ///
    /// #[derive(Clone, Copy, Deserialize, Options)]
    /// enum Currency {
    ///     /// INR
    ///     Inr,
    ///     /// CAD
    ///     Cad,
    /// }
    ///
    /// #[derive(Deserialize, Validate, Form)]
    /// struct Preferences {
    ///     /// Estimated budget
    ///     #[validate(skip)]
    ///     budget: Money,
    ///     /// Currency
    ///     #[validate(skip)]
    ///     #[form(widget = select)]
    ///     currency: Currency,
    /// }
    ///
    /// # fn main() {
    /// let form = FormView::<Preferences>::new().post("/leads/241").prefix_select("budget", "currency");
    /// let html = render(&form.into());
    /// assert!(html.contains(r#"<div data-slot="input-group" data-prefix-select><div data-slot="input-group-addon"><select"#));
    /// assert!(html.contains(r#"aria-label="Currency""#));
    /// // The currency has no field of its own.
    /// assert_eq!(html.matches(r#"data-slot="field""#).count(), 1);
    /// # }
    /// ```
    pub fn prefix_select(mut self, field: &'static str, select_field: &'static str) -> Self {
        self.prefixes.insert(field, select_field);
        self
    }

    /// Draws a flag before each choice of the field `field` that `flag` gives one for: in its
    /// list, and in its control once chosen, as [`Choice::lead`](crate::Choice::lead) does. A
    /// country's flag before its name, say. `flag` is asked with each choice's value, and a
    /// choice it answers `None` for, or that has a node of its own before it, is drawn as it was.
    /// The flag is hidden from assistive technology, so the choice's label should say what it
    /// shows.
    ///
    /// ```
    /// # // In navree-ui's own examples the derive names the crate `crate`: these are its paths.
    /// # use navree_ui::{InputKind, form};
    /// use navree_ui::form::FormView;
    /// use navree_ui::{Flag, Form, Node, Validate, flags, render};
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize, Validate, Form)]
    /// struct Preferences {
    ///     /// Preferred country
    ///     #[validate(skip)]
    ///     #[form(widget = listbox)]
    ///     country: String,
    /// }
    ///
    /// fn flag(code: &str) -> Option<Node> {
    ///     let code = match code {
    ///         "CA" => flags::CA,
    ///         "AU" => flags::AU,
    ///         _ => return None,
    ///     };
    ///     Some(Flag::new(code).decorative().into())
    /// }
    ///
    /// # fn main() {
    /// let form = FormView::<Preferences>::new()
    ///     .options("country", [("CA".to_owned(), "Canada".to_owned()), ("AU".to_owned(), "Australia".to_owned())])
    ///     .option_flags("country", flag)
    ///     .with_values(vec![("country".to_owned(), "CA".to_owned())]);
    /// let html = render(&form.into());
    /// // The chosen country's flag is drawn in the control, before its name.
    /// let trigger = html.split(r#"data-slot="select-trigger""#).nth(1).unwrap();
    /// assert!(trigger.find(r#"data-lead"#).unwrap() < trigger.find("Canada").unwrap());
    /// # }
    /// ```
    pub fn option_flags(mut self, field: &'static str, flag: fn(&str) -> Option<Node>) -> Self {
        self.flags.insert(field, flag);
        self
    }

    /// How the file field `field` is drawn: an [`Upload`](crate::Upload) with its limits,
    /// its words and, with [`send_to`](crate::Upload::send_to), the route the module sends
    /// a chosen file to at once. The form gives it the field's name, label, error and key.
    ///
    /// ```
    /// # // In navree-ui's own examples the derive names the crate `crate`: these are its paths.
    /// # use navree_ui::{InputKind, form};
    /// use navree_ui::form::FormView;
    /// use navree_ui::{Form, Upload, UploadLimits, Validate, render};
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize, Validate, Form)]
    /// struct Claim {
    ///     #[validate(length(min = 1))]
    ///     title: String,
    ///     #[validate(skip)]
    ///     #[form(widget = file)]
    ///     receipt: String,
    /// }
    ///
    /// # fn main() {
    /// let limits = UploadLimits::new(2 * 1024 * 1024).accept(["application/pdf"]);
    /// let form = FormView::<Claim>::new()
    ///     .post("/claims")
    ///     .upload("receipt", Upload::new("receipt", "Receipt").limits(limits).send_to("/claims/receipt"));
    /// let html = render(&form.into());
    /// assert!(html.contains(r#"enctype="multipart/form-data""#));
    /// assert!(html.contains(r#"data-send="/claims/receipt""#));
    /// # }
    /// ```
    pub fn upload(mut self, field: &'static str, upload: crate::Upload) -> Self {
        self.uploads.insert(field, upload);
        self
    }

    /// Puts every field on its own line.
    pub fn one_column(mut self) -> Self {
        self.columns = false;
        self
    }

    /// Draws the form as one line: its fields and its buttons in a row, as a search bar or a
    /// subscribe form is, wrapping onto more lines on a screen too narrow for them. Each field
    /// keeps its label, and the buttons stand at the end. It links the looks stylesheet.
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    /// Gives the field `field` the label `label` in place of the one its type gives (its doc
    /// comment, or `#[form(label = "...")]`): words chosen when the page is drawn, such as an
    /// app's own settings give. The label is text, escaped when it is drawn. The field still
    /// posts under its own name, and the messages of the form's own checks still name it by
    /// its type's label. A field a [`FieldControl`] draws is given it as its
    /// [`ControlField::label`]. A name the form has no field of changes nothing.
    ///
    /// Each label is kept for as long as the program runs, once for each different text, as a
    /// [`DescribedForm`](crate::described::DescribedForm)'s are: give it words from a set the
    /// app knows (its settings, its languages), never text a reader sent.
    ///
    /// ```
    /// # // In navree-ui's own examples the derive names the crate `crate`: these are its paths.
    /// # use navree_ui::{InputKind, form};
    /// use navree_ui::form::FormView;
    /// use navree_ui::{Form, Validate, render};
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize, Validate, Form)]
    /// struct SignIn {
    ///     /// Email
    ///     #[validate(email)]
    ///     email: String,
    /// }
    ///
    /// # fn main() {
    /// let html = render(&FormView::<SignIn>::new().label("email", "Work email").into());
    /// assert!(html.contains(r#"<label data-slot="label" for="sign-in-email">Work email</label>"#));
    /// assert!(html.contains(r#"name="email""#));
    /// # }
    /// ```
    pub fn label(mut self, field: &str, label: impl Into<String>) -> Self {
        let label = label.into();
        let differs = |known: &FormField| known.name == field && known.label != label;
        if self.shape.fields.iter().any(differs) {
            let fields = self
                .shape
                .fields
                .iter()
                .map(|known| {
                    let mut known = *known;
                    if known.name == field {
                        known.label = crate::described::keep_str(&label);
                    }
                    known
                })
                .collect();
            self.shape.fields = crate::described::keep_slice(fields);
        }
        self
    }

    /// Adds a hidden field that posts `value` as `name`, as it is: an id, or the step
    /// the form is at. The field is the page's, not one of the form's own, so a form
    /// read back with [`Submit`] drops it.
    pub fn hidden(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.hidden.push((name.into(), value.into()));
        self
    }

    /// Puts `prefix` and a hyphen before every id the form writes, and before every reference
    /// to one: the form's own, each field's (a label's `for`, `aria-describedby`,
    /// `aria-labelledby`), the ids of its help and its error, and those of the pickers,
    /// uploads, sliders and controls of your own it draws. Two forms of one type on one page,
    /// such as the same small entry form in two dialogs, then share no id. What the form posts
    /// is as it was, so the handler reads it as before.
    ///
    /// Anything but letters, digits, `-` and `_` in the prefix becomes `-`, and a prefix with
    /// nothing left is no prefix. A refusal answered to the runtime names the form by its own id:
    /// call [`Rejected::id_prefix`] with the same prefix to name the one that was posted.
    ///
    /// ```
    /// # // In navree-ui's own examples the derive names the crate `crate`: these are its paths.
    /// # use navree_ui::{InputKind, form};
    /// use navree_ui::form::FormView;
    /// use navree_ui::{Form, Validate, render};
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize, Validate, Form)]
    /// struct Entry {
    ///     /// Party
    ///     #[validate(length(min = 1))]
    ///     party: String,
    /// }
    ///
    /// # fn main() {
    /// let add = render(&FormView::<Entry>::new().id_prefix("add").into());
    /// let edit = render(&FormView::<Entry>::new().id_prefix("edit").into());
    /// assert!(add.contains(r#"id="add-entry-party""#) && add.contains(r#"for="add-entry-party""#));
    /// assert!(edit.contains(r#"id="edit-entry-party""#));
    /// // What is posted is the field's name, whatever the prefix.
    /// assert!(add.contains(r#"name="party""#) && edit.contains(r#"name="party""#));
    /// # }
    /// ```
    pub fn id_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.id_scope = id_scope(&prefix.into());
        self
    }

    /// The id of the `<form>` element: the form's own id, or, with an
    /// [`id_prefix`](Self::id_prefix), that after the prefix and a hyphen. A button outside the
    /// form, in a dialog's footer, names it in its `form` attribute.
    ///
    /// ```
    /// # // In navree-ui's own examples the derive names the crate `crate`: these are its paths.
    /// # use navree_ui::{InputKind, form};
    /// use navree_ui::form::FormView;
    /// use navree_ui::{Button, Form, Validate, render};
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize, Validate, Form)]
    /// struct Entry {
    ///     #[validate(length(min = 1))]
    ///     party: String,
    /// }
    ///
    /// # fn main() {
    /// let form = FormView::<Entry>::new().id_prefix("add");
    /// assert_eq!(form.form_id(), "add-entry");
    /// let save = render(&Button::primary("Save").attr("form", form.form_id()).into());
    /// assert!(save.contains(r#"form="add-entry""#));
    /// # }
    /// ```
    pub fn form_id(&self) -> String {
        self.scope().into_owned()
    }

    /// What every id the form writes starts with: the form's own id, or that after the prefix
    /// and a hyphen.
    fn scope(&self) -> Cow<'static, str> {
        match &self.id_scope {
            Some(prefix) => Cow::Owned(format!("{prefix}-{}", self.shape.id)),
            None => Cow::Borrowed(self.shape.id),
        }
    }

    /// The id the field's own control has: the form's scope, a hyphen and the field's name.
    fn field_id(&self, field: &FormField) -> String {
        format!("{}-{}", self.scope(), field.name)
    }

    /// Every value the form holds for `name`: a field that is a list has several.
    fn values_of(&self, name: &str) -> Vec<String> {
        self.values
            .iter()
            .filter(|(field, _)| field == name)
            .map(|(_, value)| value.clone())
            .collect()
    }

    /// The choices of a field: the form's own, or the ones the field's type lists, each with the
    /// flag [`option_flags`](Self::option_flags) gives it.
    fn choices_of(&self, field: &FormField) -> Vec<crate::select::Choice> {
        let choices = self.plain_choices_of(field);
        match self.flags.get(field.name) {
            Some(flag) => choices
                .into_iter()
                .map(|choice| match flag(choice.value()) {
                    Some(node) if choice.lead.is_none() => choice.lead(node),
                    _ => choice,
                })
                .collect(),
            None => choices,
        }
    }

    /// The choices of a field as they were given.
    fn plain_choices_of(&self, field: &FormField) -> Vec<crate::select::Choice> {
        if let Some(choices) = self.rich.get(field.name) {
            return choices.clone();
        }
        match self.options.get(field.name) {
            Some(options) => options
                .iter()
                .map(|(value, label)| crate::select::Choice::new(value.clone(), label.clone()))
                .collect(),
            None => field
                .options
                .iter()
                .map(|(value, label)| crate::select::Choice::new(*value, *label))
                .collect(),
        }
    }

    /// The cards of an option cards field: the form's own, or the field's type's, each with the
    /// title the field's choices give it.
    fn cards_of(&self, field: &FormField) -> Vec<crate::OptionCard> {
        if let Some(cards) = self.cards.get(field.name) {
            return cards.clone();
        }
        self.choices_of(field)
            .into_iter()
            .map(|choice| {
                let mut card =
                    crate::OptionCard::new(choice.value().to_owned(), choice.label().to_owned());
                if let Some(spec) = field.cards.iter().find(|spec| spec.value == choice.value()) {
                    if let Some(text) = spec.description {
                        card = card.description(text);
                    }
                    if let Some(glyph) = spec.icon {
                        card = card.icon(glyph);
                    }
                    if let Some(text) = spec.badge {
                        card = card.badge(crate::Badge::new(text));
                    }
                    if let Some(text) = spec.amount {
                        card = card.amount(text, spec.unit.map(Node::from));
                    }
                }
                card
            })
            .collect()
    }

    /// The ids of the help and the error a field draws, for the control to name as what
    /// describes it.
    fn described_ids(&self, field: &FormField, invalid: bool) -> Option<String> {
        let id = self.field_id(field);
        match (field.help.is_some(), invalid) {
            (true, true) => Some(format!("{id}-help {id}-error")),
            (true, false) => Some(format!("{id}-help")),
            (false, true) => Some(format!("{id}-error")),
            (false, false) => None,
        }
    }

    fn picker_id(&self, field: &FormField) -> String {
        format!("{}-{}-picker", self.scope(), field.name)
    }

    fn value_of(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, value)| value.as_str())
    }

    fn control(&self, field: &FormField) -> Node {
        let rules = native_in(self.shape.rules, field);
        // A field marked secret is drawn with no value, whatever widget draws it.
        let value = if field.is_secret() {
            None
        } else {
            self.value_of(field.name)
        };
        let invalid = self.errors.contains_key(field.name);
        match field.widget {
            Widget::Input(kind) => {
                let kind = rules
                    .kind
                    .filter(|_| kind == InputKind::Text)
                    .unwrap_or(kind);
                let mut input = Input::new(kind, field.name).invalid(invalid);
                if kind == InputKind::Number && rules.min.is_none_or(|min| min.contains('.')) {
                    input = input.attr("step", "any");
                }
                // A browser's date and time field steps by the minute unless told
                // otherwise, and refuses a value that has seconds.
                if kind == InputKind::DateTime && value.is_some_and(|text| text.len() > 16) {
                    input = input.attr("step", "1");
                }
                let input = self.finish_input(input, field, &rules, value);
                if field.stepper && kind == InputKind::Number {
                    crate::NumberStepper::new(input).into()
                } else {
                    input.into()
                }
            }
            Widget::DatePicker => {
                let mut picker = DatePicker::new(field.name)
                    .locale(self.date_locale.clone())
                    .invalid(invalid);
                // The picker's popup and calendar take their ids from its own.
                if self.id_scope.is_some() {
                    picker = picker.id(self.picker_id(field));
                }
                if let Some(today) = self.today {
                    picker = picker.today(today);
                }
                picker = match value {
                    Some(text) => picker.value_text(text),
                    None => picker,
                };
                // The rules the server holds the value to, drawn into the picker for the browser.
                if let Some(date_rules) = field.date_rules {
                    picker = picker.rules(date_rules());
                }
                if let Some(text) = field.placeholder {
                    picker = picker.placeholder(text);
                }
                if rules.required {
                    picker = picker.required();
                }
                picker.into()
            }
            Widget::TimePicker => {
                let mut picker = TimePicker::new(field.name)
                    .locale(self.date_locale.clone())
                    .invalid(invalid);
                // The picker's popup and list take their ids from its own.
                if self.id_scope.is_some() {
                    picker = picker.id(self.picker_id(field));
                }
                if let Some(text) = value {
                    picker = picker.value_text(text);
                }
                if let Some(time_rules) = field.time_rules {
                    picker = picker.rules(time_rules());
                }
                if let Some(text) = field.placeholder {
                    picker = picker.placeholder(text);
                }
                if rules.required {
                    picker = picker.required();
                }
                picker.into()
            }
            Widget::DateTimePicker => {
                let mut picker = DateTimePicker::new(field.name)
                    .locale(self.date_locale.clone())
                    .invalid(invalid);
                if self.id_scope.is_some() {
                    picker = picker.id(self.picker_id(field));
                }
                if let Some(today) = self.today {
                    picker = picker.today(today);
                }
                if let Some(text) = value {
                    picker = picker.value_text(text);
                }
                if let Some(date_rules) = field.date_rules {
                    picker = picker.date_rules(date_rules());
                }
                if let Some(time_rules) = field.time_rules {
                    picker = picker.time_rules(time_rules());
                }
                if rules.required {
                    picker = picker.required();
                }
                picker.into()
            }
            Widget::Money => self
                .finish_input(
                    Input::text(field.name)
                        .inputmode("decimal")
                        .invalid(invalid),
                    field,
                    &rules,
                    value,
                )
                .into(),
            Widget::Textarea { rows } => {
                let mut area = Textarea::new(field.name).rows(rows);
                if let Some(value) = value {
                    area = area.value(value.to_owned());
                }
                if let Some(placeholder) = field.placeholder {
                    area = area.placeholder(placeholder);
                }
                if rules.required {
                    area = area.required();
                }
                area = lengths_textarea(area, &rules);
                area.into()
            }
            Widget::Select => self.select(field, rules.required, value).into(),
            Widget::Listbox => {
                let mut select = crate::select::Select::new(field.name)
                    .id(self.picker_id(field))
                    .options(self.choices_of(field))
                    .required_if(rules.required)
                    .invalid(invalid)
                    .size(field.size);
                if let Some(prompt) = field.prompt.or(field.placeholder) {
                    select = select.placeholder(prompt);
                }
                if let Some(value) = value {
                    select = select.selected(value.to_owned());
                }
                select.into()
            }
            Widget::Combobox => {
                let mut combo = crate::select::Combobox::new(field.name)
                    .id(self.picker_id(field))
                    .options(self.choices_of(field))
                    .required_if(rules.required)
                    .invalid(invalid)
                    .size(field.size);
                if field.clearable {
                    combo = combo.clearable();
                }
                if let Some(prompt) = field.placeholder.or(field.prompt) {
                    combo = combo.placeholder(prompt);
                }
                if let Some(url) = self.searches.get(field.name) {
                    combo = combo.search(url.clone());
                } else if let Some(url) = field.search {
                    combo = combo.search(url);
                }
                if let Some(value) = value {
                    combo = combo.selected(value.to_owned());
                }
                combo.into()
            }
            Widget::Multi => {
                let selected = if field.is_secret() {
                    Vec::new()
                } else {
                    self.values_of(field.name)
                };
                let mut multi = crate::select::MultiSelect::new(field.name)
                    .id(self.picker_id(field))
                    .options(self.choices_of(field))
                    .required_if(rules.required)
                    .invalid(invalid)
                    .size(field.size)
                    .selected_values(selected);
                if let Some(prompt) = field.placeholder.or(field.prompt) {
                    multi = multi.placeholder(prompt);
                }
                if let Some(url) = self.searches.get(field.name) {
                    multi = multi.search(url.clone());
                } else if let Some(url) = field.search {
                    multi = multi.search(url);
                }
                if let Some(max) = field.max {
                    multi = multi.max(max);
                }
                multi.into()
            }
            Widget::Radio => {
                let mut group = RadioGroup::new(field.name, field.label).options(
                    field
                        .options
                        .iter()
                        .map(|(value, label)| crate::components::OptionItem::new(*value, *label)),
                );
                if let Some(value) = value {
                    group = group.selected(value.to_owned());
                }
                if rules.required {
                    group = group.required();
                }
                group.into()
            }
            Widget::OptionCards | Widget::OptionRows => {
                let mut cards = crate::OptionCards::new(field.name, field.label)
                    .layout(if field.widget == Widget::OptionRows {
                        crate::OptionCardsLayout::Rows
                    } else {
                        crate::OptionCardsLayout::Tiles
                    })
                    .invalid(invalid)
                    .cards(self.cards_of(field));
                if let Some(ids) = self.described_ids(field, invalid) {
                    cards = cards.described_by(ids);
                }
                if let Some(value) = value {
                    cards = cards.selected(value.to_owned());
                }
                if rules.required {
                    cards = cards.required();
                }
                cards.into()
            }
            Widget::Segmented | Widget::Chips | Widget::MultiChips => {
                let many = field.widget == Widget::MultiChips;
                let mut group = if many {
                    crate::ToggleGroup::multiple(field.name, field.label)
                } else {
                    crate::ToggleGroup::single(field.name, field.label)
                }
                .variant(if field.widget == Widget::Segmented {
                    crate::ToggleVariant::Segmented
                } else {
                    crate::ToggleVariant::Chips
                })
                .size(field.size);
                for choice in self.choices_of(field) {
                    group = group.item(crate::ToggleItem::new(
                        choice.value().to_owned(),
                        choice.label().to_owned(),
                    ));
                }
                group = if many {
                    group.values(self.values_of(field.name))
                } else if let Some(value) = value {
                    group.value(value.to_owned())
                } else {
                    group
                };
                if let Some(ids) = self.described_ids(field, invalid) {
                    group = group.described_by(ids);
                }
                group.into()
            }
            Widget::Checkbox => Checkbox::new(field.name)
                .checked(is_on(value))
                .label(field.label)
                .into(),
            Widget::Switch => Switch::new(field.name)
                .checked(is_on(value))
                .label(field.label)
                .into(),
            Widget::Phone | Widget::PhoneText => self.phone(field, &rules, value, invalid),
            Widget::Slider => {
                let spec = slider_spec_in(self.shape.rules, field);
                let shown = value
                    .and_then(|text| crate::flow::Decimal::from_browser(text.trim()).ok())
                    .unwrap_or_else(|| spec.minimum());
                let mut slider = crate::flow::Slider::new(field.name)
                    .labels(self.slider_labels.clone())
                    .spec(spec)
                    .value(shown)
                    .invalid(invalid);
                // The thumb takes the id the field ties to its label, so the slider's value,
                // which is `for` that id, finds it.
                if self.id_scope.is_some() {
                    slider = slider.id(self.field_id(field));
                }
                slider.into()
            }
            Widget::File => {
                let mut upload = self.uploads.get(field.name).cloned().map_or_else(
                    || crate::Upload::new(field.name, field.label),
                    |upload| upload.named(field.name),
                );
                // The value a refused form posts back is the key of the file it already sent.
                if let Some(key) = value {
                    upload = upload.key(key);
                }
                if let Some(error) = self.errors.get(field.name) {
                    upload = upload.error(error.join(" "));
                }
                if let Some(help) = field.help {
                    upload = upload.hint(help);
                }
                if rules.required {
                    upload = upload.required();
                }
                if self.id_scope.is_some() {
                    upload = upload.scoped(&self.scope());
                }
                upload.into()
            }
            Widget::Control(control) => {
                let id = self.field_id(field);
                let label_id = format!("{id}-label");
                // The ids `Field` gives the help and the error it draws below the control.
                let described = match (field.help.is_some(), invalid) {
                    (true, true) => Some(format!("{id}-help {id}-error")),
                    (true, false) => Some(format!("{id}-help")),
                    (false, true) => Some(format!("{id}-error")),
                    (false, false) => None,
                };
                let mut drawn = ControlField::new(field.name)
                    .required(rules.required)
                    .invalid(invalid)
                    .label_id(Some(label_id.as_str()));
                drawn.id = id.as_str();
                drawn.label = field.label;
                // A secret is drawn with no value, whatever the form holds for it.
                drawn.value = if field.is_secret() { None } else { value };
                drawn.placeholder = field.placeholder;
                drawn.described_by = described.as_deref();
                control.get().draw(&drawn)
            }
        }
    }

    #[cfg(feature = "phone")]
    fn phone(&self, field: &FormField, rules: &Native, value: Option<&str>, invalid: bool) -> Node {
        let country = if field.is_secret() {
            None
        } else {
            self.value_of(&format!("{}{}", field.name, crate::phone::COUNTRY_SUFFIX))
                .and_then(navree_phone::Region::parse)
        }
        .or(self.phone_region);
        let mut input = crate::phone::PhoneInput::new(field.name)
            .region(country)
            .invalid(invalid);
        if let Some(flag) = self.phone_flags {
            input = input.flags(flag);
        }
        if let Some(value) = value {
            input = input.text(value);
        }
        if let Some(placeholder) = field.placeholder {
            input = input.placeholder(placeholder);
        }
        if rules.required {
            input = input.required();
        }
        if field.autofocus {
            input = input.autofocus();
        }
        // The list of countries and the button that opens it are tied by an id.
        if self.id_scope.is_some() {
            input = input.list_id(format!("{}-countries", self.field_id(field)));
        }
        input.into()
    }

    #[cfg(not(feature = "phone"))]
    fn phone(&self, field: &FormField, rules: &Native, value: Option<&str>, invalid: bool) -> Node {
        let input = Input::new(InputKind::Tel, field.name)
            .autocomplete("tel")
            .invalid(invalid);
        self.finish_input(input, field, rules, value).into()
    }

    fn finish_input(
        &self,
        mut input: Input,
        field: &FormField,
        rules: &Native,
        value: Option<&str>,
    ) -> Input {
        if let Some(value) = value {
            input = input.value(value.to_owned());
        }
        if let Some(placeholder) = field.placeholder {
            input = input.placeholder(placeholder);
        }
        if rules.required {
            input = input.required();
        }
        if field.autofocus {
            input = input.autofocus();
        }
        if let Some(min) = rules.min_length {
            input = input.attr("minlength", min_attr(min));
        }
        if let Some(max) = rules.max_length {
            input = input.attr("maxlength", min_attr(max));
        }
        if let Some(min) = rules.min {
            input = input.attr("min", min);
        }
        if let Some(max) = rules.max {
            input = input.attr("max", max);
        }
        if let Some(pattern) = rules.pattern {
            input = input.attr("pattern", pattern);
        }
        if field.mono {
            input = input.mono();
        }
        if field.widget != Widget::Input(InputKind::Hidden) {
            input = input.size(field.size);
        }
        input
    }

    fn select(&self, field: &FormField, required: bool, value: Option<&str>) -> NativeSelect {
        let mut select = NativeSelect::new(field.name);
        if let Some(prompt) = field.prompt {
            select = select.prompt(prompt);
        }
        if let Some(options) = self.options.get(field.name) {
            select = select.options(options.iter().map(|(value, label)| {
                crate::components::OptionItem::new(value.clone(), label.clone())
            }));
        } else {
            select = select.options(
                field
                    .options
                    .iter()
                    .map(|(value, label)| crate::components::OptionItem::new(*value, *label)),
            );
        }
        if let Some(value) = value {
            // A choice from the database, on a form drawn without them: it stays.
            if field.options.is_empty() && !self.options.contains_key(field.name) {
                select = select.option(value.to_owned(), value.to_owned());
            }
            select = select.selected(value.to_owned());
        }
        if required {
            select = select.required();
        }
        select.size(field.size)
    }

    fn field(&self, field: &FormField) -> Option<Element> {
        // A field drawn inside another's input group has no box of its own.
        if self.shape.fields.iter().any(|other| {
            other.addon == Some(field.name) || self.prefixes.get(other.name) == Some(&field.name)
        }) {
            return None;
        }
        let error = self
            .errors
            .get(field.name)
            .map(|messages| messages.join(" "));
        let id = self.field_id(field);
        let holder = match field.widget {
            Widget::Input(InputKind::Hidden) => return Some(input_only(self.control(field))),
            Widget::Checkbox | Widget::Switch => {
                let error_id = error.as_ref().map(|_| format!("{id}-error"));
                let mut box_el = el("div")
                    .slot("field")
                    .flag("data-invalid", error.is_some())
                    .child(with_id(self.control(field), &id));
                if let Some(help) = field.help {
                    box_el = box_el.child(el("p").slot("field-description").child(help));
                }
                box_el.child(error.map(|text| {
                    el("p")
                        .slot("field-error")
                        .attr_opt("id", error_id)
                        .child(text)
                }))
            }
            Widget::OptionCards
            | Widget::OptionRows
            | Widget::Segmented
            | Widget::Chips
            | Widget::MultiChips => {
                let mut box_el = el("div")
                    .slot("field")
                    .flag("data-invalid", error.is_some());
                // Option cards draw their label as the legend of their fieldset.
                if !matches!(field.widget, Widget::OptionCards | Widget::OptionRows) {
                    box_el = box_el.child(el("span").slot("label").child(field.label));
                }
                box_el = box_el.child(self.control(field));
                if let Some(help) = field.help {
                    box_el = box_el.child(
                        el("p")
                            .slot("field-description")
                            .attr("id", format!("{id}-help"))
                            .child(help),
                    );
                }
                box_el.child(error.map(|text| {
                    el("p")
                        .slot("field-error")
                        .attr("id", format!("{id}-error"))
                        .child(text)
                }))
            }
            Widget::Radio => {
                let box_el = el("div")
                    .slot("field")
                    .flag("data-invalid", error.is_some())
                    .child(self.control(field));
                box_el.child(error.map(|text| el("p").slot("field-error").child(text)))
            }
            // The upload draws its own label, hint and error.
            Widget::File => el("div")
                .slot("field")
                .flag("data-invalid", error.is_some())
                .child(self.control(field)),
            _ => {
                let mut control = self.control(field);
                let other = |name: &str| self.shape.fields.iter().find(|other| other.name == name);
                // A field drawn after what is typed (`addon`), and a select drawn before it
                // (`prefix_select`), each named by its own label.
                let end = field.addon.and_then(other);
                let start = self.prefixes.get(field.name).and_then(|name| other(name));
                // What is wrong with a field drawn inside this one's box: shown under the
                // box by its own id, which its control names.
                let inner_errors: Vec<(String, String)> = [start, end]
                    .into_iter()
                    .flatten()
                    .filter_map(|inner| {
                        let messages = self.errors.get(inner.name)?;
                        Some((
                            format!("{}-error", self.field_id(inner)),
                            messages.join(" "),
                        ))
                    })
                    .collect();
                if end.is_some() || start.is_some() {
                    let labelled = |addon: &FormField| {
                        let mut select = self.control(addon);
                        if let Node::Element(element) = &mut select {
                            let mut named =
                                std::mem::replace(element, el("x")).attr("aria-label", addon.label);
                            if self.errors.contains_key(addon.name) {
                                named = named.attr("aria-invalid", "true").attr(
                                    "aria-describedby",
                                    format!("{}-error", self.field_id(addon)),
                                );
                            }
                            *element = named;
                        }
                        select
                    };
                    let mut start = start.map(labelled);
                    let mut end = end.map(labelled);
                    if field.size != Size::Md {
                        for part in [Some(&mut control), start.as_mut(), end.as_mut()]
                            .into_iter()
                            .flatten()
                        {
                            if let Node::Element(element) = part {
                                element.attrs.retain(|attr| attr.name != "data-size");
                            }
                        }
                    }
                    let prefixed = start.is_some();
                    let mut group = InputGroup::new(control).size(field.size);
                    if let Some(start) = start {
                        group = group.start(start);
                    }
                    if let Some(end) = end {
                        group = group.end(end);
                    }
                    control = group.into();
                    if prefixed && let Node::Element(element) = &mut control {
                        *element = std::mem::replace(element, el("x"))
                            .flag("data-prefix-select", true)
                            .uses(Uses::RECORD_PARTS);
                    }
                }
                let mut box_field = Field::new(id, field.label)
                    .error_opt(error)
                    .control(control);
                // A control's parts that are not inputs are labelled by the label's id.
                if matches!(field.widget, Widget::Control(_)) {
                    box_field = box_field.label_with_id();
                }
                // A date and time with no zone in it is read as UTC: the field says so.
                let in_utc = field.instant && field.widget == Widget::Input(InputKind::DateTime);
                match (field.help, in_utc) {
                    (Some(help), false) => box_field = box_field.help(help),
                    (Some(help), true) => {
                        let stop = if help.ends_with(['.', '!', '?']) {
                            ""
                        } else {
                            "."
                        };
                        box_field = box_field.help(format!("{help}{stop} Time in UTC."));
                    }
                    (None, true) => box_field = box_field.help("Time in UTC"),
                    (None, false) => {}
                }
                let box_node: Node = box_field.into();
                let mut boxed = box_node.into_element()?;
                for (error_id, message) in inner_errors {
                    if boxed.get("data-invalid").is_none() {
                        boxed = boxed.flag("data-invalid", true);
                    }
                    boxed = boxed.child(
                        el("p")
                            .slot("field-error")
                            .attr("id", error_id)
                            .child(message),
                    );
                }
                boxed
            }
        };
        Some(
            holder
                .flag("data-wide", field.wide)
                .attr_opt("data-span", field.span.map(|n| n.to_string())),
        )
    }

    /// The fields of the form and the errors no field can show, without the `<form>`
    /// around them: what a [`Wizard`](crate::Wizard) draws a step with.
    pub(crate) fn fields_node(&self) -> Node {
        let built: Vec<(&FormField, Element)> = self
            .shape
            .fields
            .iter()
            .filter_map(|field| self.field(field).map(|boxed| (field, boxed)))
            .collect();
        let grid = if self.columns {
            "form-grid"
        } else {
            "form-stack"
        };
        let body: Node = if built.iter().any(|(field, _)| field.section.is_some()) {
            self.sections(built, grid)
        } else {
            let boxes: Vec<Element> = built.into_iter().map(|(_, boxed)| boxed).collect();
            el("div").slot(grid).child(boxes).into()
        };
        // An error no field can show: the runtime makes these toasts.
        let whole: Vec<Alert> = self
            .errors
            .iter()
            .filter(|(name, _)| !self.shape.fields.iter().any(|field| field.name == *name))
            .map(|(_, messages)| Alert::new(AlertTone::Danger).title(messages.join(" ")))
            .collect();
        Node::list((whole, body))
    }

    /// The fields in the sections they start, in the order the form declares them: the fields
    /// before the first section as they would be drawn, then each section as a `fieldset`
    /// with its heading as the legend and its line of help, which describes the group.
    fn sections(&self, built: Vec<(&FormField, Element)>, grid: &'static str) -> Node {
        let mut parts: Vec<Node> = Vec::new();
        let mut lead: Vec<Element> = Vec::new();
        let mut open: Option<(String, &'static str, Option<&'static str>, Vec<Element>)> = None;
        let close =
            |parts: &mut Vec<Node>,
             open: Option<(String, &'static str, Option<&'static str>, Vec<Element>)>| {
                if let Some((id, heading, help, boxes)) = open {
                    let help_id = format!("{id}-section-help");
                    parts.push(
                        el("fieldset")
                            .slot("form-section")
                            .attr_opt("aria-describedby", help.map(|_| help_id.clone()))
                            .children((
                                el("legend").slot("form-section-title").child(heading),
                                help.map(|help| {
                                    el("p")
                                        .slot("form-section-help")
                                        .attr("id", help_id)
                                        .child(help)
                                }),
                                el("div").slot(grid).child(boxes),
                            ))
                            .into(),
                    );
                }
            };
        for (field, boxed) in built {
            if let Some(heading) = field.section {
                if !lead.is_empty() {
                    parts.push(el("div").slot(grid).child(std::mem::take(&mut lead)).into());
                }
                close(&mut parts, open.take());
                open = Some((
                    self.field_id(field),
                    heading,
                    field.section_help,
                    vec![boxed],
                ));
            } else if let Some((_, _, _, boxes)) = open.as_mut() {
                boxes.push(boxed);
            } else {
                lead.push(boxed);
            }
        }
        if !lead.is_empty() {
            parts.push(el("div").slot(grid).child(lead).into());
        }
        close(&mut parts, open.take());
        el("div")
            .slot("form-sections")
            .uses(Uses::LOOKS)
            .children(parts)
            .into()
    }

    /// Each field as its label and the text a person would read for its value: a
    /// choice by its label, a switch as `yes` or `no`. Secrets, passwords among them, and
    /// hidden fields are left out. A field with no value has an empty text.
    pub(crate) fn summary_rows(&self, yes: &str, no: &str) -> Vec<(String, String)> {
        self.shape
            .fields
            .iter()
            .filter(|field| {
                !field.is_secret()
                    && !matches!(
                        field.widget,
                        Widget::Input(InputKind::Hidden | InputKind::Password | InputKind::File)
                            | Widget::File
                    )
            })
            .map(|field| {
                let values = self.values_of(field.name);
                let text = match field.widget {
                    Widget::Checkbox | Widget::Switch => {
                        let on = is_on(values.first().map(String::as_str));
                        (if on { yes } else { no }).to_owned()
                    }
                    Widget::Select
                    | Widget::Listbox
                    | Widget::Combobox
                    | Widget::Radio
                    | Widget::OptionCards
                    | Widget::OptionRows
                    | Widget::Segmented
                    | Widget::Chips
                    | Widget::MultiChips
                    | Widget::Multi => {
                        let choices = self.choices_of(field);
                        values
                            .iter()
                            .filter(|value| !value.is_empty())
                            .map(|value| {
                                choices
                                    .iter()
                                    .find(|choice| choice.value() == value)
                                    .map_or_else(
                                        || value.clone(),
                                        |choice| choice.label().to_owned(),
                                    )
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    }
                    _ => values.join(", "),
                };
                (field.label.to_owned(), text)
            })
            .collect()
    }

    /// The form without its buttons: its id, where it posts, what it sends unseen
    /// and its fields. What a native client's form is read from.
    #[cfg(feature = "native-preview")]
    pub(crate) fn bare(&self) -> Element {
        let hidden: Vec<Element> = self
            .hidden
            .iter()
            .map(|(name, value)| {
                el("input")
                    .attr("type", "hidden")
                    .attr("name", name.clone())
                    .attr("value", value.clone())
            })
            .collect();
        // The id a native client names the form by (the errors that answer it, the button that
        // submits it) is the form's own, whatever the prefix its fields' ids carry.
        el("form")
            .slot("form")
            .attr("id", self.shape.id)
            .attr("method", self.method)
            .attr_opt("action", self.action.clone().map(AttrHref))
            .flag("data-ui-form", true)
            .children((self.token_field(), hidden, self.fields_node()))
    }

    /// The field that carries the session's token, for a form that posts: a `GET` form
    /// would put the token in its URL, where logs and the `Referer` keep it, so it has none.
    fn token_field(&self) -> Option<Element> {
        self.csrf
            .clone()
            .filter(|_| !self.method.eq_ignore_ascii_case("get"))
            .map(csrf_field)
    }

    fn into_node(mut self) -> Node {
        let composer = self.composer.take();
        let fields = match &composer {
            Some(foot) => self.composer_fields(foot),
            None => self.fields_node(),
        };
        let pin_on = composer
            .as_ref()
            .and_then(crate::components::ComposerFoot::pin_field)
            .is_some_and(|name| is_on(self.value_of(name)));
        let token = self.token_field();
        let id = self.scope();
        let inline = self.inline;
        // A file goes with the form when no script sent it first.
        let files = self
            .shape
            .fields
            .iter()
            .any(|field| field.widget == Widget::File);
        let hidden: Vec<Element> = self
            .hidden
            .into_iter()
            .map(|(name, value)| {
                el("input")
                    .attr("type", "hidden")
                    .attr("name", name)
                    .attr("value", value)
            })
            .collect();
        el("form")
            .slot("form")
            .attr("id", id)
            .attr("method", self.method)
            .attr_opt("action", self.action.map(AttrHref))
            .attr_opt("enctype", files.then_some("multipart/form-data"))
            .flag("data-ui-form", true)
            .flag("data-inline", inline)
            .flag("data-composer", composer.is_some())
            .uses(if inline {
                Uses::CORE.with(Uses::LOOKS)
            } else {
                Uses::CORE
            })
            .uses(if composer.is_some() {
                Uses::ACTIVITY
            } else {
                Uses::NONE
            })
            .children((
                token,
                hidden,
                fields,
                match composer {
                    Some(foot) => {
                        Some(foot.draw(pin_on, composer_submit(self.actions, self.submit)))
                    }
                    None => actions_of(self.actions, self.submit, self.cancel),
                },
            ))
            .into()
    }
}

/// A composer's submit button: small with a check, unless the app gave one of its own.
fn composer_submit(actions: Actions, submit: Node) -> Option<Button> {
    match actions {
        Actions::Without => None,
        Actions::Drawn(variant) => Some(
            Button::new(submit)
                .variant(variant)
                .size(Size::Sm)
                .icon(crate::icons::CHECK)
                .submit(),
        ),
        Actions::Own(button) => Some(button.into_submit()),
    }
}

/// What ends a form: its submit button in a look, a button of the app's own, or nothing.
#[derive(Clone, Debug)]
enum Actions {
    Drawn(ButtonVariant),
    Own(Box<Button>),
    Without,
}

/// The form's buttons: the cancel link and the submit button, unless the form has none.
fn actions_of(actions: Actions, submit: Node, cancel: Option<(Node, Href)>) -> Option<Element> {
    let submit = match actions {
        Actions::Without => return None,
        Actions::Drawn(variant) => Button::new(submit).variant(variant).submit(),
        Actions::Own(button) => button.into_submit(),
    };
    Some(el("div").slot("form-actions").children((
        cancel.map(|(label, href)| Button::ghost(label).href(href).role(crate::Role::Cancel)),
        submit,
    )))
}

/// The name of the field that carries the CSRF token in a plain form: the one the session
/// layer reads ([`navree_http::csrf::CSRF_FIELD`]).
pub const CSRF_FIELD: &str = navree_http::csrf::CSRF_FIELD;

/// The hidden field that carries `token`, for a form that is not a [`FormView`].
/// The session's token goes in masked afresh each time
/// ([`navree_http::csrf::page_token`]), so no two pages carry the same string
/// and a compressed page says nothing of it; the session's check takes it back.
pub fn csrf_field(token: impl Into<crate::node::AttrValue>) -> Element {
    let token = token.into();
    let masked = token
        .as_text()
        .map(|text| navree_http::csrf::page_token(&text));
    el("input")
        .attr("type", "hidden")
        .attr("name", CSRF_FIELD)
        .attr("value", masked.map_or(token, crate::node::AttrValue::from))
}

/// An already checked URL, as an attribute value.
struct AttrHref(Href);

impl From<AttrHref> for crate::node::AttrValue {
    fn from(href: AttrHref) -> Self {
        href.0.into()
    }
}

fn min_attr(value: usize) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// What goes before the ids of a form with an id prefix: the prefix with anything but letters,
/// digits, `-` and `_` turned into `-`, and no hyphen at either end. `None` when nothing is
/// left, which is no prefix at all.
fn id_scope(prefix: &str) -> Option<String> {
    let clean: String = prefix
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let clean = clean.trim_matches('-');
    (!clean.is_empty()).then(|| clean.to_owned())
}

fn lengths_textarea(mut area: Textarea, rules: &Native) -> Textarea {
    if let Some(min) = rules.min_length {
        area = area.attr("minlength", min_attr(min));
    }
    if let Some(max) = rules.max_length {
        area = area.attr("maxlength", min_attr(max));
    }
    area
}

fn is_on(value: Option<&str>) -> bool {
    matches!(value, Some("true" | "on" | "1"))
}

fn input_only(control: Node) -> Element {
    control.into_element().unwrap_or_else(|| el("div"))
}

/// Sets the id of the input inside `node`, for a label that holds it.
fn with_id(mut node: Node, id: &str) -> Node {
    fn walk(node: &mut Node, id: &str) -> bool {
        if let Node::Element(element) = node {
            if element.tag == "input" {
                element.attrs.push(crate::node::Attr {
                    name: "id",
                    value: crate::node::AttrValue::Text(id.into()),
                });
                return true;
            }
            return element.children.iter_mut().any(|child| walk(child, id));
        }
        false
    }
    walk(&mut node, id);
    node
}

impl<T: Form> Default for FormView<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Form> From<FormView<T>> for Node {
    fn from(view: FormView<T>) -> Self {
        view.into_node()
    }
}

/// Field errors by name.
pub type FieldErrors = BTreeMap<String, Vec<String>>;

/// The words of a form's own checks, by rule key: what a value of the wrong type, a
/// list with more values than it takes, a number with too many decimal places and a
/// phone number that doesn't read say. `:attribute` is the field's label.
///
/// They are defaults. A form reads its messages from the app's validation messages
/// (navree-validation's `AppMessages`): the app's `validation.messages` replace them
/// (`form.number = ":attribute takes digits only"`, or for one field
/// `amount.form.amount`), a translator renders them in the reader's language when it
/// has them (with navree-i18n, a `validation-form-number` message), and a field's
/// `#[form(error = "...")]` wins over all of them.
pub const FORM_MESSAGES: &[(&str, &str)] = &[
    (
        "form.amount",
        ":attribute: enter an amount, like 12,500.50.",
    ),
    ("form.choice", ":attribute: choose one of the options."),
    ("form.date", ":attribute: enter a date."),
    (
        "form.decimal_places",
        ":attribute: use at most 28 decimal places.",
    ),
    ("form.file", ":attribute: choose the file again."),
    ("form.invalid", ":attribute is not valid."),
    ("form.max_choices", "Choose at most :max."),
    ("form.moment", ":attribute: enter a date and time."),
    ("form.number", ":attribute: enter a number."),
    (
        "form.phone",
        ":attribute: enter a phone number, with its country.",
    ),
    (
        "form.phone_extension",
        ":attribute: enter the number without an extension.",
    ),
    ("form.time", ":attribute: enter a time."),
    ("form.unreadable", "This form could not be read."),
];

/// The reader's language for a form: the app's validation messages (with its translator,
/// which renders them in the request's language) and the [`ReaderWords`] of the request
/// (the names of months, the date and time conventions, the slider's words). One value
/// carries both to [`decode_for`], to a [`Wizard`](crate::Wizard), to
/// [`Draft::read_for`](crate::Draft::read_for) and to
/// [`TestView::submit_as_for`](crate::TestView::submit_as_for).
///
/// ```
/// use navree_ui::form::Language;
///
/// // Without an app or a translator, a form speaks English.
/// let language = Language::english();
/// assert_eq!(language.words().check_form, "Check this form");
/// ```
#[derive(Clone)]
pub struct Language {
    messages: AppMessages,
    words: ReaderWords,
    /// The app and its configuration, for the check of a [`Control`]: what `of` finds.
    app: Option<AppContext>,
    config: Option<Arc<Config>>,
}

impl Language {
    /// English, as a form says it without an app: the built-in messages, and English
    /// dates and sliders.
    pub fn english() -> Self {
        Self::new(AppMessages::default(), ReaderWords::english())
    }

    /// A language from the messages and the words of the reader. It has no app: the check of a
    /// [`Control`] gets neither the app nor its configuration (`Language::of` gives it both).
    pub fn new(messages: AppMessages, words: ReaderWords) -> Self {
        Self {
            messages,
            words,
            app: None,
            config: None,
        }
    }

    /// The language of the request behind `ctx`: the app's validation messages and its
    /// [`Localizer`](crate::localize::Localizer). Without an app, English. The app and its
    /// configuration come along, for the check of a [`Control`] to read.
    pub async fn of(ctx: Option<&AppContext>) -> Self {
        let mut language = Self::new(AppMessages::of(ctx).await, ReaderWords::of(ctx).await);
        if let Some(ctx) = ctx {
            language.config = ctx.try_get::<Config>().await;
            language.app = Some(ctx.clone());
        }
        language
    }

    /// What a control's check reads, in this language: its messages, and the app and its
    /// configuration when `of` found them.
    pub(crate) fn control_cx(&self) -> ControlCx<'_> {
        ControlCx::new(&self.messages, self.app.as_ref(), self.config.as_deref())
    }

    /// The app's validation messages.
    pub fn messages(&self) -> &AppMessages {
        &self.messages
    }

    /// The reader's words.
    pub fn words(&self) -> &ReaderWords {
        &self.words
    }
}

impl Default for Language {
    fn default() -> Self {
        Self::english()
    }
}

impl std::fmt::Debug for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Language")
            .field("words", &self.words)
            .finish_non_exhaustive()
    }
}

/// The app's messages as a form of `T` says them: its labels name its fields (over the
/// app's `validation.attributes`; a translator's own names still come first), and the
/// form's own words fill the keys the app has no message for.
fn words<T: Form>(messages: &AppMessages) -> AppMessages {
    words_for(messages, T::FIELDS)
}

/// [`words`] for the fields of a form that is not a type: one described at run time.
fn words_for(messages: &AppMessages, fields: &[FormField]) -> AppMessages {
    messages
        .clone()
        .with_attributes(fields.iter().map(|field| (field.name, field.label)))
        .with_default_messages(FORM_MESSAGES.iter().copied())
}

/// The messages of failed rules, by field: a field's own `error`, else the rule's
/// message in the app's words.
fn rule_errors<T: Form>(violations: &Violations, words: &AppMessages) -> FieldErrors {
    let mut errors = FieldErrors::new();
    for (path, violation) in violations.iter() {
        let text = match T::FIELDS
            .iter()
            .find(|field| field.name == path)
            .and_then(|field| field.error)
        {
            Some(text) => text.to_owned(),
            None => words.render_violation(path, violation),
        };
        let list = errors.entry(path.to_owned()).or_default();
        if !list.contains(&text) {
            list.push(text);
        }
    }
    errors
}

/// The most name-and-value pairs read from one body. A form has far fewer: a body
/// with more is refused before anything is decoded.
const MAX_PAIRS: usize = 1000;

/// The most text a rejected form sends back, over all its fields. Past this a
/// field comes back empty, so a body can't be reflected at five times its size.
const MAX_ECHO: usize = 256 * 1024;

/// Reads a form body, keeping only the pairs whose name is one of `T`'s fields:
/// nothing is allocated for any other name. `None` when the body holds more than
/// [`MAX_PAIRS`] pairs.
fn read_pairs<T: Form>(bytes: &[u8]) -> Option<Vec<(String, String)>> {
    let mut kept = Vec::with_capacity(T::FIELDS.len());
    for (count, (name, value)) in urlencoded::parse(bytes).enumerate() {
        if count >= MAX_PAIRS {
            return None;
        }
        if T::FIELDS.iter().any(|field| field.name == name) || is_phone_country::<T>(&name) {
            kept.push((name.into_owned(), value.into_owned()));
        }
    }
    Some(kept)
}

/// Whether `T` has a file field.
fn has_files<T: Form>() -> bool {
    T::FIELDS.iter().any(|field| field.widget == Widget::File)
}

/// Whether the request's body is a multipart form.
fn is_multipart(parts: &Parts) -> bool {
    parts
        .headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value
                .trim_start()
                .get(..19)
                .is_some_and(|kind| kind.eq_ignore_ascii_case("multipart/form-data"))
        })
}

/// A post's names and values, in order.
type Pairs = Vec<(String, String)>;

/// The files a post brought for a form's file fields: each field's name and the stored file's
/// path.
#[derive(Default)]
struct Posted {
    files: Vec<(String, String)>,
}

/// The pairs of a multipart post, and the files of its file fields, each stored through the
/// app's `Uploads` (the one registered under the field's name, else the app's one). A file
/// the upload refuses is a field error, under the field, in the upload's words. When the post
/// cannot be read, the status to answer; when no upload can store a file, the error.
async fn read_multipart<T: Form>(
    request: Request,
    ctx: Option<&AppContext>,
) -> Result<(Pairs, Posted), Result<StatusCode, AppError>> {
    let Ok(mut form) =
        <navree_http::extract::Multipart as FromRequest>::from_request(request).await
    else {
        return Err(Ok(StatusCode::BAD_REQUEST));
    };
    let mut pairs = Vec::with_capacity(T::FIELDS.len());
    // Only an upload adds to it, and an upload needs the `storage` feature.
    #[cfg_attr(not(feature = "storage"), allow(unused_mut))]
    let mut posted = Posted::default();
    #[cfg(feature = "storage")]
    let mut kept: Vec<(Arc<crate::Uploads>, navree_storage::StoredFile)> = Vec::new();
    let mut parts = 0_usize;
    // The file fields that already had a file in this post, stored or refused.
    let mut sent: Vec<String> = Vec::new();
    let outcome: Result<(), Result<StatusCode, AppError>> = loop {
        let field = match form.next_field().await {
            Ok(Some(field)) => field,
            Ok(None) => break Ok(()),
            Err(error) => break Err(Ok(error.to_app_error().status)),
        };
        parts += 1;
        if parts > MAX_PAIRS {
            break Err(Ok(StatusCode::PAYLOAD_TOO_LARGE));
        }
        let Some(name) = field.name().map(str::to_owned) else {
            continue;
        };
        let is_file = T::FIELDS
            .iter()
            .any(|f| f.name == name && f.widget == Widget::File);
        match field.file_name().map(str::to_owned) {
            // A file name of nothing is a browser saying no file was chosen.
            Some(raw) if is_file && !raw.trim().is_empty() => {
                // A file field holds one file: the first is the field's, and a later part under
                // the same name is not stored, so nothing is left on the disk that no value names.
                if sent.contains(&name) {
                    continue;
                }
                sent.push(name.clone());
                #[cfg(feature = "storage")]
                {
                    let Some(uploads) = uploads_for(ctx, &name).await else {
                        break Err(Err(AppError::internal(format!(
                            "the form's file field `{name}` needs an `Uploads` in the app (registered under `{name}`, or one for the app)"
                        ))));
                    };
                    match uploads.store_field(field, &raw).await {
                        Ok(Ok(stored)) => {
                            posted.files.push((name.clone(), stored.path.clone()));
                            kept.push((uploads, stored));
                        }
                        Ok(Err(refused)) => {
                            pairs.push((format!("{FILE_REFUSED}{name}"), refused.message))
                        }
                        Err(error) => break Err(Err(error)),
                    }
                }
                #[cfg(not(feature = "storage"))]
                {
                    let _ = (field, raw, ctx);
                    break Err(Err(AppError::internal(format!(
                        "the form's file field `{name}` needs navree-ui's `storage` feature to store a posted file"
                    ))));
                }
            }
            Some(_) => {}
            None => {
                if !(T::FIELDS.iter().any(|f| f.name == name) || is_phone_country::<T>(&name)) {
                    continue;
                }
                match field.text().await {
                    Ok(text) => pairs.push((name, text)),
                    Err(error) => break Err(Ok(error.to_app_error().status)),
                }
            }
        }
    };
    match outcome {
        Ok(()) => Ok((pairs, posted)),
        Err(failure) => {
            // A post that failed half way keeps none of its files.
            #[cfg(feature = "storage")]
            for (uploads, stored) in kept {
                uploads.forget(std::slice::from_ref(&stored)).await;
            }
            Err(failure)
        }
    }
}

/// The upload a file field stores its files with: the one registered under its name, else the
/// app's one.
#[cfg(feature = "storage")]
async fn uploads_for(ctx: Option<&AppContext>, name: &str) -> Option<Arc<crate::Uploads>> {
    let ctx = ctx?;
    match ctx.get_named::<crate::Uploads>(name).await {
        Ok(uploads) => Some(uploads),
        Err(_) => ctx.try_get::<crate::Uploads>().await,
    }
}

/// The prefix of the pair that carries why the upload refused a file field's file.
const FILE_REFUSED: &str = "\0refused:";

/// The path the key `key`, posted under the file field `name`, names for `owner`: when the app
/// signed it for this person and for the folder of the field's `Uploads`, and the file it names
/// still fits that upload's limits now. Anything else is no file.
#[cfg(feature = "storage")]
async fn file_of_key(
    ctx: Option<&AppContext>,
    signer: Option<&navree_http::UrlSigner>,
    owner: &str,
    name: &str,
    key: &str,
) -> Option<String> {
    let uploads = uploads_for(ctx, name).await?;
    let path = crate::upload::file_path_for(signer?, owner, &uploads.folder(), key)?;
    uploads.still_fits(&path).await.then_some(path)
}

/// Without the `storage` feature a form has no `Uploads` to hold a key to: no key is a file.
#[cfg(not(feature = "storage"))]
async fn file_of_key(
    ctx: Option<&AppContext>,
    signer: Option<&navree_http::UrlSigner>,
    owner: &str,
    name: &str,
    key: &str,
) -> Option<String> {
    let _ = (ctx, signer, owner, name, key);
    None
}

/// Each file field's value as the form reads it, and as a refused form shows it again, and the
/// errors of the file fields. The value is the path of the file the post brought; else of the
/// file its key names ([`file_key_for`](crate::upload::file_key_for), signed by the app for the
/// person posting and the folder of the field's upload, for a file that still fits the field's
/// limits): a key that does not read is no file, and an error. A refused form shows the key of
/// each file, made for the same person, so it is not chosen again.
async fn file_values<T: Form>(
    pairs: Pairs,
    posted: Posted,
    signer: Option<&navree_http::UrlSigner>,
    owner: &str,
    ctx: Option<&AppContext>,
    words: &AppMessages,
) -> (Pairs, Pairs, FieldErrors) {
    let mut errors = FieldErrors::new();
    let mut read = Vec::with_capacity(pairs.len());
    let mut shown = Vec::with_capacity(pairs.len());
    let mut keys: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in pairs {
        if let Some(field) = name.strip_prefix(FILE_REFUSED) {
            errors.entry(field.to_owned()).or_default().push(value);
            continue;
        }
        let is_file = T::FIELDS
            .iter()
            .any(|f| f.name == name && f.widget == Widget::File);
        if is_file {
            // The first key wins: a form posts one per field.
            if !value.trim().is_empty() {
                keys.entry(name).or_insert(value);
            }
            continue;
        }
        read.push((name.clone(), value.clone()));
        shown.push((name, value));
    }
    for field in T::FIELDS.iter().filter(|f| f.widget == Widget::File) {
        let name = field.name;
        if errors.contains_key(name) {
            continue;
        }
        let brought = posted
            .files
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, path)| path.clone());
        let path = match brought {
            Some(path) => Some(path),
            None => match keys.get(name) {
                Some(key) => match file_of_key(ctx, signer, owner, name, key).await {
                    Some(path) => Some(path),
                    None => {
                        errors.insert(name.to_owned(), vec![words.render(name, "form.file", &[])]);
                        None
                    }
                },
                None => None,
            },
        };
        if let Some(path) = path {
            if let Some(signer) = signer {
                shown.push((
                    name.to_owned(),
                    crate::upload::file_key_for(signer, owner, &path),
                ));
            }
            read.push((name.to_owned(), path));
        }
    }
    (read, shown, errors)
}

/// Whether `name` is the country posted with one of `T`'s phone fields.
fn is_phone_country<T: Form>(name: &str) -> bool {
    name.strip_suffix("_country").is_some_and(|field| {
        T::FIELDS
            .iter()
            .any(|f| f.name == field && f.widget.is_phone())
    })
}

/// The pairs with each phone field's number read in the country posted with
/// it, and the errors of those that don't read. A valid number is written
/// in E.164 (a `Phone` keeps its extension after it); one that isn't valid
/// in its country, or an extension in a text field (E.164 has no room for
/// it), is a field error, and the text stays as typed for the form to show.
/// A `Phone` posted without a country is left to read in the request's
/// region; text without one must carry its calling code.
#[cfg(feature = "phone")]
fn read_phones<T: Form>(
    pairs: &[(String, String)],
    words: &AppMessages,
) -> (Vec<(String, String)>, FieldErrors) {
    use navree_phone::{PhoneNumber, Region};
    let mut errors = FieldErrors::new();
    let read = pairs
        .iter()
        .map(|(name, value)| {
            let as_typed = (name.clone(), value.clone());
            let Some(field) = T::FIELDS
                .iter()
                .find(|field| field.name == name && field.widget.is_phone())
            else {
                return as_typed;
            };
            if value.trim().is_empty() {
                return as_typed;
            }
            let text = field.widget == Widget::PhoneText;
            let country = format!("{name}{}", crate::phone::COUNTRY_SUFFIX);
            let region = pairs
                .iter()
                .find(|(other, _)| *other == country)
                .and_then(|(_, code)| Region::parse(code));
            if region.is_none() && !text {
                return as_typed;
            }
            let refuse = |errors: &mut FieldErrors, why: String| {
                let message = field.error.map_or(why, str::to_owned);
                errors.insert(name.clone(), vec![message]);
            };
            match PhoneNumber::parse(value, region) {
                Ok(number) if text && number.extension().is_some() => {
                    refuse(&mut errors, words.render(name, "form.phone_extension", &[]));
                    as_typed
                }
                Ok(number) => {
                    let written = match number.extension() {
                        Some(extension) => format!("{number} ext. {extension}"),
                        None => number.as_str().to_owned(),
                    };
                    (name.clone(), written)
                }
                Err(_) => {
                    refuse(&mut errors, words.render(name, "form.phone", &[]));
                    as_typed
                }
            }
        })
        .collect();
    (read, errors)
}

/// What a rejected form may show again: never what a secret field holds, and a bounded amount.
/// A `String` field named `password` (or ending in it) is a password input, and so is any field
/// with `#[form(widget = password)]`; a field drawn by a control under such a name is a secret,
/// and so is a field whose control says its value is one.
fn echo<T: Form>(values: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut left = MAX_ECHO;
    values
        .into_iter()
        .filter(|(name, value)| {
            let secret = T::FIELDS.iter().any(|field| {
                field.is_secret()
                    && (field.name == name
                        || (field.widget.is_phone()
                            && name.strip_suffix("_country") == Some(field.name)))
            });
            if secret || value.len() > left {
                return false;
            }
            left -= value.len();
            true
        })
        .collect()
}

/// Non-empty values posted or normalized for secret fields in `fields`, including trimmed forms
/// when whitespace surrounds a value.
fn hidden_values<'a>(fields: &[FormField], pairs: &'a [(String, String)]) -> Vec<&'a str> {
    let mut hidden: Vec<&str> = Vec::new();
    for (name, value) in pairs {
        if value.is_empty()
            || !fields
                .iter()
                .any(|field| field.name == name && field.is_secret())
        {
            continue;
        }
        hidden.push(value.as_str());
        let trimmed = value.trim();
        if !trimmed.is_empty() && trimmed != value.as_str() {
            hidden.push(trimmed);
        }
    }
    hidden.sort_by_key(|value| std::cmp::Reverse(value.len()));
    hidden.dedup();
    hidden
}

/// Replaces every non-empty secret in `secrets` inside `message` with four dots, locating all
/// spans in the original text first and merging overlapping spans so one secret never splits
/// another.
pub(crate) fn mask_text(message: &str, secrets: &[&str]) -> String {
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for &secret in secrets {
        if secret.is_empty() {
            continue;
        }
        for (start, matched) in message.match_indices(secret) {
            spans.push((start, start + matched.len()));
        }
    }
    if spans.is_empty() {
        return message.to_owned();
    }
    spans.sort_by_key(|&(start, end)| (start, std::cmp::Reverse(end)));
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(spans.len());
    for (start, end) in spans {
        if let Some(last) = merged.last_mut()
            && start < last.1
        {
            last.1 = last.1.max(end);
        } else {
            merged.push((start, end));
        }
    }
    let mut out = String::with_capacity(message.len());
    let mut pos = 0;
    for (start, end) in merged {
        out.push_str(&message[pos..start]);
        out.push_str("\u{2022}\u{2022}\u{2022}\u{2022}");
        pos = end;
    }
    out.push_str(&message[pos..]);
    out
}

/// Replaces every secret value in `errors` with four dots, as a wizard masks its step errors.
fn mask_errors(mut errors: FieldErrors, hidden: &[&str]) -> FieldErrors {
    if hidden.is_empty() {
        return errors;
    }
    for list in errors.values_mut() {
        for message in list.iter_mut() {
            *message = mask_text(message, hidden);
        }
    }
    errors
}

/// Whether `bytes` is `HH:MM`.
fn is_hour_minute(bytes: &[u8]) -> bool {
    bytes.len() == 5
        && bytes[2] == b':'
        && bytes[..2].iter().chain(&bytes[3..]).all(u8::is_ascii_digit)
}

/// Whether the field holds a date and time: a `NaiveDateTime` on the browser's field, or
/// an instant.
fn is_moment(field: &FormField) -> bool {
    field.instant
        || matches!(
            field.widget,
            Widget::Input(InputKind::DateTime) | Widget::DateTimePicker
        )
}

/// What a browser posts, put the way the type reads it. A time is posted as hours and
/// minutes: `14:30` is `14:30:00`. A date and time is posted to the minute and with no
/// zone: `2026-11-04T14:30` is `2026-11-04T14:30:00`, and for an instant it is in UTC, so
/// it ends in `Z`. Text that already has a zone, or isn't a date and time, is left as it is.
fn browser_text<T: Form>(name: &str, value: &str) -> String {
    let Some(field) = T::FIELDS.iter().find(|field| field.name == name) else {
        return value.to_owned();
    };
    let bytes = value.as_bytes();
    if matches!(
        field.widget,
        Widget::TimePicker | Widget::Input(InputKind::Time)
    ) && is_hour_minute(bytes)
    {
        return format!("{value}:00");
    }
    if !is_moment(field) {
        return value.to_owned();
    }
    let mut text = value.to_owned();
    if bytes.len() == 16 && bytes[10] == b'T' && is_hour_minute(&bytes[11..]) {
        text.push_str(":00");
    }
    if field.instant && text.parse::<navree_datetime::DateTime>().is_ok() {
        text.push('Z');
    }
    text
}

/// The date and times `text` says that the calendar and the clock have to hold: the wall
/// time as typed, and for an instant that names a zone the same moment in UTC, which is what
/// is stored (`9999-12-31T23:30-05:00` is on 10,000-01-01 in UTC, past the calendar). A field
/// that is not an instant takes no zone, so a text with one is the type's own error.
fn moments(field: &FormField, text: &str) -> Vec<navree_datetime::DateTime> {
    let text = text.trim();
    if let Ok(wall) = text.parse::<navree_datetime::DateTime>() {
        return vec![wall];
    }
    if !field.instant {
        return Vec::new();
    }
    match navree_datetime::Zoned::parse_rfc3339(text) {
        Ok(at) => vec![at.date_time(), at.timestamp().date_time_utc()],
        Err(_) => Vec::new(),
    }
}

/// The grid of a slider field: its own function, or its `range` rule in steps of 1.
fn slider_spec<T: Form>(field: &FormField) -> crate::flow::SliderSpec {
    slider_spec_in(T::RULES, field)
}

/// [`slider_spec`] against `rules`.
fn slider_spec_in(rules: &[FieldRules], field: &FormField) -> crate::flow::SliderSpec {
    if let Some(grid) = field.slider {
        return grid();
    }
    let rules = native_in(rules, field);
    let number = |text: Option<&str>, otherwise: i64| {
        text.and_then(|text| crate::flow::Decimal::from_browser(text).ok())
            .unwrap_or_else(|| crate::flow::Decimal::from(otherwise))
    };
    crate::flow::SliderSpec::new(number(rules.min, 0), number(rules.max, 100))
}

/// What the date and time fields say of the posted text, which the typed value can't: a
/// year the calendar doesn't draw (outside 1 to 9999) and a time that is not a time of day
/// (a leap second, a fraction of a second) are always refused, and the rules a field was
/// given with `date_rules` or `time_rules` hold the server as they held the browser, so a
/// value the picker drew as off is off here. Text that isn't a day or a time is left to the
/// type's own error. The days' and times' words are the reader's (`reader`), or the field's
/// own `error`; the decimal places' are the app's (`form.decimal_places`).
///
/// A field drawn by a control is held to the control's check, with `cx`. A control field that
/// is not optional and was left out of the post reads as empty, as an input does, and the
/// check holds that value too.
fn refused_by_pickers<T: Form>(
    pairs: &[(String, String)],
    words: &AppMessages,
    reader: &ReaderWords,
    cx: &ControlCx<'_>,
) -> FieldErrors {
    let dates = &reader.dates;
    let mut out = FieldErrors::new();
    let left_out: Vec<(String, String)> = T::FIELDS
        .iter()
        .filter(|field| {
            matches!(field.widget, Widget::Control(_))
                && !field.optional
                && !pairs.iter().any(|(name, _)| name == field.name)
        })
        .map(|field| (field.name.to_owned(), String::new()))
        .collect();
    for (name, value) in pairs.iter().chain(&left_out) {
        let Some(field) = T::FIELDS.iter().find(|field| field.name == name) else {
            continue;
        };
        let why = match field.widget {
            // The control's own check, whatever else the field says of its type: a control
            // over an instant is held to the control's rules, not to the calendar's.
            Widget::Control(control) => {
                if value.is_empty() && field.optional {
                    continue;
                }
                control.check(value, cx).err()
            }
            // A date and time has no picker rules of its own, but the calendar and the
            // time of day are the same: a year outside 1 to 9999, a leap second and a
            // fraction of a second are refused.
            _ if is_moment(field) => moments(field, value).iter().find_map(|at| {
                let date_rules = field.date_rules.map(|rules| rules()).unwrap_or_default();
                let time_rules = field.time_rules.map(|rules| rules()).unwrap_or_default();
                date_rules
                    .check(at.date())
                    .err()
                    .map(|error| error.message(dates))
                    .or_else(|| {
                        time_rules
                            .check(at.time())
                            .err()
                            .map(|error| error.message(dates))
                    })
            }),
            // A number is read exactly or not at all: past 28 decimal places a `Decimal` would
            // round, and what is stored would not be what was typed.
            Widget::Input(InputKind::Number) if field.decimal => {
                let text = value.trim();
                (rust_decimal::Decimal::from_str_exact(text).is_err()
                    && text.parse::<rust_decimal::Decimal>().is_ok())
                .then(|| words.render(name, "form.decimal_places", &[]))
            }
            Widget::DatePicker | Widget::Input(InputKind::Date) => {
                let Ok(day) = value.trim().parse::<Date>() else {
                    continue;
                };
                let rules = field.date_rules.map(|rules| rules()).unwrap_or_default();
                rules.check(day).err().map(|error| error.message(dates))
            }
            Widget::TimePicker | Widget::Input(InputKind::Time) => {
                let Ok(time) = value.trim().parse::<Time>() else {
                    continue;
                };
                let rules = field.time_rules.map(|rules| rules()).unwrap_or_default();
                rules.check(time).err().map(|error| error.message(dates))
            }
            Widget::Slider => {
                // An optional field left empty is no value, and the rules say if it may be.
                if value.is_empty() && field.optional {
                    continue;
                }
                let spec = slider_spec::<T>(field);
                spec.check(value.trim())
                    .err()
                    .map(|error| spec.message(error, &reader.slider))
            }
            _ => None,
        };
        if let Some(text) = why {
            let text = field.error.map_or(text, str::to_owned);
            let list = out.entry(name.clone()).or_default();
            if !list.contains(&text) {
                list.push(text);
            }
        }
    }
    out
}

/// Decodes submitted pairs into `T` and runs its rules: what [`Submit`] and
/// tests share. Empty values of optional fields are absent, an unchecked box
/// is `false`, and a missing text field is empty. A pair that isn't one of `T`'s
/// fields is dropped, so a field marked `#[form(skip)]` can't be set by the client.
///
/// The date and time fields are held to their pickers' rules too, whether or not the
/// type has a `custom` rule of its own: see `date_rules` and `time_rules` on
/// [`FormField`], and what is always refused (a year outside 1 to 9999, a leap second,
/// a fraction of a second).
pub fn decode<T>(pairs: &[(String, String)]) -> Result<T, FieldErrors>
where
    T: Form + DeserializeOwned + Validate,
{
    decode_with(pairs, &AppMessages::default())
}

/// [`decode`] in the app's words: the rules' messages, and the form's own
/// ([`FORM_MESSAGES`]), come from `messages` (the app's `validation.messages` and its
/// translator, navree-validation's `AppMessages::of`), with the form's labels as the
/// fields' names. The date, time and slider messages are English; [`decode_for`] says
/// them in the reader's language.
pub fn decode_with<T>(pairs: &[(String, String)], messages: &AppMessages) -> Result<T, FieldErrors>
where
    T: Form + DeserializeOwned + Validate,
{
    decode_in::<T>(pairs, messages, &ReaderWords::english(), None, None)
}

/// [`decode`] in the reader's language: the messages of the app, and the names of months
/// and the words of the date, time and slider checks of the reader. What [`Submit`] uses
/// ([`Language::of`] reads both from the request's app). It is the one decode that gives the
/// check of a [`Control`] the app and its configuration, when the language has them.
pub fn decode_for<T>(pairs: &[(String, String)], language: &Language) -> Result<T, FieldErrors>
where
    T: Form + DeserializeOwned + Validate,
{
    decode_in::<T>(
        pairs,
        &language.messages,
        &language.words,
        language.app.as_ref(),
        language.config.as_deref(),
    )
}

/// Runs the check of every field in `fields` that a control draws, as [`decode_for`] does for
/// a derived form: for the reader of a form described at run time, which has no type to decode
/// into. The errors are by field name, a field's own `error` in place of the control's message.
/// An optional field left empty is not checked, and a field that is not optional and is left
/// out of `pairs` reads as empty, and is checked as that. The control reads the app and its
/// configuration from `language` (`Language::of` finds both).
///
/// ```
/// use navree_ui::form::{
///     Control, ControlCx, ControlField, FieldControl, FormField, Language, Widget, check_controls,
/// };
/// use navree_ui::{Node, el};
///
/// struct Slot;
///
/// impl FieldControl for Slot {
///     fn name(&self) -> &'static str {
///         "app.slot"
///     }
///
///     fn draw(&self, field: &ControlField<'_>) -> Node {
///         el("input").attr("name", field.name.to_owned()).into()
///     }
///
///     fn check(&self, value: &str, _cx: &ControlCx<'_>) -> Result<(), String> {
///         match value {
///             "morning" | "evening" => Ok(()),
///             _ => Err("Choose morning or evening".to_owned()),
///         }
///     }
/// }
///
/// static SLOT: Slot = Slot;
///
/// let fields = [FormField::new(
///     "slot",
///     "Delivery slot",
///     Widget::Control(Control::new(&SLOT)),
/// )];
/// let posted = vec![("slot".to_owned(), "night".to_owned())];
/// let errors = check_controls(&fields, &posted, &Language::english());
/// assert_eq!(errors["slot"][0], "Choose morning or evening");
/// ```
pub fn check_controls(
    fields: &[FormField],
    pairs: &[(String, String)],
    language: &Language,
) -> FieldErrors {
    let words = words_for(&language.messages, fields);
    let cx = ControlCx::new(&words, language.app.as_ref(), language.config.as_deref());
    let mut errors = FieldErrors::new();
    for field in fields {
        let Widget::Control(control) = field.widget else {
            continue;
        };
        let mut posted: Vec<&str> = pairs
            .iter()
            .filter(|(name, _)| name == field.name)
            .map(|(_, value)| value.as_str())
            .collect();
        if posted.is_empty() {
            posted.push("");
        }
        for value in posted {
            if value.is_empty() && field.optional {
                continue;
            }
            if let Err(text) = control.check(value, &cx) {
                let text = field.error.map_or(text, str::to_owned);
                let list = errors.entry(field.name.to_owned()).or_default();
                if !list.contains(&text) {
                    list.push(text);
                }
            }
        }
    }
    let hidden = hidden_values(fields, pairs);
    mask_errors(errors, &hidden)
}

fn decode_in<T>(
    pairs: &[(String, String)],
    messages: &AppMessages,
    local_words: &ReaderWords,
    app: Option<&AppContext>,
    config: Option<&Config>,
) -> Result<T, FieldErrors>
where
    T: Form + DeserializeOwned + Validate,
{
    let words = words::<T>(messages);
    let over = over_limit::<T>(pairs, &words);
    let mut secret_pairs: Vec<(String, String)> = pairs.to_vec();
    let outcome =
        match decode_values::<T>(pairs, &words, local_words, app, config, &mut secret_pairs) {
            Ok(value) if over.is_empty() => return Ok(value),
            Ok(value) => {
                for (name, text) in value.values() {
                    secret_pairs.push((name.to_owned(), text));
                }
                over
            }
            Err(mut errors) => {
                for (name, texts) in over {
                    errors.entry(name).or_insert(texts);
                }
                errors
            }
        };
    let hidden = hidden_values(T::FIELDS, &secret_pairs);
    Err(mask_errors(outcome, &hidden))
}

/// The values a list field holds in a post: not empty, and none that holds the
/// separator, as [`decode`] reads them.
fn list_values<'a>(pairs: &'a [(String, String)], name: &'a str) -> impl Iterator<Item = &'a str> {
    pairs
        .iter()
        .filter(move |(field, _)| field == name)
        .map(|(_, value)| value.as_str())
        .filter(|value| !value.is_empty() && !value.contains(SEPARATOR))
}

/// The non-empty values posted under `name`.
fn list_values_all<'a>(
    pairs: &'a [(String, String)],
    name: &'a str,
) -> impl Iterator<Item = &'a str> {
    pairs
        .iter()
        .filter(move |(field, _)| field == name)
        .map(|(_, value)| value.as_str())
        .filter(|value| !value.is_empty())
}

/// The list fields that took more values than their limit. A limit the browser keeps
/// is only a convenience, so the post is held to it too: with JavaScript off, this is
/// the only check.
fn over_limit<T: Form>(pairs: &[(String, String)], words: &AppMessages) -> FieldErrors {
    let mut errors = FieldErrors::new();
    for field in T::FIELDS {
        // A post is held to the choices a field lists, as the browser would offer them.
        if field.widget.is_listed_choice() && !field.options.is_empty() {
            let unknown = list_values_all(pairs, field.name)
                .any(|value| !field.options.iter().any(|(own, _)| *own == value));
            if unknown {
                errors.insert(
                    field.name.to_owned(),
                    vec![words.render(field.name, "form.choice", &[])],
                );
                continue;
            }
        }
        let (true, Some(max)) = (field.widget.is_list(), field.max) else {
            continue;
        };
        if list_values(pairs, field.name).count() > max as usize {
            errors.insert(
                field.name.to_owned(),
                vec![words.render(field.name, "form.max_choices", &[("max", max.to_string())])],
            );
        }
    }
    errors
}

fn decode_values<T>(
    pairs: &[(String, String)],
    words: &AppMessages,
    local_words: &ReaderWords,
    app: Option<&AppContext>,
    config: Option<&Config>,
    secret_pairs: &mut Vec<(String, String)>,
) -> Result<T, FieldErrors>
where
    T: Form + DeserializeOwned + Validate,
{
    // A browser posts `14:30` for a time and `2026-11-04T14:30` for a date and time; the
    // type reads `14:30:00` and `2026-11-04T14:30:00`.
    let pairs: Vec<(String, String)> = pairs
        .iter()
        .map(|(name, value)| {
            let normalized = browser_text::<T>(name, value);
            if normalized != *value {
                secret_pairs.push((name.clone(), normalized.clone()));
            }
            (name.clone(), normalized)
        })
        .collect();
    let cx = ControlCx::new(words, app, config);
    let refused = refused_by_pickers::<T>(&pairs, words, local_words, &cx);
    let outcome = read::<T>(&pairs, words, &cx, &refused, secret_pairs);
    if refused.is_empty() {
        return outcome;
    }
    // The value read fine, or failed for other reasons: the rules' words join whatever else
    // there is to say. A date and time or a decimal says one thing about itself, though: when
    // the rules or the type already said what is wrong with it, that is the message.
    let mut errors = outcome.err().unwrap_or_default();
    for (name, texts) in refused {
        let field = T::FIELDS.iter().find(|field| field.name == name);
        let says_once = field.is_some_and(|field| is_moment(field) || field.decimal);
        if says_once && errors.contains_key(&name) {
            continue;
        }
        // A control that refuses a text has said what is wrong with it: when the field's type
        // cannot read that text either, the form's own words for a value of the wrong type
        // would say it a second time, less exactly.
        if let Some(field) = field.filter(|field| matches!(field.widget, Widget::Control(_))) {
            let of_the_type = words.render(field.name, type_error_key(field), &[]);
            if let Some(list) = errors.get_mut(&name) {
                list.retain(|text| *text != of_the_type);
            }
        }
        let list = errors.entry(name).or_default();
        for text in texts {
            if !list.contains(&text) {
                list.push(text);
            }
        }
    }
    Err(errors)
}

/// The value the pairs say, and the rules of its type.
fn read<T>(
    pairs: &[(String, String)],
    words: &AppMessages,
    cx: &ControlCx<'_>,
    refused: &FieldErrors,
    secret_pairs: &mut Vec<(String, String)>,
) -> Result<T, FieldErrors>
where
    T: Form + DeserializeOwned + Validate,
{
    #[cfg(feature = "phone")]
    let (phones, phone_errors) = read_phones::<T>(pairs, words);
    #[cfg(feature = "phone")]
    for (name, value) in &phones {
        secret_pairs.push((name.clone(), value.clone()));
    }
    #[cfg(feature = "phone")]
    let pairs = phones.as_slice();
    // A list field's values are read together: the deserializer takes a name once.
    let lists: Vec<(&'static str, String)> = T::FIELDS
        .iter()
        .filter(|field| field.widget.is_list())
        .map(|field| {
            let mut joined = String::new();
            let mut count = 0;
            for (_, value) in pairs.iter().filter(|(name, _)| name == field.name) {
                if value.is_empty() || value.contains(SEPARATOR) {
                    continue;
                }
                if count == MAX_MANY {
                    break;
                }
                if count > 0 {
                    joined.push(SEPARATOR);
                }
                joined.push_str(value);
                count += 1;
            }
            (field.name, joined)
        })
        .collect();
    let mut kept: Vec<(&str, &str)> = Vec::with_capacity(pairs.len() + T::FIELDS.len());
    for (name, value) in pairs {
        let Some(field) = T::FIELDS.iter().find(|field| field.name == name) else {
            continue;
        };
        if field.widget.is_list() {
            continue;
        }
        if value.is_empty() && field.optional {
            continue;
        }
        kept.push((name, value));
    }
    for (name, joined) in &lists {
        if !(joined.is_empty() && T::FIELDS.iter().any(|f| f.name == *name && f.optional)) {
            kept.push((name, joined));
        }
    }
    for field in T::FIELDS {
        if kept.iter().any(|(name, _)| *name == field.name) || field.optional {
            continue;
        }
        match field.widget {
            Widget::Checkbox | Widget::Switch => kept.push((field.name, "false")),
            Widget::Input(_)
            | Widget::Control(_)
            | Widget::Textarea { .. }
            | Widget::Select
            | Widget::Listbox
            | Widget::Combobox
            | Widget::Radio
            | Widget::OptionCards
            | Widget::OptionRows
            | Widget::Segmented
            | Widget::Chips
            | Widget::DatePicker
            | Widget::TimePicker
            | Widget::DateTimePicker
            | Widget::Money
            | Widget::Phone
            | Widget::PhoneText
            | Widget::Slider
            | Widget::File => kept.push((field.name, "")),
            // Read above, with the values it has.
            Widget::Multi | Widget::MultiChips => {}
        }
    }
    // Serde stops at the first value of the wrong type. To name every such field,
    // take the one it names out and read again: a field that is gone reports
    // only at the end, as missing, which ends the loop.
    let mut wrong = FieldErrors::new();
    // Phone numbers that don't read in their country are wrong like a value
    // of the wrong type: reported first, with the rest of those.
    #[cfg(feature = "phone")]
    wrong.extend(phone_errors);
    let mut stripped = false;
    let value: T = loop {
        let encoded = encode(&kept);
        match serde_path_to_error::deserialize(urlencoded::Deserializer::new(encoded.as_bytes())) {
            Ok(value) if wrong.is_empty() => break value,
            Ok(value) => {
                if !stripped && let Err(violations) = value.validate() {
                    for (name, text) in value.values() {
                        secret_pairs.push((name.to_owned(), text));
                    }
                    for (name, texts) in rule_errors::<T>(&violations, words) {
                        wrong.entry(name).or_insert(texts);
                    }
                }
                return Err(wrong);
            }
            Err(error) => {
                let more = type_error::<T>(&error, &kept, words, cx, refused);
                let before = kept.len();
                let mut known = false;
                for name in more.keys() {
                    known |= T::FIELDS.iter().any(|field| field.name == name);
                    kept.retain(|(kept_name, _)| kept_name != name);
                }
                let progressed = kept.len() < before;
                if progressed {
                    stripped = true;
                }
                if !known && !wrong.is_empty() {
                    // Only a field taken out above can be missing now.
                    return Err(wrong);
                }
                for (name, texts) in more {
                    wrong.entry(name).or_insert(texts);
                }
                if !known || !progressed {
                    return Err(wrong);
                }
            }
        }
    };
    match value.validate() {
        Ok(()) => {
            if !refused.is_empty() {
                for (name, text) in value.values() {
                    secret_pairs.push((name.to_owned(), text));
                }
            }
            Ok(value)
        }
        Err(violations) => {
            for (name, text) in value.values() {
                secret_pairs.push((name.to_owned(), text));
            }
            Err(rule_errors::<T>(&violations, words))
        }
    }
}

/// What a value of the wrong type says: the field's own `error`, else the control's
/// [`parse_error`](FieldControl::parse_error) when its check accepted the text, else the app's
/// words for its kind of field ([`FORM_MESSAGES`]).
fn type_error<T: Form>(
    error: &serde_path_to_error::Error<urlencoded::Error>,
    kept: &[(&str, &str)],
    words: &AppMessages,
    cx: &ControlCx<'_>,
    refused: &FieldErrors,
) -> FieldErrors {
    let path = error.path().to_string();
    let field = T::FIELDS.iter().find(|field| field.name == path);
    let text = match field {
        Some(FormField {
            error: Some(text), ..
        }) => (*text).to_owned(),
        Some(
            field @ FormField {
                widget: Widget::Control(control),
                ..
            },
        ) if !refused.contains_key(field.name) => {
            let raw = kept
                .iter()
                .find(|(name, _)| *name == field.name)
                .map(|(_, value)| *value)
                .unwrap_or_default();
            control
                .parse_error(raw, cx)
                .unwrap_or_else(|| words.render(field.name, type_error_key(field), &[]))
        }
        Some(field) => words.render(field.name, type_error_key(field), &[]),
        None => words.render("_form", "form.unreadable", &[]),
    };
    let mut errors = FieldErrors::new();
    errors.insert(
        if field.is_some() {
            path
        } else {
            String::from("_form")
        },
        vec![text],
    );
    errors
}

/// The rule key of a value of the wrong type in `field` (see [`FORM_MESSAGES`]).
fn type_error_key(field: &FormField) -> &'static str {
    match field.widget {
        Widget::Money => "form.amount",
        Widget::Input(InputKind::Number) => "form.number",
        Widget::Input(InputKind::Date) | Widget::DatePicker => "form.date",
        Widget::Input(InputKind::Time) | Widget::TimePicker => "form.time",
        Widget::Input(InputKind::DateTime) | Widget::DateTimePicker => "form.moment",
        _ if field.instant => "form.moment",
        Widget::Select
        | Widget::Listbox
        | Widget::Combobox
        | Widget::Multi
        | Widget::Radio
        | Widget::OptionCards
        | Widget::OptionRows
        | Widget::Segmented
        | Widget::Chips
        | Widget::MultiChips => "form.choice",
        Widget::Phone | Widget::PhoneText => "form.phone",
        _ => "form.invalid",
    }
}

/// Encodes pairs for [`urlencoded`].
pub(crate) fn encode(pairs: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(
        pairs
            .iter()
            .map(|(name, value)| name.len() + value.len() + 2)
            .sum(),
    );
    for (at, (name, value)) in pairs.iter().enumerate() {
        if at > 0 {
            out.push('&');
        }
        encode_into(&mut out, name);
        out.push('=');
        encode_into(&mut out, value);
    }
    out
}

/// Percent-encodes `text` for a query string.
pub(crate) fn encode_into(out: &mut String, text: &str) {
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte))
            }
            _ => {
                out.push('%');
                out.push(
                    char::from_digit(u32::from(byte >> 4), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase(),
                );
                out.push(
                    char::from_digit(u32::from(byte & 15), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase(),
                );
            }
        }
    }
}

/// Whether the browser says this request came from this site. Browsers state it in
/// `Sec-Fetch-Site`, which no page can set, or in `Origin` when they predate that or
/// the page isn't on HTTPS: the `Origin` must name this host, and the scheme the request
/// itself carries when it carries one (HTTP/2 and HTTP/3 do, an HTTP/1.1 request doesn't).
/// A client that sends neither header (curl, a test, a native app's HTTP stack) isn't a
/// browser acting for a page. Without a cookie it has no session to ride on, so it passes.
/// With one it passes only when the session layer checked its CSRF token and the token
/// matched ([`TokenChecked`]): the token is what a page of this site holds, and no other
/// site can read it. Else it is refused. A sibling subdomain is another site here: it can
/// set cookies, but it shouldn't be able to post.
fn from_this_site(parts: &Parts) -> bool {
    if let Some(site) = parts.headers.get("sec-fetch-site") {
        return matches!(site.as_bytes(), b"same-origin" | b"none");
    }
    let Some(origin) = parts.headers.get(ORIGIN) else {
        return !parts.headers.contains_key(COOKIE)
            || parts.extensions.get::<TokenChecked>().is_some();
    };
    let Ok(origin) = origin.to_str() else {
        return false;
    };
    if !navree_http::csrf::origin_is_host(origin, &parts.headers, &parts.uri) {
        return false;
    }
    match (parts.uri.scheme_str(), origin.trim().split_once("://")) {
        (Some(own), Some((scheme, _))) => own.eq_ignore_ascii_case(scheme),
        _ => true,
    }
}

/// Whether the request's `Origin` is a front end the app trusts to write from
/// another site: `http.cors.allowed_origins`, the list the session layer also reads.
async fn from_a_trusted_front_end(parts: &Parts) -> bool {
    let Some(origin) = parts
        .headers
        .get(ORIGIN)
        .and_then(|origin| origin.to_str().ok())
    else {
        return false;
    };
    let origin = origin.trim().trim_end_matches('/');
    let Some(context) = parts.extensions.get::<AppContext>() else {
        return false;
    };
    let Some(options) = context.try_get::<HttpOptions>().await else {
        return false;
    };
    options
        .cors
        .allowed_origins
        .iter()
        .any(|allowed| allowed.trim().trim_end_matches('/') == origin)
}

/// Whether the request holds a urlencoded form.
fn is_form_body(parts: &Parts) -> bool {
    parts
        .headers
        .get(CONTENT_TYPE)
        .and_then(|kind| kind.to_str().ok())
        .and_then(|kind| kind.split(';').next())
        .is_some_and(|kind| {
            kind.trim()
                .eq_ignore_ascii_case("application/x-www-form-urlencoded")
        })
}

/// Why a request isn't a form submission at all, before its body is read.
pub(crate) async fn refusal(parts: &Parts) -> Option<StatusCode> {
    refusal_of(parts, false).await
}

/// [`refusal`], for a form that may also come as a multipart body: one with a file field.
async fn refusal_of(parts: &Parts, multipart: bool) -> Option<StatusCode> {
    if matches!(parts.method, Method::GET | Method::HEAD) {
        return Some(StatusCode::METHOD_NOT_ALLOWED);
    }
    if !from_this_site(parts) && !from_a_trusted_front_end(parts).await {
        return Some(StatusCode::FORBIDDEN);
    }
    if !is_form_body(parts) && !(multipart && is_multipart(parts)) {
        return Some(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
    None
}

/// A form submission, decoded and validated.
///
/// Unlike a validated JSON body, a failure isn't a JSON 400. From the runtime
/// it answers ops that show the errors under the inputs; with JavaScript off
/// it answers the form again, with what was typed and the errors.
///
/// It has its own answer to cross-site request forgery, with or without a session:
/// a body from another site is refused with 403 unless its `Origin` is in
/// `http.cors.allowed_origins`, a body from a request that sends neither `Sec-Fetch-Site`
/// nor `Origin` but carries a cookie with 403 too unless the session layer checked its
/// CSRF token and the token matched, a body that isn't a urlencoded form (or,
/// for a form with a file field, a multipart one) with 415, and a `GET` or `HEAD` with 405,
/// so no link or prefetch can fill one. Behind navree-session the token check also runs.
///
/// It checks a post as the API checks a body: the messages are the app's (its
/// `validation.messages`, and its translator, so a reader gets them in their language),
/// with the form's labels as the fields' names; and once the form's own rules pass, its
/// database rules ([`Form::database_rules`]: the type's `AsyncRules`, `unique` and
/// `exists`) run in the request's unit of work, a failed one answered as a field error
/// like any other. A rule that can't run (no unit of work, a database error) is the
/// app's error answer (a 500), not a field error.
///
/// ```ignore
/// async fn store(Submit(input): Submit<NewDeal>) -> Reply {
///     Reply::redirect("/deals").toast(ToastTone::Success, "Deal created")
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Submit<T>(pub T);

/// What a failed [`Submit`] answers. By itself it draws the form on a plain
/// page. Take `Result<Submit<T>, Rejected<T>>` and call
/// [`respond`](Self::respond) to draw it in your own page, with its choices
/// from the database.
pub struct Rejected<T> {
    values: Vec<(String, String)>,
    errors: FieldErrors,
    from_runtime: bool,
    action: String,
    refused: Option<StatusCode>,
    /// A database rule could not run: the error, answered as the app answers it.
    failed: Option<AppError>,
    options: BTreeMap<&'static str, Vec<(String, String)>>,
    rich: BTreeMap<&'static str, Vec<crate::select::Choice>>,
    /// The app's shell for the request, when the form is drawn on the page of its own.
    shell: Option<AppShell>,
    /// The reader's words, for the heading of the page of its own.
    reader: ReaderWords,
    /// Whether the page this refusal draws on its own is at a fresh page's address.
    fresh: bool,
    /// What goes before the form's ids, when it was drawn with [`FormView::id_prefix`].
    id_scope: Option<String>,
    marker: PhantomData<fn() -> T>,
}

/// Names only: what a form holds (a password, a token) stays out of logs.
impl<T> std::fmt::Debug for Rejected<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.values.iter().map(|(name, _)| name.as_str()).collect();
        f.debug_struct("Rejected")
            .field("fields", &names)
            .field("errors", &self.errors)
            .field("from_runtime", &self.from_runtime)
            .field("refused", &self.refused)
            .field("failed", &self.failed.is_some())
            .finish()
    }
}

impl<T: Form> Rejected<T> {
    /// A refusal of a form that decoded, for a reason found afterwards: a value that
    /// isn't among the options the caller may pick (see `Choice::all_among` and
    /// `OptionSource::all_pickable`), a name that is taken. It answers as a failed
    /// rule does: the runtime gets ops that show `errors` under the fields, and
    /// without JavaScript the form comes back with what was sent. Take the request's
    /// `Parts` beside `Submit` to give it, and finish with [`for_request`](Self::for_request)
    /// when it draws its own fallback page so the app's shell, language and fresh-page
    /// policy apply as they do for [`Submit`].
    ///
    /// ```ignore
    /// async fn store(parts: Parts, uow: Uow, Submit(deal): Submit<NewDeal>) -> Result<Response> {
    ///     if !PEOPLE.all_pickable(Person::query(), &deal.owner_id, &uow, OptionSource::as_int).await? {
    ///         let errors = FieldErrors::from([("owner_id".to_owned(), vec!["Choose from the list.".to_owned()])]);
    ///         return Ok(Rejected::after_decode(&deal, errors, &parts).for_request(&parts).await.into_response());
    ///     }
    ///     // ...
    /// }
    /// ```
    pub fn after_decode(value: &T, errors: FieldErrors, parts: &Parts) -> Self {
        let values: Vec<(String, String)> = value
            .values()
            .into_iter()
            .map(|(name, text)| (name.to_owned(), text))
            .collect();
        let hidden = hidden_values(T::FIELDS, &values);
        let errors = mask_errors(errors, &hidden);
        let from_runtime = crate::asked::who_asked(&parts.headers).is_runtime();
        let fresh = if !from_runtime {
            let route_path = parts
                .extensions
                .get::<Arc<navree_http::RouteMeta>>()
                .map(|route| route.full_path.as_str());
            parts
                .extensions
                .get::<Arc<crate::policy::FreshRoutes>>()
                .and_then(|routes| routes.is_known_fresh(route_path, parts.uri.path()))
                .unwrap_or(false)
        } else {
            false
        };
        Self {
            values: echo::<T>(values),
            errors,
            from_runtime,
            action: parts.uri.path_and_query().map_or_else(
                || parts.uri.path().to_owned(),
                |path| path.as_str().to_owned(),
            ),
            refused: None,
            failed: None,
            options: BTreeMap::new(),
            rich: BTreeMap::new(),
            shell: None,
            reader: ReaderWords::english(),
            fresh,
            id_scope: None,
            marker: PhantomData,
        }
    }

    /// Answers for a form drawn with [`FormView::id_prefix`]: the errors a runtime is sent name
    /// the form by its id with that prefix, so they show on the form that was posted, and the
    /// page a browser with no script is sent draws the form in that scope. Without it the form
    /// is named by its own id. A refusal that a handler never sees, from a `Submit<T>` taken
    /// alone, cannot know the prefix: take `Result<Submit<T>, Rejected<T>>`.
    ///
    /// ```
    /// # // In navree-ui's own examples the derive names the crate `crate`: these are its paths.
    /// # use navree_ui::{InputKind, form};
    /// use navree_ui::form::{FieldErrors, Rejected};
    /// use navree_ui::{Form, Validate, View};
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize, Validate, Form)]
    /// struct Entry {
    ///     #[validate(length(min = 1))]
    ///     party: String,
    /// }
    ///
    /// # fn main() {
    /// let entry = Entry { party: String::new() };
    /// let errors = FieldErrors::from([("party".to_owned(), vec!["Give a name.".to_owned()])]);
    /// let (parts, ()) = http::Request::builder()
    ///     .method("POST")
    ///     .uri("/entries")
    ///     .header("x-navree-ui", "1")
    ///     .body(())
    ///     .unwrap()
    ///     .into_parts();
    /// let response = Rejected::<Entry>::after_decode(&entry, errors, &parts)
    ///     .id_prefix("add")
    ///     .respond(|form| View::new("Entry").body(form));
    /// assert_eq!(response.status(), http::StatusCode::UNPROCESSABLE_ENTITY);
    /// # }
    /// ```
    pub fn id_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.id_scope = id_scope(&prefix.into());
        self
    }

    /// Draws the page this refusal falls back on the way the request's reader expects:
    /// in the app's shell (the `Shell` it registered, or its [`ErrorShell`](crate::ErrorShell),
    /// with the signed-in user's menu) and with the heading in the reader's language (the
    /// app's [`Localizer`](crate::localize::Localizer)). [`Submit`] does this for the form it
    /// refuses; call it on a refusal built with [`after_decode`](Self::after_decode). A
    /// refusal drawn with [`respond`](Self::respond) draws its own page and ignores both.
    ///
    /// ```ignore
    /// return Ok(Rejected::after_decode(&deal, errors, &parts).for_request(&parts).await.into_response());
    /// ```
    pub async fn for_request(mut self, parts: &Parts) -> Self {
        let ctx = parts.extensions.get::<AppContext>().cloned();
        self.reader = ReaderWords::of(ctx.as_ref()).await;
        self.shell = shell_of_request(parts).await;
        if !self.from_runtime
            && let Some(ctx) = ctx.as_ref()
            && let Some(routes) = parts.extensions.get::<Arc<crate::policy::FreshRoutes>>()
        {
            self.fresh = routes.check_parts(ctx, parts).await;
        }
        self
    }

    /// The errors by field.
    pub fn errors(&self) -> &FieldErrors {
        &self.errors
    }

    /// What was posted, as `(field, text)` in the order it was sent: the fields of the
    /// form and nothing else, so a `#[form(skip)]` field a client made up is not here,
    /// and never what a secret field holds: a password input (a `String` named `password`, or
    /// any field with `widget = password`), a field drawn by a control under such a name, or a
    /// field whose control says its value is a secret ([`FieldControl::secret`]). A form refused
    /// before it was read (a body from another site, one too large) has none.
    ///
    /// A handler reads it to look up what the person picked: a searched combobox posts
    /// only an id, and the form can show the id's label only when it is given one with
    /// [`options`](Self::options).
    pub fn values(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.values
            .iter()
            .filter(|(name, _)| T::FIELDS.iter().any(|field| field.name == name))
            .map(|(name, text)| (name.as_str(), text.as_str()))
    }

    /// The first text posted under `name`: `None` when the form has no such field or
    /// nothing was posted under it. An empty field was posted, so it is `Some("")`.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.values()
            .find(|(field, _)| *field == name)
            .map(|(_, text)| text)
    }

    /// Every text posted under `name`, in order: a field that is a list ([`Many`]) has
    /// several.
    pub fn values_of(&self, name: &str) -> Vec<&str> {
        self.values()
            .filter(|(field, _)| *field == name)
            .map(|(_, text)| text)
            .collect()
    }

    /// Gives the labels of the choices posted for a picker field, as
    /// [`FormView::options`] does for a form that is drawn the first time. Without it a
    /// searched combobox, which posts an id and has no list to look it up in, shows the
    /// id when the form comes back.
    ///
    /// Only give the label of something the caller may pick. A posted id is whatever a client
    /// chose to send, so look it up through the caller's own scoped query and never with an
    /// unscoped `find`: a refusal that names a person the caller may not see is a leak.
    /// `OptionSource::pickable` does that and gives [`choices`](Self::choices) what it
    /// needs.
    pub fn options(
        mut self,
        field: &'static str,
        options: impl IntoIterator<Item = (String, String)>,
    ) -> Self {
        self.options.insert(field, options.into_iter().collect());
        self
    }

    /// Gives the choices of a picker field with more than a label: see
    /// [`FormView::choices`]. This and [`options`](Self::options) are for the form that
    /// comes back with script off; the runtime keeps the page and shows only the errors.
    ///
    /// ```ignore
    /// Err(rejected) => {
    ///     // Only the people this caller may pick, from the query the search uses.
    ///     let owners = PEOPLE
    ///         .pickable(Person::query(), rejected.values_of("owner_id"), &uow, OptionSource::as_int, |record| {
    ///             let person = record.into_inner();
    ///             Choice::new(person.id.to_string(), person.name)
    ///         })
    ///         .await?;
    ///     Ok(rejected.choices("owner_id", owners).into_response())
    /// }
    /// ```
    pub fn choices(
        mut self,
        field: &'static str,
        choices: impl IntoIterator<Item = crate::select::Choice>,
    ) -> Self {
        self.rich.insert(field, choices.into_iter().collect());
        self
    }

    /// Ops for the runtime; with JavaScript off, what `page` makes of a form
    /// holding what was typed and the errors.
    pub fn respond<R: IntoResponse>(self, page: impl FnOnce(FormView<T>) -> R) -> Response {
        if let Some(error) = self.failed {
            return error.into_response();
        }
        if let Some(status) = self.refused {
            let mut response = status.into_response();
            if status == StatusCode::METHOD_NOT_ALLOWED {
                response
                    .headers_mut()
                    .insert(ALLOW, HeaderValue::from_static("POST"));
            }
            return response;
        }
        // A native client shows the messages at its own fields, as the runtime does.
        #[cfg(feature = "native-preview")]
        if let Some(response) = crate::native::swap::errors(T::ID, &self.errors) {
            return response;
        }
        if self.from_runtime {
            // The form that was posted is the one with the prefix its ids were drawn with.
            let ops = vec![Op::Errors {
                form: match &self.id_scope {
                    Some(prefix) => format!("{prefix}-{}", T::ID),
                    None => T::ID.to_owned(),
                },
                fields: self.errors,
            }];
            return (StatusCode::UNPROCESSABLE_ENTITY, Envelope::new(ops)).into_response();
        }
        let mut form = FormView::<T>::new()
            .words(&self.reader)
            .post(self.action)
            .with_values(self.values)
            .with_errors(self.errors);
        form.id_scope = self.id_scope;
        for (field, options) in self.options {
            form = form.options(field, options);
        }
        for (field, choices) in self.rich {
            form = form.choices(field, choices);
        }
        let mut response = page(form).into_response();
        *response.status_mut() = StatusCode::UNPROCESSABLE_ENTITY;
        response
    }
}

impl<T: Form> IntoResponse for Rejected<T> {
    /// The form on a page of its own: inside the app's shell when the request had one (see
    /// [`for_request`](Rejected::for_request)), else alone; the heading is in the reader's
    /// language.
    fn into_response(self) -> Response {
        let title = self.reader.check_form.clone();
        let shell = self.shell.clone();
        let fresh = self.fresh;
        self.respond(move |form| match shell {
            Some(shell) => {
                let page = shell.page(title).body(Node::from(form));
                let page = if fresh { page.fresh() } else { page };
                page.into_response()
            }
            None => {
                let view = View::new(title.clone()).body(el("main").slot("page").children((
                    el("h1").slot("page-title").child(title.to_string()),
                    Node::from(form),
                )));
                let view = if fresh { view.fresh() } else { view };
                view.into_response()
            }
        })
    }
}

/// The app's shell for the request of `parts`, drawn as an error page's is: the `Shell` the
/// app registered or the one its `ErrorShell` builds for the signed-in user. `None` for a
/// guest (whose page is not the app's), when the app has neither, or when the request did not
/// go through the HTTP pipeline.
async fn shell_of_request(parts: &Parts) -> Option<AppShell> {
    let mut context = parts
        .extensions
        .get::<std::sync::Arc<navree_http::ErrorContext>>()?
        .as_ref()
        .clone();
    context.user = Some(
        navree_http::CurrentPrincipal::from_parts(parts)
            .ok()?
            .0
            .user_id,
    );
    let shell = crate::pages::shell_of(&context).await?;
    Some(shell.for_request(parts.uri.path(), &parts.headers))
}

impl<T> FromRequest for Submit<T>
where
    T: Form + DeserializeOwned + Validate + Send + 'static,
{
    type Rejection = Rejected<T>;

    async fn from_request(request: Request) -> Result<Self, Self::Rejection> {
        let (parts, body): (Parts, _) = request.into_parts();
        let from_runtime = crate::asked::who_asked(&parts.headers).is_runtime();
        let action = parts.uri.path_and_query().map_or_else(
            || parts.uri.path().to_owned(),
            |path| path.as_str().to_owned(),
        );
        let refuse = |status: StatusCode, action: String| Rejected {
            values: Vec::new(),
            errors: FieldErrors::new(),
            from_runtime,
            action,
            refused: Some(status),
            failed: None,
            options: BTreeMap::new(),
            rich: BTreeMap::new(),
            shell: None,
            reader: ReaderWords::english(),
            fresh: false,
            id_scope: None,
            marker: PhantomData,
        };
        let files = has_files::<T>();
        if let Some(status) = refusal_of(&parts, files).await {
            return Err(refuse(status, action));
        }
        let ctx = parts.extensions.get::<AppContext>().cloned();
        // A form with a file field is a multipart form when no script sent its files first.
        let (values, stored) = if files && is_multipart(&parts) {
            let request = Request::from_parts(parts.clone(), body);
            match read_multipart::<T>(request, ctx.as_ref()).await {
                Ok(read) => read,
                Err(Ok(status)) => return Err(refuse(status, action)),
                Err(Err(error)) => {
                    let mut failed = refuse(StatusCode::INTERNAL_SERVER_ERROR, action);
                    failed.refused = None;
                    failed.failed = Some(error);
                    return Err(failed);
                }
            }
        } else {
            let limit = BodyLimit::of(&parts.extensions);
            let Ok(bytes) = read_body(body, limit).await else {
                return Err(refuse(StatusCode::PAYLOAD_TOO_LARGE, action));
            };
            let Some(values) = read_pairs::<T>(&bytes) else {
                return Err(refuse(StatusCode::PAYLOAD_TOO_LARGE, action));
            };
            (values, Posted::default())
        };
        // The app's messages and its translator, and the reader's words: the reader's language.
        let language = Language::of(ctx.as_ref()).await;
        // A file field's value is the path of its file, and a refused form shows its key.
        let (values, echoed, file_errors) = if files {
            let signer = match &ctx {
                Some(ctx) => ctx.try_get::<navree_http::UrlSigner>().await,
                None => None,
            };
            let owner = crate::upload::UploadOwner::of(&parts);
            let (values, echoed, errors) = file_values::<T>(
                values,
                stored,
                signer.as_deref(),
                owner.as_str(),
                ctx.as_ref(),
                &words::<T>(&language.messages),
            )
            .await;
            (values, Some(echoed), errors)
        } else {
            (values, None, FieldErrors::new())
        };
        let rejected =
            |values: Vec<(String, String)>, errors: FieldErrors, action: String| Rejected {
                values: echo::<T>(values),
                errors,
                from_runtime,
                action,
                refused: None,
                failed: None,
                options: BTreeMap::new(),
                rich: BTreeMap::new(),
                shell: None,
                reader: language.words.clone(),
                fresh: false,
                id_scope: None,
                marker: PhantomData,
            };
        let fresh_for_parts = || async {
            match (
                ctx.as_ref(),
                parts.extensions.get::<Arc<crate::policy::FreshRoutes>>(),
            ) {
                (Some(ctx), Some(routes)) => routes.check_parts(ctx, &parts).await,
                _ => false,
            }
        };
        let decoded = match decode_for::<T>(&values, &language) {
            Ok(value) if file_errors.is_empty() => Ok(value),
            Ok(_) => Err(file_errors),
            Err(mut errors) => {
                // What is wrong with a file is what its field says.
                errors.extend(file_errors);
                Err(errors)
            }
        };
        let value = match decoded {
            Ok(value) => value,
            Err(errors) => {
                let shown = echoed.unwrap_or(values);
                let mut refused = rejected(shown, errors, action);
                // Only a post that gets its page back needs the shell and fresh-route check.
                if !from_runtime {
                    refused.shell = shell_of_request(&parts).await;
                    refused.fresh = fresh_for_parts().await;
                }
                return Err(refused);
            }
        };
        // Then the database rules, as `ValidAsync` runs them for an API.
        let rules = Form::database_rules(&value);
        if rules.is_empty() {
            return Ok(Self(value));
        }
        match check_async_rules(&parts, rules).await {
            Ok(violations) if violations.is_empty() => Ok(Self(value)),
            Ok(violations) => {
                let errors = rule_errors::<T>(&violations, &words::<T>(&language.messages));
                let mut secret_pairs = values.clone();
                for (name, text) in value.values() {
                    secret_pairs.push((name.to_owned(), text));
                }
                let hidden = hidden_values(T::FIELDS, &secret_pairs);
                let errors = mask_errors(errors, &hidden);
                let mut refused = rejected(echoed.unwrap_or(values), errors, action);
                if !from_runtime {
                    refused.shell = shell_of_request(&parts).await;
                    refused.fresh = fresh_for_parts().await;
                }
                Err(refused)
            }
            Err(error) => {
                let mut failed = rejected(Vec::new(), FieldErrors::new(), action);
                failed.failed = Some(error);
                Err(failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The head of a `POST` to `uri` with `headers`.
    fn request_head(uri: &str, headers: &[(&str, &str)]) -> Parts {
        let mut request = http::Request::builder().method(Method::POST).uri(uri);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        request.body(()).unwrap().into_parts().0
    }

    /// `head` as the session layer leaves it when the request's token matched.
    fn token_checked(mut head: Parts) -> Parts {
        head.extensions.insert(TokenChecked);
        head
    }

    #[test]
    fn a_request_with_neither_origin_header_and_a_cookie_passes_only_with_a_checked_token() {
        assert!(from_this_site(&request_head("/store", &[])));
        assert!(from_this_site(&token_checked(request_head("/store", &[]))));
        let with_cookie = || request_head("/store", &[("cookie", "sid=abc")]);
        assert!(!from_this_site(&with_cookie()));
        assert!(from_this_site(&token_checked(with_cookie())));
        // The browser's own word comes first, with or without a cookie or a checked token.
        for site in ["same-origin", "none"] {
            let head = request_head("/store", &[("cookie", "sid=abc"), ("sec-fetch-site", site)]);
            assert!(from_this_site(&head), "{site}");
        }
        for site in ["same-site", "cross-site"] {
            let head = request_head("/store", &[("sec-fetch-site", site)]);
            assert!(!from_this_site(&head), "{site}");
            let head = request_head("/store", &[("cookie", "sid=abc"), ("sec-fetch-site", site)]);
            assert!(!from_this_site(&token_checked(head)), "{site}");
        }
        // An `Origin` of another site is refused with a checked token too.
        let elsewhere = [
            ("cookie", "sid=abc"),
            ("host", "app.example"),
            ("origin", "https://evil.example"),
        ];
        let head = token_checked(request_head("/store", &elsewhere));
        assert!(!from_this_site(&head));
    }

    #[test]
    fn an_origin_names_this_host_and_the_scheme_the_request_carries() {
        let host = ("host", "app.example");
        // An HTTP/1.1 request carries no scheme, so the host is what is compared.
        for origin in ["https://app.example", "http://app.example"] {
            assert!(from_this_site(&request_head(
                "/s",
                &[host, ("origin", origin)]
            )));
        }
        for origin in [
            "https://evil.example",
            "https://app.example.evil.example",
            "https://app.example:8443",
            "null",
            "app.example",
        ] {
            assert!(
                !from_this_site(&request_head("/s", &[host, ("origin", origin)])),
                "{origin}"
            );
        }
        // An HTTP/2 request carries its scheme, and the page's origin is on the same one.
        let over_https = "https://app.example/s";
        assert!(from_this_site(&request_head(
            over_https,
            &[("origin", "https://app.example")]
        )));
        assert!(!from_this_site(&request_head(
            over_https,
            &[("origin", "http://app.example")]
        )));
        let over_http = "http://app.example/s";
        assert!(from_this_site(&request_head(
            over_http,
            &[("origin", "http://app.example")]
        )));
        assert!(!from_this_site(&request_head(
            over_http,
            &[("origin", "https://app.example")]
        )));
    }

    /// A form with no fields of its own.
    struct Search;

    impl Form for Search {
        const ID: &'static str = "search";
        const FIELDS: &'static [FormField] = &[];
        const RULES: &'static [FieldRules] = &[];

        fn values(&self) -> Vec<(&'static str, String)> {
            Vec::new()
        }
    }

    #[test]
    fn a_form_that_gets_never_carries_the_token() {
        let token = "Agra4Pune7Kota2Surat9Patna1Ranchi8Mysore";
        let posts = crate::render(&FormView::<Search>::new().csrf(token).into());
        assert!(posts.contains(r#"name="_csrf""#), "{posts}");
        let mut gets = FormView::<Search>::new().csrf(token);
        gets.method = "get";
        let gets = crate::render(&gets.into());
        assert!(gets.contains(r#"method="get""#), "{gets}");
        assert!(!gets.contains("_csrf"), "{gets}");
    }

    #[test]
    fn money_reads_and_writes() {
        assert_eq!(Money::parse("12,500.50"), Some(Money(1_250_050)));
        assert_eq!(Money::parse("12500"), Some(Money(1_250_000)));
        assert_eq!(Money::parse("-3.5"), Some(Money(-350)));
        assert_eq!(Money::parse(".5"), Some(Money(50)));
        for bad in [
            "",
            ".",
            "1.234",
            "abc",
            "1e5",
            "--1",
            "99999999999999999999",
        ] {
            assert_eq!(Money::parse(bad), None, "{bad}");
        }
        assert_eq!(Money(1_250_050).display(), "12,500.50");
        assert_eq!(Money(-350).display(), "-3.50");
        assert_eq!(Money(5).display(), "0.05");
        assert_eq!(Money(100_000_000).display(), "1,000,000.00");
        // Lakhs and crores.
        assert_eq!(
            Money(123_456_750).display_grouped(Grouping::Indian),
            "12,34,567.50"
        );
        assert_eq!(
            Money(10_000_000).display_grouped(Grouping::Indian),
            "1,00,000.00"
        );
        assert_eq!(
            Money(1_000_000_000).display_grouped(Grouping::Indian),
            "1,00,00,000.00"
        );
        assert_eq!(Money(99_900).display_grouped(Grouping::Indian), "999.00");
        assert_eq!(Money(100_000).display_grouped(Grouping::Indian), "1,000.00");
        assert_eq!(
            Money(-123_456_750).display_grouped(Grouping::Indian),
            "-12,34,567.50"
        );
        assert_eq!(Money(5).display_grouped(Grouping::Indian), "0.05");
        assert_eq!(
            Money(123_456_750).display_grouped(Grouping::None),
            "1234567.50"
        );
        for money in [
            Money(0),
            Money(99_900),
            Money(123_456_750),
            Money(-1_000_000_000),
        ] {
            assert_eq!(
                Money::parse(&money.display_grouped(Grouping::Indian)),
                Some(money)
            );
            assert_eq!(
                Money::parse(&money.display_grouped(Grouping::Thousands)),
                Some(money)
            );
        }
        assert_eq!(
            Money::parse(&Money(i64::MAX).display()),
            Some(Money(i64::MAX))
        );
    }

    #[test]
    fn a_list_field_reads_back_what_it_serialized_and_what_a_form_holds() {
        let tags: Many<String> = vec!["a".to_owned(), "b c".to_owned()].into();
        let json = serde_json::to_string(&tags).unwrap();
        assert_eq!(json, r#"["a","b c"]"#);
        let back: Many<String> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, tags, "a list reads back");
        let empty: Many<String> = serde_json::from_str("[]").unwrap();
        assert!(empty.is_empty());
        // A form's own text: the values joined by the separator.
        let joined: Many<String> = serde_json::from_str(r#""a\u001fb""#).unwrap();
        assert_eq!(joined.0, ["a", "b"]);
        assert!(serde_json::from_str::<Many<String>>("12").is_err());
        let too_many = format!("[{}]", vec!["\"x\""; MAX_MANY + 1].join(","));
        assert!(serde_json::from_str::<Many<String>>(&too_many).is_err());
    }

    #[test]
    fn encoding_keeps_everything_a_decoder_reads_back() {
        let encoded = encode(&[("a b", "x&y=z/é+")]);
        let pairs: Vec<_> = urlencoded::parse(encoded.as_bytes()).collect();
        assert_eq!(pairs[0].0, "a b");
        assert_eq!(pairs[0].1, "x&y=z/é+");
    }
}
