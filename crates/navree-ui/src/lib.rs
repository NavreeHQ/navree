//! # navree-ui
//!
//! Navree's UI toolkit: typed Rust components render to HTML on the server, a
//! small owned runtime handles behaviour, and a page with nothing interactive
//! ships no JavaScript at all.
//!
//! Items hidden from this documentation are not public API: Navree's own
//! macros and crates use them, and they can change in any release.
//!
//! - [`Node`], [`el`]: the tree every component builds. [`render`](fn@render) writes it
//!   in one pass to one `String`.
//! - [`Cmd`]: what an element does in the browser with no request. [`Op`] and
//!   [`Reply`]: what the server sends back from an action.
//! - [`View`]: a page, with its strict content security policy. [`seo`]: what it tells
//!   search engines, link previews and answer engines, and its sitemap and robots file.
//! - [`assets`]: one stylesheet and the runtime's modules, embedded with
//!   brotli and gzip forms, at content-hash URLs.
//! - [`tokens`]: the design tokens' one source. [`theme`]: the built-in themes,
//!   themes of your own, light, dark and system, and the theme builder.
//! - [`form`]: `#[derive(Form)]`, [`FormView`], [`Submit`]. [`table`]:
//!   `#[derive(TableRow)]`, [`DataTable`], [`TableQuery`], [`Region`].
//! - [`described`]: a table whose columns and a form whose fields are given at run
//!   time, drawn by the same [`DataTable`] and [`FormView`].
//! - [`sortable`]: [`Sortable`] lists and boards, and the [`Move`] each drop posts.
//! - [`charts`]: line, area, bar, donut, sparkline and funnel charts, calendar and
//!   matrix heat maps and a scatter plot, drawn as SVG or HTML on the server, each
//!   with its data as a table, and [`charts::Report`] for a date range from the URL
//!   cut into periods.
//! - [`marketing`]: the blocks of a public website: a header whose menu needs no
//!   script, a hero, sections, features, pricing with a monthly or yearly switch,
//!   questions with their structured data, browser and phone frames, a legal page and a
//!   footer with a theme toggle. [`Picture`]: a responsive image in every format.
//! - [`TestView`]: drive a page in a plain test, with no browser.
//! - [`UiModule`]: serves the files and picks ops or a page for each reply.
//! - [`pages`]: what the app shows when a request ends in an error, or a place has
//!   nothing to show: [`ErrorPage`], [`EmptyState`], [`Forbidden`], [`NotFound`],
//!   [`SignInRequired`].
//!
//! The browser side lives in `runtime/`: plain ES modules with JSDoc types.
//! Its build output is committed, so `cargo build` never needs Node.
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

/// What pages import: every component, the shell, forms, tables and the wire.
pub mod prelude {
    pub use crate::components::*;
    pub use crate::dates::{Calendar, DatePicker, DateRangePicker, DateTimePicker, TimePicker};
    pub use crate::flow::{
        Draft, DraftStore, MemoryDrafts, Slider, SliderError, SliderLabels, SliderSpec, Step,
        StepState, Stepper, StepperLabels, StepperVariant, Toolbar, ToolbarItem, Tree,
        TreeChildren, TreeNode, TreeSelect, TreeSelection, TreeState, Wizard, WizardOutcome,
        WizardPage, WizardStep,
    };
    pub use crate::form::{
        Form as FormFields, FormView, Many, Money, Options as OptionList, Rejected, Submit,
    };
    pub use crate::icons;
    pub use crate::markdown::{CodeBlock, Markdown, MarkdownLabels, MarkdownTrust};
    pub use crate::op::{Op, Reply, ToastTone, UrlMode};
    #[cfg(feature = "phone")]
    pub use crate::phone::{PhoneInput, PhoneLabels};
    pub use crate::select::{
        Choice, ChoiceList, Combobox, Command, CommandGroup, CommandItem, MultiSelect, OptionQuery,
        Select, SelectLabels,
    };
    pub use crate::sortable::{
        GridOrder, GridTile, Landing, ListState, Move, Refusal, SortItem, SortLabels, SortLayout,
        SortList, Sortable, SortableGrid,
    };
    pub use crate::table::{
        BulkAction, BulkRequest, CellLines, DataTable, FilterOption, Region, RowAction,
        TableDensity, TableHeight, TableLabels, TablePage, TableQuery,
    };
    pub use crate::theme::{Appearance, Mode, Theme, ThemeMenu, ThemeSetting};
    #[cfg(feature = "storage")]
    pub use crate::upload::{
        ChunkStart, ChunkTicket, Received, Refused, UploadCode, UploadError, Uploads,
    };
    pub use crate::upload::{Upload, UploadLabels, UploadLimits, UploadedFile};
    pub use crate::{
        AppPage, AppShell, Cmd, Collapse, Element, FilterBar, Form, IntoNodes, NavGroup, NavItem,
        Node, Options, Shell, ShellLayout, SubNav, SubNavGroup, SubNavItem, TableRow, TestView,
        UiModule, UserMenu, Validate, View, el,
    };
}

