//! `#[derive(Form)]` and `#[derive(Options)]`.

use heck::ToKebabCase;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::ext::IdentExt;
use syn::{Data, DeriveInput, Fields, Ident, LitInt, LitStr};

use crate::shared::{
    apply_case, doc_line, is_utc_instant, many_inner, named_fields, option_inner, serde_rename,
    serde_rename_all, type_name, ui_path, words,
};

/// What `#[form(...)]` says about a field.
#[derive(Default)]
struct FieldHints {
    label: Option<LitStr>,
    placeholder: Option<LitStr>,
    help: Option<LitStr>,
    prompt: Option<LitStr>,
    error: Option<LitStr>,
    addon: Option<LitStr>,
    rows: Option<LitInt>,
    max: Option<LitInt>,
    widget: Option<Ident>,
    /// The control that draws the field and checks its value: a path to a `static`.
    control: Option<syn::Path>,
    /// Where the `control` key was written, for the error when `widget` is given too.
    control_at: Option<proc_macro2::Span>,
    date_rules: Option<syn::Path>,
    time_rules: Option<syn::Path>,
    slider: Option<syn::Path>,
    autofocus: bool,
    wide: bool,
    span: Option<u8>,
    search: Option<LitStr>,
    mono: bool,
    /// A number drawn as a stepper.
    stepper: bool,
    /// Typing may run past the length rule's most: the field has no `maxlength`.
    type_past_max: bool,
    size: Option<Ident>,
    skip: bool,
    /// The heading of the section this field starts, and its line of help.
    section: Option<LitStr>,
    section_help: Option<LitStr>,
}

fn hints(attrs: &[syn::Attribute]) -> syn::Result<FieldHints> {
    let mut out = FieldHints::default();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("form")) {
        attr.parse_nested_meta(|meta| {
            let key = meta.path.get_ident().map(ToString::to_string).unwrap_or_default();
            match key.as_str() {
                "label" => out.label = Some(meta.value()?.parse()?),
                "placeholder" => out.placeholder = Some(meta.value()?.parse()?),
                "help" => out.help = Some(meta.value()?.parse()?),
                "prompt" => out.prompt = Some(meta.value()?.parse()?),
                "error" => out.error = Some(meta.value()?.parse()?),
                "addon" => out.addon = Some(meta.value()?.parse()?),
                "rows" => out.rows = Some(meta.value()?.parse()?),
                "max" => out.max = Some(meta.value()?.parse()?),
                "widget" => out.widget = Some(meta.value()?.parse()?),
                "control" => {
                    out.control = Some(meta.value()?.parse()?);
                    out.control_at = meta.path.get_ident().map(Ident::span);
                }
                "date_rules" => out.date_rules = Some(meta.value()?.parse()?),
                "time_rules" => out.time_rules = Some(meta.value()?.parse()?),
                "slider" => out.slider = Some(meta.value()?.parse()?),
                "autofocus" => out.autofocus = true,
                "wide" => out.wide = true,
                "span" => {
                    let lit: syn::LitInt = meta.value()?.parse()?;
                    let cols: u8 = lit.base10_parse()?;
                    if !matches!(cols, 2 | 3 | 4 | 6 | 8 | 9 | 12) {
                        return Err(syn::Error::new_spanned(
                            lit,
                            "`span` must be one of 2, 3, 4, 6, 8, 9 or 12",
                        ));
                    }
                    out.span = Some(cols);
                }
                "search" => out.search = Some(meta.value()?.parse()?),
                "mono" => out.mono = true,
                "stepper" => out.stepper = true,
                "type_past_max" => out.type_past_max = true,
                "size" => out.size = Some(meta.value()?.parse()?),
                "skip" => out.skip = true,
                "section" => out.section = Some(meta.value()?.parse()?),
                "section_help" => out.section_help = Some(meta.value()?.parse()?),
                _ => {
                    return Err(meta.error(format!(
                        "unknown `form` option `{key}`: expected label, placeholder, help, prompt, error, addon, rows, max, widget, control, date_rules, time_rules, slider, autofocus, wide, span, search, mono, stepper, type_past_max, size, section, section_help or skip"
                    )));
                }
            }
            Ok(())
        })?;
    }
    Ok(out)
}

