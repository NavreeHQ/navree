//! The components. Each is a plain struct with builder methods that turns into
//! a [`Node`]. Variants are Rust enums, so a typo can't compile.
//! Components carry no outer margin: layout belongs to [`Stack`], [`Row`] and
//! [`Grid`].
//!
//! Provenance: the anatomy, slot names and variant names follow shadcn/ui
//! (MIT, Copyright (c) 2023 shadcn). See THIRD_PARTY.md.

mod actions;
mod activity;
mod app_blocks;
mod bell;
mod carousel;
mod checklist;
mod choice_cards;
mod clock;
mod color_picker;
mod context_menu;
mod display;
mod dropdown;
mod fact;
mod filter_chips;
mod flag;
mod input_otp;
mod inputs;
mod key_values;
pub(crate) mod layout;
mod lazy;
mod live;
mod menubar;
mod navigation_menu;
mod option_cards;
mod overlays;
mod picture;
mod qr_code;
mod questionnaire;
mod spacing;
mod split;
mod tabs;
mod timeline;
mod toast;
mod toggle_group;
mod tone;
mod trace;
mod trend;
// A record page's parts: its header, its top bar and its side column.
mod callout;
mod checks;
mod item_list;
mod pips;
mod radial;
mod record_bar;
mod select_menu;
mod steps;
mod tag_chips;
// The activity stream's parts: cards, system rows, file rows, a recording and the composer.
mod activity_card;
mod composer;
mod file_rows;
mod recording;

pub use actions::{Button, ButtonGroup, ButtonKind, ButtonVariant, Toggle, ToggleButton};
pub use activity::{ActivityFeed, ActivityItem, ActivityRows, FeedHeight};
pub use app_blocks::{
    AuthLayout, BreathingGuide, BreathingLabels, ChartSkeleton, CopyField, DayPager, Dock,
    DockItem, InfoMark, InfoTip,
};
pub use bell::Bell;
pub use carousel::{Carousel, CarouselHeight, CarouselLabels, CarouselSlide};
pub use checklist::{Checklist, ChecklistItem, ChecklistVariant};
pub use choice_cards::{ChoiceCard, ChoiceCards, ChoiceCardsVariant};
pub use color_picker::ColorPicker;
pub use context_menu::ContextMenu;
pub use display::{
    Alert, AlertTone, AspectRatio, Attachment, Avatar, AvatarGroup, AvatarShape, Badge,
    BadgeVariant, Bars, Breadcrumb, Bubble, BubbleSide, Card, CardVariant, Crumb, Direction, Empty,
    Heading, Item, ItemVariant, Kbd, Marker, MarkerVariant, Message, Pagination, Progress, Ratio,
    Separator, Skeleton, SkeletonShape, Spinner, Stat, StatVariant, StatusDot, Table, TableCell,
    TableHead, TableRowEl, Text, TextStep, TextVariant,
};
pub(crate) use dropdown::menu_element;
pub use dropdown::{DropdownMenu, MenuCheckbox, MenuGroup, MenuItem, MenuRadios, MenuSub};
pub use fact::{FactCard, FactGrid};
pub use filter_chips::{FilterChip, FilterChips};
pub use flag::{Flag, FlagShape, FlagSize, FlagSprite};
pub use input_otp::{InputOtp, OtpError, OtpKind, OtpRules};
pub use inputs::{
    Checkbox, Field, FieldSet, Input, InputGroup, InputKind, Label, NativeSelect, NumberStepper,
    OptionItem, RadioGroup, Switch, Textarea,
};
pub use key_values::{KeyColor, KeyValue, KeyValues, KeyValuesVariant};
pub use layout::{
    Align, Container, ContainerSize, Grid, Justify, Row, Stack, Track, only_with_script,
    only_without_script,
};
pub use lazy::{
    LazyAsk, LazyEnd, LazyItem, LazyLabels, LazyList, LazyOrder, LazyPage, LazyQuery, MAX_CURSOR,
};
pub use live::{LIVE_STREAM_PATH, Live, LiveStream};
pub use menubar::{Menubar, MenubarMenu};
pub use navigation_menu::{NavMenuItem, NavMenuLink, NavigationMenu};
pub use option_cards::{OptionCard, OptionCards, OptionCardsLayout};
pub use overlays::{
    Accordion, AlertDialog, Collapsible, Dialog, Drawer, HoverCard, Popover, PopupAlign,
    ScrollArea, ScrollHeight, Sheet, SheetBackdrop, SheetSide, SheetWidth, Side, Tooltip,
};
pub use picture::Picture;
pub use qr_code::{QrCode, QrSize};
pub use questionnaire::{Question, Questionnaire, QuestionnaireLabels, QuestionnaireMove};
pub use spacing::Spacing;
pub use split::{Pane, SplitHeight, SplitPane, SplitSave, SplitSizes, SplitWidth};
pub use tabs::{Activation, Orientation, Tab, Tabs, TabsVariant};
pub use timeline::{Timeline, TimelineEvent, TimelineState, TimelineVariant};
pub use toast::{Toast, ToastAction, ToastDuration, ToastPosition, Toaster};
pub use toggle_group::{ToggleGroup, ToggleItem, ToggleVariant};
pub use tone::{DisplayLabels, Meta, Tone};
pub use trace::{Trace, TraceLabels, TraceState, TraceStep};
pub use trend::Trend;
// A record page's parts: its header, its top bar and its side column.
pub use callout::Callout;
pub use checks::{CheckRow, Checks};
pub use item_list::ItemList;
pub use pips::Pips;
pub use radial::Radial;
pub use record_bar::{Presence, RecordPager};
pub use select_menu::SelectMenu;
pub use steps::Steps;
pub use tag_chips::TagChips;
// The activity stream's parts.
pub use activity_card::{ActivityCard, ActivityStream, SystemRow};
pub(crate) use composer::composer_fields;
pub use composer::{Composer, ComposerFoot, ComposerKind};
pub use file_rows::FileRows;
pub use recording::Recording;