#[cfg(feature = "access")]
pub mod ability;
pub mod app_files;
mod asked;
pub mod assets;
mod hint;
#[rustfmt::skip]
mod assets_gen;
pub mod charts;
pub mod cmd;
pub mod components;
pub mod compress;
pub mod dates;
pub mod described;
pub mod device;
pub mod extension;
pub mod flags;
pub mod flow;
pub mod form;
pub mod genui;
pub mod html;
pub mod icons;
#[cfg(feature = "image")]
pub mod image;
pub mod island;
pub mod kit;
pub mod localize;
pub mod markdown;
pub mod marketing;
mod module;
#[cfg(feature = "native-preview")]
pub mod native;
pub mod node;
pub mod op;
pub mod pages;
#[cfg(feature = "phone")]
pub mod phone;
pub mod policy;
pub mod render;
pub mod select;
pub mod seo;
pub mod shell;
pub mod sortable;
pub mod table;
pub mod test_view;
pub mod theme;
pub mod tokens;
pub mod upload;
pub mod view;
#[cfg(feature = "time")]
mod zone;

pub use app_files::{AppFont, AppImage, AppSheet, FontDisplay, ImageKind};
pub use cmd::{Cmd, Commands, Trigger};
pub use components::*;
pub use device::{NativeCall, NativeProvider, NativeThen, native_client_with};
pub use extension::{ExtensionFile, UiExtension};
/// Country flags under the name the facade documents: `navree::flags` is feature flags,
/// so an app that has both writes `navree::ui::country_flags::IN`.
pub use flags as country_flags;
pub use flow::{
    Draft, DraftStore, MemoryDrafts, Slider, SliderError, SliderLabels, SliderSpec, Step,
    StepState, Stepper, StepperLabels, StepperVariant, Toolbar, ToolbarItem, Tree, TreeChildren,
    TreeNode, TreeSelect, TreeSelection, TreeState, Wizard, WizardOutcome, WizardPage, WizardStep,
};
pub use form::{
    Control, ControlCx, ControlField, FieldControl, FormView, Money, OptionCardSpec, Submit,
};
pub use hint::{Presented, Role, Standard};
pub use html::{Href, HrefError, LocalHref, SafeHtml};
pub use island::{Island, IslandScript};
pub use localize::{Localizer, ReaderWords};
pub use markdown::{CodeBlock, Markdown, MarkdownLabels, MarkdownTrust};
pub use module::{UiModule, UiNeed, UiOnDemand};
#[cfg(feature = "extension-files")]
#[cfg_attr(docsrs, doc(cfg(feature = "extension-files")))]
pub use navree_ui_ext_macros::{extension_script, extension_sheet};
pub use navree_ui_macros::{FilterBar, Form, Options, TableRow, icon_file, icon_set};
pub use navree_validation::Validate;
pub use node::{Attr, AttrValue, Element, IntoNodes, Node, Uses, el};
pub use op::{Envelope, Op, Reply, ToastTone, UrlMode, is_prefetch};
pub use pages::{
    EmptyState, ErrorPage, ErrorShell, Forbidden, NotFound, PagesOptions, ReturnTo, SessionEnded,
    SignInRequired, State, StateKind, StateLabels, StateSize, UiOptions,
};
#[cfg(feature = "phone")]
pub use phone::{PhoneInput, PhoneLabels};
pub use policy::{Directive, PagePolicy, PagePolicyOptions, PageSources, PolicySources};
pub use render::{Measure, measure, render, render_into};
#[cfg(feature = "orm")]
pub use select::OptionSource;
pub use select::{
    Choice, ChoiceList, Combobox, Command, CommandGroup, CommandItem, MultiSelect, OptionQuery,
    Select, SelectLabels,
};
pub use shell::{
    AppPage, AppShell, Collapse, LogoStyle, ModuleBuilderShellExt, NativeClient, NativeFamily,
    NativeShellPart, NativeShellParts, NativeSignIn, NavGroup, NavItem, Shell, ShellLayout,
    ShellNavItem, SubNav, SubNavGroup, SubNavItem, UserMenu,
};
pub use sortable::{
    Arranged, GridColumns, GridFit, GridOrder, GridTile, Landing, ListState, Move, MoveError,
    MoveRejected, OrderError, OrderRejected, Placement, RankedLists, Refusal, SortItem, SortLabels,
    SortLayout, SortList, Sortable, SortableGrid, SortableGridLabels, Spot,
};
pub use table::{
    BulkAction, BulkRequest, CellLines, DataTable, EditRefused, EditedValue, FilterOption, Region,
    RowAction, TableDensity, TableHeight, TableLabels, TablePage, TableQuery,
};
pub use test_view::TestView;
#[cfg(feature = "storage")]
pub use upload::{ChunkStart, ChunkTicket, Received, Refused, UploadCode, UploadError, Uploads};
pub use upload::{Upload, UploadLabels, UploadLimits, UploadedFile};
pub use view::{PAGE_CSP, View};

/// Not public API: what the toolkit's exported macros call.
#[doc(hidden)]
pub mod __private {
    pub use crate::components::layout::span_name;
}