/// The widget a field's hint names.
fn named_widget(ui: &TokenStream, widget: &Ident, rows: u32) -> syn::Result<TokenStream> {
    let input = |kind: &str| {
        let kind = Ident::new(kind, widget.span());
        quote!(#ui::form::Widget::Input(#ui::InputKind::#kind))
    };
    Ok(match widget.unraw().to_string().as_str() {
        "text" => input("Text"),
        "email" => input("Email"),
        "url" => input("Url"),
        "tel" => input("Tel"),
        "password" => input("Password"),
        "search" => input("Search"),
        "number" => input("Number"),
        "date" => input("Date"),
        "time" => input("Time"),
        "datetime" => input("DateTime"),
        "date_picker" | "datepicker" => quote!(#ui::form::Widget::DatePicker),
        "time_picker" | "timepicker" => quote!(#ui::form::Widget::TimePicker),
        "datetime_picker" | "date_time_picker" | "datetimepicker" => {
            quote!(#ui::form::Widget::DateTimePicker)
        }
        "hidden" => input("Hidden"),
        "textarea" => quote!(#ui::form::Widget::Textarea { rows: #rows }),
        "select" => quote!(#ui::form::Widget::Select),
        "listbox" => quote!(#ui::form::Widget::Listbox),
        "combobox" => quote!(#ui::form::Widget::Combobox),
        "multiselect" => quote!(#ui::form::Widget::Multi),
        "radio" => quote!(#ui::form::Widget::Radio),
        "option_cards" => quote!(#ui::form::Widget::OptionCards),
        "option_rows" => quote!(#ui::form::Widget::OptionRows),
        "segmented" => quote!(#ui::form::Widget::Segmented),
        "chips" => quote!(#ui::form::Widget::Chips),
        "checkbox" => quote!(#ui::form::Widget::Checkbox),
        "switch" => quote!(#ui::form::Widget::Switch),
        "money" => quote!(#ui::form::Widget::Money),
        "phone" => quote!(#ui::form::Widget::Phone),
        "slider" => quote!(#ui::form::Widget::Slider),
        "file" | "upload" => quote!(#ui::form::Widget::File),
        other => {
            return Err(syn::Error::new(
                widget.span(),
                format!(
                    "unknown widget `{other}`: expected text, email, url, tel, password, search, number, date, time, datetime, date_picker, time_picker, datetime_picker, hidden, textarea, select, listbox, combobox, multiselect, radio, option_cards, option_rows, segmented, chips, checkbox, switch, money, phone, slider or file"
                ),
            ));
        }
    })
}

/// Whether a field's posted name says it holds a password: `password`, `new_password`,
/// `current_password`, `password_confirmation`, `newPassword`. A name that only starts with
/// the word (`password_hint`) is not one.
fn is_secret_name(name: &str) -> bool {
    let plain: String = name
        .chars()
        .filter(|c| !matches!(c, '_' | '-'))
        .map(|c| c.to_ascii_lowercase())
        .collect();
    ["password", "passwordconfirmation", "passwordconfirm"]
        .iter()
        .any(|ending| plain.ends_with(ending))
}

/// The widget a field's type implies; `None` means an enum with `Options`.
fn inferred_widget(ui: &TokenStream, name: Option<&str>) -> Option<TokenStream> {
    let input = |kind: &str| {
        let kind = Ident::new(kind, proc_macro2::Span::call_site());
        quote!(#ui::form::Widget::Input(#ui::InputKind::#kind))
    };
    Some(match name? {
        "String" | "str" | "Uuid" => input("Text"),
        "bool" => quote!(#ui::form::Widget::Checkbox),
        "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" | "f32"
        | "f64" | "Decimal" => input("Number"),
        "Date" => input("Date"),
        "Time" => input("Time"),
        "DateTime" | "Timestamp" => input("DateTime"),
        "Money" => quote!(#ui::form::Widget::Money),
        "Phone" | "PhoneNumber" => quote!(#ui::form::Widget::Phone),
        _ => return None,
    })
}

/// The `Size` a `size = ...` names.
fn named_size(ui: &TokenStream, size: &Ident) -> syn::Result<TokenStream> {
    let step = match size.unraw().to_string().as_str() {
        "xs" => "Xs",
        "sm" => "Sm",
        "md" => "Md",
        "lg" => "Lg",
        other => {
            return Err(syn::Error::new(
                size.span(),
                format!("unknown size `{other}`: expected xs, sm, md or lg"),
            ));
        }
    };
    let step = Ident::new(step, size.span());
    Ok(quote!(#ui::Size::#step))
}

/// What a field says about starting a section: the call that does, or an error for a line of
/// help with no heading to go under.
fn section_call(hint: &FieldHints) -> syn::Result<Option<TokenStream>> {
    match (&hint.section, &hint.section_help) {
        (Some(heading), help) => {
            let help = opt(help.clone());
            Ok(Some(quote!(.section(#heading, #help))))
        }
        (None, Some(help)) => Err(syn::Error::new_spanned(
            help,
            "`section_help` is the line under a section's heading: give the field `section = \"..\"` too",
        )),
        (None, None) => Ok(None),
    }
}

/// Whether a field is a number: the widget it names, or the one its type implies.
fn is_number(widget: Option<&Ident>, element: Option<&str>, many: bool) -> bool {
    match widget.map(|widget| widget.unraw().to_string()) {
        Some(widget) => widget == "number",
        None => {
            !many
                && matches!(
                    element,
                    Some(
                        "i8" | "i16"
                            | "i32"
                            | "i64"
                            | "isize"
                            | "u8"
                            | "u16"
                            | "u32"
                            | "u64"
                            | "usize"
                            | "f32"
                            | "f64"
                            | "Decimal"
                    )
                )
        }
    }
}

/// Whether a field is typed into, so its text can be drawn in the mono face: the widget it
/// names, or the one its type implies.
/// Whether a field is text a person types, with a length a browser can hold it to: a text
/// field, a textarea, or a `String` left to its default widget.
fn typed_text(widget: Option<&Ident>, element: Option<&str>, many: bool) -> bool {
    match widget.map(|widget| widget.unraw().to_string()) {
        Some(widget) => matches!(
            widget.as_str(),
            "text" | "email" | "url" | "tel" | "password" | "search" | "textarea"
        ),
        None => !many && matches!(element, Some("String" | "str")),
    }
}

fn typed_into(widget: Option<&Ident>, element: Option<&str>, many: bool) -> bool {
    match widget.map(|widget| widget.unraw().to_string()) {
        Some(widget) => matches!(
            widget.as_str(),
            "text"
                | "email"
                | "url"
                | "tel"
                | "password"
                | "search"
                | "number"
                | "date"
                | "time"
                | "datetime"
                | "money"
        ),
        None => {
            !many
                && matches!(
                    element,
                    Some(
                        "String"
                            | "str"
                            | "Uuid"
                            | "i8"
                            | "i16"
                            | "i32"
                            | "i64"
                            | "isize"
                            | "u8"
                            | "u16"
                            | "u32"
                            | "u64"
                            | "usize"
                            | "f32"
                            | "f64"
                            | "Decimal"
                            | "Date"
                            | "Time"
                            | "DateTime"
                            | "Timestamp"
                            | "Money"
                    )
                )
        }
    }
}

fn opt(value: Option<impl ToTokens>) -> TokenStream {
    match value {
        Some(value) => quote!(::core::option::Option::Some(#value)),
        None => quote!(::core::option::Option::None),
    }
}

pub(crate) fn form(input: DeriveInput) -> syn::Result<TokenStream> {
    let ui = ui_path(input.ident.span())?;
    let fields = named_fields(&input, "Form")?;
    let case = serde_rename_all(&input.attrs);
    let mut id = input.ident.to_string().to_kebab_case();
    // The size every field takes unless it says its own.
    let mut form_size: Option<Ident> = None;
    for attr in input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("form"))
    {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("id") {
                id = meta.value()?.parse::<LitStr>()?.value();
                Ok(())
            } else if meta.path.is_ident("size") {
                form_size = Some(meta.value()?.parse()?);
                Ok(())
            } else {
                Err(meta.error(
                    "unknown `form` option on a type: expected `id = \"...\"` or `size = lg`",
                ))
            }
        })?;
    }
    let form_size = form_size
        .as_ref()
        .map(|size| named_size(&ui, size))
        .transpose()?;
    let mut specs = Vec::new();
    let mut values = Vec::new();
    for field in &fields.named {
        let hint = hints(&field.attrs)?;
        if hint.skip {
            continue;
        }
        let Some(ident) = &field.ident else { continue };
        // A field is drawn by the toolkit's widget or by a control, not both.
        if hint.control.is_some() && hint.widget.is_some() {
            return Err(syn::Error::new(
                hint.control_at.unwrap_or_else(proc_macro2::Span::call_site),
                "#[form(control = ..)] and #[form(widget = ..)] on one field: a field is drawn one way; keep one",
            ));
        }
        let rust_name = ident.unraw().to_string();
        let name =
            serde_rename(&field.attrs).unwrap_or_else(|| apply_case(&rust_name, case.as_deref()));
        let label = hint
            .label
            .as_ref()
            .map(LitStr::value)
            .or_else(|| doc_line(&field.attrs))
            .unwrap_or_else(|| words(&rust_name));
        let optional = option_inner(&field.ty).is_some();
        let inner = option_inner(&field.ty).unwrap_or(&field.ty);
        let rows: u32 = match &hint.rows {
            Some(rows) => rows.base10_parse()?,
            None => 3,
        };
        // A `Many<T>` is a multi-select; its options come from the element's type.
        let many = many_inner(inner);
        // A control posts one value and its check holds that value: a list field reads several.
        if hint.control.is_some() && many.is_some() {
            return Err(syn::Error::new(
                hint.control_at.unwrap_or_else(proc_macro2::Span::call_site),
                "#[form(control = ..)] on a Many<..> field: a control posts one value, and its check holds that value only; keep control for a field of one value",
            ));
        }
        let element = many.unwrap_or(inner);
        let element_name = type_name(element);
        // A text field that holds a secret is drawn as a password input, which a refused form
        // never writes back: named `password`, or ending in it (`new_password`).
        let secret = matches!(element_name.as_deref(), Some("String" | "str"))
            && hint.widget.is_none()
            && hint.control.is_none()
            && is_secret_name(&name);
        let inferred = if secret {
            Some(quote!(#ui::form::Widget::Input(#ui::InputKind::Password)))
        } else {
            inferred_widget(&ui, element_name.as_deref())
        };
        // A field a control draws keeps what its name says, whatever its type: under a password's
        // name it is a secret, which a refused form never shows again and a wizard never keeps.
        let secret_control = hint.control.is_some() && is_secret_name(&name);
        // A date and time read as UTC, and a number that is read exactly: what the widget
        // alone can't say, and the form needs to read the field.
        let instant = is_utc_instant(element);
        let decimal = matches!(element_name.as_deref(), Some("Decimal"));
        let phone_type = matches!(type_name(inner).as_deref(), Some("Phone" | "PhoneNumber"));
        let widget = match (&hint.widget, &hint.control) {
            // A control draws the field and checks what it posts; the type is read from the text.
            (_, Some(control)) => {
                quote!(#ui::form::Widget::Control(#ui::form::Control::new(&#control)))
            }
            // A phone input on text keeps the number as E.164 text.
            (Some(widget), None) if widget == "phone" && !phone_type => {
                quote!(#ui::form::Widget::PhoneText)
            }
            // Chips for a list field are many chips that are on and off independently.
            (Some(widget), None) if widget == "chips" && many.is_some() => {
                quote!(#ui::form::Widget::MultiChips)
            }
            (Some(widget), None) => named_widget(&ui, widget, rows)?,
            (None, None) if many.is_some() => quote!(#ui::form::Widget::Multi),
            (None, None) => inferred
                .clone()
                .unwrap_or_else(|| quote!(#ui::form::Widget::Select)),
        };
        // A control has no `Options` lookup: the field's type need not have any.
        let options = if inferred.is_none()
            && hint.control.is_none()
            && hint.widget.as_ref().is_none_or(|w| {
                matches!(
                    w.to_string().as_str(),
                    "select"
                        | "radio"
                        | "listbox"
                        | "combobox"
                        | "multiselect"
                        | "option_cards"
                        | "option_rows"
                        | "segmented"
                        | "chips"
                )
            }) {
            quote!(<#element as #ui::form::Options>::OPTIONS)
        } else {
            quote!(&[])
        };
        // What each card says beyond its title, for the widgets that draw cards.
        let cards = if inferred.is_none()
            && hint.control.is_none()
            && hint
                .widget
                .as_ref()
                .is_some_and(|w| matches!(w.to_string().as_str(), "option_cards" | "option_rows"))
        {
            quote!(<#element as #ui::form::Options>::CARDS)
        } else {
            quote!(&[])
        };
        let section = section_call(&hint)?;
        let (placeholder, help, prompt, error, addon) = (
            opt(hint.placeholder),
            opt(hint.help),
            opt(hint.prompt),
            opt(hint.error),
            opt(hint.addon),
        );
        let (autofocus, wide) = (hint.autofocus, hint.wide);
        if hint.wide && hint.span.is_some() {
            return Err(syn::Error::new_spanned(
                ident,
                "`wide` and `span` cannot be combined on the same field (use `span = 12` or `wide`)",
            ));
        }
        let span = hint
            .span
            .map(|cols| quote!(.span(::core::option::Option::Some(#cols))));
        let search = hint
            .search
            .as_ref()
            .map(|url| quote!(.search(::core::option::Option::Some(#url))));
        // A control draws the field itself, so the mono face is the control's to choose.
        if hint.mono
            && (hint.control.is_some()
                || !typed_into(
                    hint.widget.as_ref(),
                    element_name.as_deref(),
                    many.is_some(),
                ))
        {
            return Err(syn::Error::new_spanned(
                ident,
                "`mono` is for a field typed into: text, a number, an amount, a date or a time",
            ));
        }
        // Only what a field says beyond the defaults is written, so a form that says none of it
        // builds its fields as before.
        let mono = hint.mono.then(|| quote!(.mono(true)));
        if hint.stepper
            && !is_number(
                hint.widget.as_ref(),
                element_name.as_deref(),
                many.is_some(),
            )
        {
            return Err(syn::Error::new_spanned(
                ident,
                "`stepper` is for a number: an integer, a float or a `Decimal`",
            ));
        }
        let stepper = hint.stepper.then(|| quote!(.stepper(true)));
        // Only text a person types has a `maxlength` to leave off.
        if hint.type_past_max
            && (hint.control.is_some()
                || !typed_text(
                    hint.widget.as_ref(),
                    element_name.as_deref(),
                    many.is_some(),
                ))
        {
            return Err(syn::Error::new_spanned(
                ident,
                "`type_past_max` is for text typed into: a text field or a textarea",
            ));
        }
        let type_past_max = hint.type_past_max.then(|| quote!(.type_past_max(true)));
        let size = match &hint.size {
            Some(size) => Some(named_size(&ui, size)?),
            None => form_size.clone(),
        }
        .map(|size| quote!(.size(#size)));
        let max = opt(hint.max);
        let rules_of = |path: &Option<syn::Path>, kind: &str| match path {
            Some(path) => {
                let kind = Ident::new(kind, proc_macro2::Span::call_site());
                quote!(::core::option::Option::Some(#path as fn() -> #ui::dates::#kind))
            }
            None => quote!(::core::option::Option::None),
        };
        let date_rules = rules_of(&hint.date_rules, "DateRules");
        let time_rules = rules_of(&hint.time_rules, "TimeRules");
        let slider = match &hint.slider {
            Some(path) => {
                quote!(::core::option::Option::Some(#path as fn() -> #ui::flow::SliderSpec))
            }
            None => quote!(::core::option::Option::None),
        };
        // `FormField` is non-exhaustive, so it is built with its constructor.
        specs.push(quote! {
            #ui::form::FormField::new(#name, #label, #widget)
                .optional(#optional)
                .placeholder(#placeholder)
                .help(#help)
                .prompt(#prompt)
                .error(#error)
                .addon(#addon)
                .autofocus(#autofocus)
                .wide(#wide)
                #span
                #search
                .options(#options)
                .cards(#cards)
                .max(#max)
                .instant(#instant)
                .decimal(#decimal)
                .date_rules(#date_rules)
                .time_rules(#time_rules)
                .slider(#slider)
                .secret(#secret_control)
                #mono
                #size
                #stepper
                #type_past_max
                #section,
        });
        values.push(quote! {
            for value in #ui::form::FieldValue::field_values(&self.#ident) {
                out.push((#name, value));
            }
        });
    }
    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    // The type's `AsyncRules`, if it has them: the probe takes the type's rules when it
    // implements the trait, and none otherwise. A generic type can't be asked, so it
    // keeps the trait's default (none).
    let database_rules = input.generics.params.is_empty().then(|| {
        quote! {
            fn database_rules(&self) -> ::std::vec::Vec<#ui::form::__rules::AsyncRule> {
                #[allow(unused_imports)]
                use #ui::form::__rules::{NoRules as _, ViaRules as _};
                (&#ui::form::__rules::Probe(self)).navree_database_rules()
            }
        }
    });
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #ui::form::Form for #ident #ty_generics #where_clause {
            const ID: &'static str = #id;
            const FIELDS: &'static [#ui::form::FormField] = &[#(#specs)*];
            const RULES: &'static [#ui::form::FieldRules] = <Self as #ui::form::RuleTable>::FIELDS;

            fn values(&self) -> ::std::vec::Vec<(&'static str, ::std::string::String)> {
                let mut out = ::std::vec::Vec::new();
                #(#values)*
                out
            }

            #database_rules
        }
    })
}

pub(crate) fn options(input: DeriveInput) -> syn::Result<TokenStream> {
    let ui = ui_path(input.ident.span())?;
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`#[derive(Options)]` works on enums of unit variants",
        ));
    };
    let case = serde_rename_all(&input.attrs);
    let mut pairs = Vec::new();
    let mut cards = Vec::new();
    let mut arms = Vec::new();
    for variant in &data.variants {
        if !matches!(variant.fields, Fields::Unit) {
            return Err(syn::Error::new_spanned(
                variant,
                "`#[derive(Options)]` works on unit variants",
            ));
        }
        let mut label = None;
        let (mut description, mut badge, mut amount, mut unit) = (None, None, None, None);
        let mut icon: Option<syn::Expr> = None;
        for attr in variant
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("option"))
        {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("label") {
                    label = Some(meta.value()?.parse::<LitStr>()?.value());
                    Ok(())
                } else if meta.path.is_ident("description") {
                    description = Some(meta.value()?.parse::<LitStr>()?);
                    Ok(())
                } else if meta.path.is_ident("badge") {
                    badge = Some(meta.value()?.parse::<LitStr>()?);
                    Ok(())
                } else if meta.path.is_ident("amount") {
                    amount = Some(meta.value()?.parse::<LitStr>()?);
                    Ok(())
                } else if meta.path.is_ident("unit") {
                    unit = Some(meta.value()?.parse::<LitStr>()?);
                    Ok(())
                } else if meta.path.is_ident("icon") {
                    icon = Some(meta.value()?.parse::<syn::Expr>()?);
                    Ok(())
                } else {
                    Err(meta.error(
                        "unknown `option` option: expected label, description, badge, amount, unit or icon",
                    ))
                }
            })?;
        }
        let name = variant.ident.to_string();
        let value =
            serde_rename(&variant.attrs).unwrap_or_else(|| apply_case(&name, case.as_deref()));
        let label = label
            .or_else(|| doc_line(&variant.attrs))
            .unwrap_or_else(|| words(&name));
        let variant_ident = &variant.ident;
        pairs.push(quote!((#value, #label),));
        let (description, badge, amount, unit) =
            (opt(description), opt(badge), opt(amount), opt(unit));
        let icon = opt(icon);
        cards.push(quote! {
            #ui::form::OptionCardSpec::new(#value)
                .description(#description)
                .badge(#badge)
                .amount(#amount, #unit)
                .icon(#icon),
        });
        arms.push(quote!(Self::#variant_ident => #value,));
    }
    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #ui::form::Options for #ident #ty_generics #where_clause {
            const OPTIONS: &'static [(&'static str, &'static str)] = &[#(#pairs)*];
            const CARDS: &'static [#ui::form::OptionCardSpec] = &[#(#cards)*];

            fn option_value(&self) -> &'static str {
                match self { #(#arms)* }
            }
        }

        #[automatically_derived]
        impl #impl_generics #ui::form::FieldValue for #ident #ty_generics #where_clause {
            fn field_value(&self) -> ::core::option::Option<::std::string::String> {
                ::core::option::Option::Some(::std::string::ToString::to_string(#ui::form::Options::option_value(self)))
            }
        }

        #[automatically_derived]
        impl #impl_generics #ui::table::CellValue for #ident #ty_generics #where_clause {
            fn write_cell(&self, out: &mut #ui::table::CellWriter<'_>) {
                out.plain(#ui::table::option_label(<Self as #ui::form::Options>::OPTIONS, #ui::form::Options::option_value(self)));
            }

            fn write_text(&self, out: &mut ::std::string::String) {
                out.push_str(#ui::table::option_label(<Self as #ui::form::Options>::OPTIONS, #ui::form::Options::option_value(self)));
            }
        }

        #[automatically_derived]
        impl #impl_generics #ui::table::ColumnValue for #ident #ty_generics #where_clause {
            const KIND: #ui::table::ValueKind = #ui::table::ValueKind::Text;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{is_secret_name, named_size, typed_into};
    use syn::Ident;

    fn ident(name: &str) -> Ident {
        Ident::new(name, proc_macro2::Span::call_site())
    }

    #[test]
    fn mono_is_for_a_field_typed_into() {
        for (widget, element, many) in [
            (None, Some("String"), false),
            (None, Some("Money"), false),
            (None, Some("i64"), false),
            (Some("email"), Some("String"), false),
            (Some("text"), Some("Uuid"), false),
            (Some("number"), Some("Decimal"), false),
            (None, Some("Date"), false),
            (None, Some("Timestamp"), false),
        ] {
            let widget = widget.map(ident);
            assert!(
                typed_into(widget.as_ref(), element, many),
                "{widget:?} {element:?}"
            );
        }
        for (widget, element, many) in [
            (None, Some("bool"), false),
            (None, Some("Stage"), false),
            (None, Some("String"), true),
            (None, Some("Phone"), false),
            (Some("textarea"), Some("String"), false),
            (Some("select"), Some("String"), false),
            (Some("combobox"), Some("String"), false),
            (Some("date_picker"), Some("Date"), false),
            (Some("file"), Some("String"), false),
            (Some("hidden"), Some("String"), false),
        ] {
            let widget = widget.map(ident);
            assert!(
                !typed_into(widget.as_ref(), element, many),
                "{widget:?} {element:?}"
            );
        }
    }

    #[test]
    fn a_size_is_one_of_the_four_steps() {
        let ui = quote::quote!(::navree_ui);
        for (step, variant) in [("xs", "Xs"), ("sm", "Sm"), ("md", "Md"), ("lg", "Lg")] {
            let size = named_size(&ui, &ident(step)).unwrap().to_string();
            assert!(size.ends_with(variant), "{size}");
        }
        let refused = named_size(&ui, &ident("xl")).unwrap_err().to_string();
        assert!(refused.contains("expected xs, sm, md or lg"), "{refused}");
    }

    fn hints_of(field: syn::ItemStruct) -> super::FieldHints {
        let field = field.fields.into_iter().next().expect("one field");
        super::hints(&field.attrs).expect("the hints read")
    }

    #[test]
    fn a_section_is_written_with_its_help_and_a_help_with_no_section_is_refused() {
        let with = hints_of(syn::parse_quote! {
            struct Account {
                #[form(section = "Billing", section_help = "Monthly.")]
                card: String,
            }
        });
        let written = super::section_call(&with).unwrap().unwrap().to_string();
        assert!(written.starts_with(". section (\"Billing\" ,"), "{written}");
        assert!(written.contains("\"Monthly.\""), "{written}");
        let bare = hints_of(syn::parse_quote! {
            struct Account {
                #[form(section = "Team")]
                seats: String,
            }
        });
        let written = super::section_call(&bare).unwrap().unwrap().to_string();
        assert!(
            written.contains("\"Team\"") && written.contains("None"),
            "{written}"
        );
        let none = hints_of(syn::parse_quote! {
            struct Account {
                plain: String,
            }
        });
        assert!(super::section_call(&none).unwrap().is_none());
        let alone = hints_of(syn::parse_quote! {
            struct Account {
                #[form(section_help = "Monthly.")]
                card: String,
            }
        });
        let refused = super::section_call(&alone).unwrap_err().to_string();
        assert!(
            refused.contains("`section_help`") && refused.contains("section = "),
            "{refused}"
        );
    }

    #[test]
    fn a_stepper_is_for_a_number() {
        for (widget, element, many, number) in [
            (None, Some("f64"), false, true),
            (None, Some("i32"), false, true),
            (None, Some("Decimal"), false, true),
            (Some("number"), Some("String"), false, true),
            (None, Some("String"), false, false),
            (None, Some("bool"), false, false),
            (Some("text"), Some("i32"), false, false),
            (None, Some("i32"), true, false),
            (Some("money"), Some("Money"), false, false),
        ] {
            let widget = widget.map(ident);
            assert_eq!(
                super::is_number(widget.as_ref(), element, many),
                number,
                "{widget:?} {element:?} {many}"
            );
        }
    }

    #[test]
    fn a_name_that_ends_in_password_is_a_secret() {
        for name in [
            "password",
            "new_password",
            "current_password",
            "password_confirmation",
            "newPassword",
            "confirm-password",
        ] {
            assert!(is_secret_name(name), "{name}");
        }
        for name in [
            "password_hint",
            "passwords",
            "pass",
            "email",
            "password_reset_url",
        ] {
            assert!(!is_secret_name(name), "{name}");
        }
    }
}