use crate::icons::Icon;
use crate::node::{Node, el};

/// A control's size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Size {
    /// 24px.
    Xs,
    /// 28px.
    Sm,
    /// 32px: the default.
    #[default]
    Md,
    /// 36px.
    Lg,
}

impl Size {
    pub(crate) const fn as_str(self) -> Option<&'static str> {
        match self {
            Self::Xs => Some("xs"),
            Self::Sm => Some("sm"),
            Self::Md => None,
            Self::Lg => Some("lg"),
        }
    }
}

/// An icon as a node, hidden from assistive technology: what it means is in
/// the text beside it. When an icon stands alone, use [`icon_labelled`].
#[inline]
pub fn icon(icon: Icon) -> Node {
    Node::Element(
        el("svg")
            .slot("icon")
            .attr("viewBox", icon.view_box())
            .attr("aria-hidden", "true")
            .child(Node::Static(icon.shapes())),
    )
}

/// An icon that stands alone and means something, such as a status mark in a
/// table cell: an image with `label` as its accessible name.
pub fn icon_labelled(icon: Icon, label: impl Into<std::borrow::Cow<'static, str>>) -> Node {
    Node::Element(
        el("svg")
            .slot("icon")
            .attr("viewBox", icon.view_box())
            .attr("role", "img")
            .attr("aria-label", label.into())
            .child(Node::Static(icon.shapes())),
    )
}

/// Gives each type named the methods every component of the toolkit has on its root element:
/// `id`, `attr`, `on`, `hotkey`, `hotkey_within` and `span`. Each type is a struct with a field
/// called `el` that holds its root `Element`. A component of your own, in a plugin or in an
/// app, takes them the same way the toolkit's own do. A generic component writes its own
/// methods.
///
/// Turn the component into a `Node` with [`component_node!`](crate::component_node) and an
/// `into_node` method of its own.
///
/// ```
/// use navree_ui::{Element, Node, el};
///
/// /// A row of stars.
/// pub struct Rating {
///     el: Element,
///     stars: u8,
/// }
///
/// navree_ui::component_methods!(Rating);
/// navree_ui::component_node!(Rating);
///
/// impl Rating {
///     /// A rating of `stars` out of five.
///     pub fn new(stars: u8) -> Self {
///         Self { el: el("div").slot("app:rating"), stars }
///     }
///
///     fn into_node(self) -> Node {
///         self.el.child(i64::from(self.stars)).into()
///     }
/// }
///
/// let html = navree_ui::render(&Rating::new(4).id("delivery-rating").span(2).into());
/// assert!(html.contains(r#"id="delivery-rating""#));
/// assert!(html.contains(r#"data-span="2""#));
/// ```
#[macro_export]
macro_rules! component_methods {
    ($($type:ident),+ $(,)?) => {
        $(impl $type {
            /// Sets the root element's `id`.
            pub fn id(mut self, id: impl Into<$crate::AttrValue>) -> Self {
                self.el = self.el.id(id);
                self
            }

            /// Sets an attribute on the root element.
            pub fn attr(mut self, name: &'static str, value: impl Into<$crate::AttrValue>) -> Self {
                self.el = self.el.attr(name, value);
                self
            }

            /// Runs `commands` in the browser when `trigger` happens on the root element,
            /// with no request: a counter as a field is typed in, a label as a choice is made.
            pub fn on(mut self, trigger: $crate::Trigger, commands: impl Into<$crate::Commands>) -> Self {
                self.el = self.el.on(trigger, commands);
                self
            }

            /// Makes `key` a shortcut that clicks this, or focuses it if it is a field: see the
            /// hotkey method of Element.
            pub fn hotkey(mut self, key: &str) -> Self {
                self.el = self.el.hotkey(key);
                self
            }

            /// Makes `key` a shortcut that works only while the focus is inside the element
            /// whose id is `scope`: see the hotkey_within method of Element.
            pub fn hotkey_within(mut self, key: &str, scope: &str) -> Self {
                self.el = self.el.hotkey_within(key, scope);
                self
            }

            /// Takes `columns` columns of a grid.
            pub fn span(mut self, columns: u8) -> Self {
                self.el = self.el.attr("data-span", $crate::__private::span_name(columns));
                self
            }
        })+
    };
}
pub(crate) use crate::component_methods as root_methods;
