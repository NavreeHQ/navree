//! Integration tests for the app frame parts: sidebar head, head collapse toggle,
//! command search field, ruled and foot nav groups, flyout chevron, inline sign-out,
//! page header end slot, topbar omission, crumb chevron styling, notification bell,
//! and the `nav-icon` colour role.

use http::HeaderMap;
use http::header::{COOKIE, HeaderValue};
use navree_ui::components::Bell;
use navree_ui::shell::SIDEBAR_COOKIE;
use navree_ui::theme::{Rgb, Roles, Theme, ThemeId};
use navree_ui::{
    Avatar, AvatarShape, Button, Collapse, Command, NavGroup, NavItem, Node, PopupAlign, Presence,
    RecordPager, Shell, ShellLayout, Side, Size, Stack, SubNav, SubNavGroup, SubNavItem, UserMenu,
    Uses, el, icons, measure, render,
};

#[test]
fn shell_head_replaces_brand_row_and_moves_collapse_toggle_into_head() {
    let shell = Shell::new("Northwind")
        .head("Northwind HQ")
        .group(NavGroup::plain().item(NavItem::new("Orders", "/orders").icon(icons::SHOPPING_BAG)));

    let html = shell.page("Orders", "/orders").to_view().to_html();
    assert!(html.contains(r#"data-slot="sidebar-head""#), "{html}");
    assert!(
        html.contains(r#"<div data-slot="sidebar-head-title">Northwind HQ</div>"#),
        "{html}"
    );
    assert!(!html.contains(r#"data-slot="sidebar-brand""#), "{html}");
    assert!(!html.contains(r#"data-slot="sidebar-logo""#), "{html}");
    assert!(
        html.contains(r#"aria-label="Toggle sidebar""#),
        "collapse button lives in the head: {html}"
    );
    assert!(
        html.contains(icons::ARROW_LEFT_FROM_LINE.shapes()),
        "head toggle uses arrow-left-from-line by default: {html}"
    );
    assert!(
        !html.contains(icons::PANEL_LEFT_CLOSE.shapes()),
        "head toggle no longer draws the panel glyph by default: {html}"
    );

    // Shell::fold_icon overrides the head toggle's icon.
    let custom_fold = Shell::new("Northwind")
        .head("Northwind HQ")
        .fold_icon(icons::PANEL_LEFT_CLOSE)
        .page("Orders", "/orders")
        .to_view()
        .to_html();
    assert!(
        custom_fold.contains(icons::PANEL_LEFT_CLOSE.shapes()),
        "fold_icon overrides the head toggle icon: {custom_fold}"
    );
    assert!(
        html.contains(r#"data-ui-sidebar-trigger="" aria-expanded="true""#),
        "{html}"
    );
    // Nothing in the page's bar: it is drawn for phones only, where the sidebar is a sheet
    // the head's button cannot open, and its fold button with it.
    assert!(
        html.contains(r#"<header data-slot="topbar" data-head data-phone-only>"#),
        "page with head and no crumbs/topbar content keeps its bar for phones only: {html}"
    );
    let bar = &html[html.find(r#"<header data-slot="topbar""#).unwrap()..];
    let bar = &bar[..bar.find("</header>").unwrap()];
    assert!(bar.contains("data-ui-sidebar-trigger"), "{bar}");
    assert!(bar.contains("data-phone-only"), "{bar}");

    // Collapsed cookie reflects aria-expanded="false" on the head toggle.
    let mut headers = HeaderMap::new();
    headers.insert(
        COOKIE,
        HeaderValue::from_str(&format!("{SIDEBAR_COOKIE}=collapsed")).unwrap(),
    );
    let collapsed_html = shell
        .for_request("/orders", &headers)
        .page("Orders")
        .to_view()
        .to_html();
    assert!(
        collapsed_html.contains(r#"data-ui-sidebar-trigger="" aria-expanded="false""#),
        "{collapsed_html}"
    );

    // Collapse::Never omits the fold button from the head.
    let fixed = Shell::new("Northwind")
        .collapse(Collapse::Never)
        .head("Northwind HQ")
        .page("Orders", "/orders")
        .to_view()
        .to_html();
    assert!(fixed.contains(r#"data-slot="sidebar-head""#), "{fixed}");
    let head = &fixed[fixed.find(r#"data-slot="sidebar-head""#).unwrap()..];
    let head = &head[..head.find("</aside>").unwrap()];
    let head = &head[..head
        .find(r#"data-slot="sidebar-content""#)
        .unwrap_or(head.len())];
    assert!(!head.contains("data-ui-sidebar-trigger"), "{head}");

    // AppShell::head overrides per request without changing the base Shell.
    let req_html = Shell::new("Northwind")
        .for_request("/orders", &HeaderMap::new())
        .head("Northwind West")
        .page("Orders")
        .to_view()
        .to_html();
    assert!(req_html.contains("Northwind West"), "{req_html}");
    assert!(
        !req_html.contains(r#"data-slot="sidebar-brand""#),
        "{req_html}"
    );
    assert!(
        req_html.contains(r#"<header data-slot="topbar" data-head data-phone-only>"#),
        "{req_html}"
    );
}

#[test]
fn shell_with_head_draws_topbar_only_when_page_has_topbar_parts_and_without_toggle() {
    let shell = Shell::new("Kesar").head("Kesar Desk");

    // With crumbs: topbar appears, with no toggle and no vertical separator.
    let with_crumbs = shell
        .page("Order 104", "/orders/104")
        .crumb("Orders", "/orders")
        .to_view()
        .to_html();
    assert!(
        with_crumbs.contains(r#"<header data-slot="topbar" data-head>"#),
        "{with_crumbs}"
    );
    let topbar_start = with_crumbs
        .find(r#"<header data-slot="topbar" data-head>"#)
        .unwrap();
    let topbar_end = with_crumbs[topbar_start..].find("</header>").unwrap() + topbar_start;
    let topbar = &with_crumbs[topbar_start..topbar_end];
    // The bar's own fold button stays for phones only.
    let trigger = &topbar[topbar.find("data-ui-sidebar-trigger").unwrap()..];
    assert!(
        trigger[..trigger.find('>').unwrap()].contains("data-phone-only"),
        "{topbar}"
    );
    assert!(!topbar.contains(r#"data-slot="separator""#), "{topbar}");
    assert!(topbar.contains(r#"data-slot="breadcrumb""#), "{topbar}");
    assert!(topbar.contains("Orders"), "{topbar}");
    assert!(topbar.contains("Order 104"), "{topbar}");

    // With presence + pager + topbar_actions: topbar appears, without crumbs.
    let with_bar = shell
        .page("Order 104", "/orders/104")
        .presence(Presence::new(
            Avatar::initials("Meera Nair").size(Size::Xs).online(),
            "Meera Nair is viewing",
        ))
        .pager(RecordPager::new("2 of 14").next("/orders/105", "Next order", "j"))
        .topbar_actions(Bell::new("bar-bell").unread(1))
        .to_view()
        .to_html();
    let bar_start = with_bar
        .find(r#"<header data-slot="topbar" data-head>"#)
        .unwrap();
    let bar_end = with_bar[bar_start..].find("</header>").unwrap() + bar_start;
    let bar = &with_bar[bar_start..bar_end];
    assert!(!bar.contains(r#"data-slot="breadcrumb""#), "{bar}");
    assert!(bar.contains(r#"data-slot="presence""#), "{bar}");
    assert!(bar.contains(r#"data-slot="record-pager""#), "{bar}");
    assert!(bar.contains(r#"data-slot="bell""#), "{bar}");

    // With custom centred topbar content: topbar appears.
    let with_center = shell
        .page("Calendar", "/calendar")
        .topbar(el("span").child("November"))
        .to_view()
        .to_html();
    assert!(
        with_center.contains(r#"data-slot="topbar-center""#),
        "{with_center}"
    );

    // Header layout keeps its topbar even when head is set.
    let header_layout = shell
        .clone()
        .layout(ShellLayout::Header)
        .page("Orders", "/orders")
        .to_view()
        .to_html();
    assert!(
        header_layout.contains(r#"<header data-slot="topbar">"#),
        "{header_layout}"
    );

    // Without Shell::head, default behaviour is unchanged: brand row + topbar + toggle + separator.
    let default_html = Shell::new("Kesar")
        .page("Orders", "/orders")
        .to_view()
        .to_html();
    assert!(
        default_html.contains(r#"data-slot="sidebar-brand""#),
        "{default_html}"
    );
    assert!(
        default_html.contains(r#"<header data-slot="topbar">"#),
        "{default_html}"
    );
    assert!(
        default_html.contains(r#"data-slot="separator""#),
        "{default_html}"
    );
    assert!(
        default_html.contains(icons::PANEL_LEFT.shapes()),
        "{default_html}"
    );
}

#[test]
fn command_trigger_field_draws_search_box_with_split_keys_and_default_trigger_unchanged() {
    let default_trigger = render(&Command::trigger("palette", "Search").into());
    assert!(
        default_trigger.contains(r#"data-slot="button""#),
        "{default_trigger}"
    );
    assert!(
        default_trigger.contains(r#"<kbd data-slot="kbd" data-hint="keyboard">Ctrl K</kbd>"#),
        "{default_trigger}"
    );
    assert!(
        !default_trigger.contains("command-field"),
        "{default_trigger}"
    );

    let field_node: Node = Command::trigger("palette", "Search").field().into();
    assert!(measure(&field_node).uses.has(Uses::SHELL_PARTS));
    let html = render(&field_node);
    assert!(html.contains(r#"data-slot="command-field""#), "{html}");
    assert!(!html.contains(r#"data-slot="button""#), "{html}");
    assert!(!html.contains(r#"data-variant="#), "{html}");
    assert!(html.contains(r#"command="show-modal""#), "{html}");
    assert!(html.contains(r#"commandfor="palette""#), "{html}");
    assert!(html.contains(icons::SEARCH.shapes()), "{html}");
    assert!(html.contains("<span>Search</span>"), "{html}");
    assert!(
        html.contains(concat!(
            r#"<span data-slot="command-keys" data-hint="keyboard">"#,
            r#"<kbd data-slot="kbd">Ctrl</kbd>"#,
            r#"<span data-slot="command-plus" aria-hidden="true">+</span>"#,
            r#"<kbd data-slot="kbd">K</kbd></span>"#,
        )),
        "{html}"
    );
}

#[test]
fn nav_group_ruled_and_foot_and_nav_item_flyout() {
    let html = Shell::new("Agra")
        .head("Agra")
        .header_slot(Stack::gap(2).children((
            Button::primary("New order").block(),
            Command::trigger("search", "Search").field(),
        )))
        .group(NavGroup::plain().item(NavItem::new("Home", "/").icon(icons::HOUSE)))
        .group(
            NavGroup::new("Operations")
                .ruled()
                .item(NavItem::new("Orders", "/orders").icon(icons::SHOPPING_BAG)),
        )
        .group(
            NavGroup::plain()
                .ruled()
                .item(NavItem::new("Reports", "/reports").icon(icons::CHART_PIE)),
        )
        .group(
            NavGroup::plain()
                .foot()
                .item(NavItem::new("Helpdesk", "/help").icon(icons::CIRCLE_QUESTION_MARK)),
        )
        .group(
            NavGroup::plain().foot().item(
                NavItem::new("Settings", "/settings")
                    .icon(icons::SETTINGS)
                    .flyout(),
            ),
        )
        .user(UserMenu::new("Meera Nair", "meera@agra.example"))
        .page("Home", "/")
        .to_view()
        .to_html();

    // Exactly one sidebar-group-rule (for the plain ruled group; labelled group keeps its label).
    assert_eq!(
        html.matches(r#"<div data-slot="sidebar-group-rule" aria-hidden="true"></div>"#)
            .count(),
        1,
        "{html}"
    );
    assert!(
        html.contains(r#"<p data-slot="sidebar-group-label">Operations</p>"#),
        "{html}"
    );

    // Foot groups are inside sidebar-foot-groups in order, above sidebar-user, not in sidebar-content.
    let content_start = html.find(r#"data-slot="sidebar-content""#).unwrap();
    let foot_start = html.find(r#"data-slot="sidebar-foot-groups""#).unwrap();
    let user_start = html.find(r#"data-slot="sidebar-user""#).unwrap();
    assert!(content_start < foot_start && foot_start < user_start);
    assert!(!html[content_start..foot_start].contains("Helpdesk"));
    assert!(!html[content_start..foot_start].contains("Settings"));
    let foot_slice = &html[foot_start..user_start];
    let help = foot_slice.find("Helpdesk").unwrap();
    let settings = foot_slice.find("Settings").unwrap();
    assert!(help < settings, "foot groups stack in order: {foot_slice}");

    // Flyout item keeps its href and appends the chevron span.
    assert!(
        foot_slice.contains(r#"href="/settings""#),
        "flyout link works as before: {foot_slice}"
    );
    assert!(
        foot_slice.contains(r#"<span data-slot="sidebar-chevron" aria-hidden="true">"#),
        "{foot_slice}"
    );
    assert!(
        foot_slice.contains(icons::CHEVRON_RIGHT.shapes()),
        "{foot_slice}"
    );

    // Plain group without ruled() and item without flyout() draw neither.
    let plain_html = Shell::new("Agra")
        .group(NavGroup::plain().item(NavItem::new("Home", "/")))
        .page("Home", "/")
        .to_view()
        .to_html();
    assert!(!plain_html.contains("sidebar-group-rule"), "{plain_html}");
    assert!(!plain_html.contains("sidebar-foot-groups"), "{plain_html}");
    assert!(!plain_html.contains("sidebar-chevron"), "{plain_html}");
}

#[test]
fn user_menu_sign_out_draws_post_form_with_csrf_and_accessible_name() {
    let html = Shell::new("Northwind")
        .for_request("/orders", &HeaderMap::new())
        .csrf("session-tok-42")
        .user_menu(
            UserMenu::new("Rohan Verma", "rohan@northwind.example")
                .avatar(Avatar::initials("Rohan Verma").shape(AvatarShape::Circle))
                .chevron(false)
                .link("Profile", "/profile")
                .sign_out("/logout"),
        )
        .page("Orders")
        .to_view()
        .to_html();

    assert!(html.contains(r#"data-slot="sidebar-user-row""#), "{html}");
    assert!(
        html.contains(
            r#"<form data-slot="sidebar-sign-out" method="post" action="/logout" data-ui-form>"#
        ),
        "{html}"
    );
    assert!(
        html.contains(r#"<input type="hidden" name="_csrf" value=""#),
        "CSRF field included in sign-out form: {html}"
    );
    assert!(html.contains(r#"aria-label="Sign out""#), "{html}");
    assert!(html.contains(r#"type="submit""#), "{html}");
    assert!(html.contains(icons::POWER.shapes()), "{html}");

    // Without sign_out(), no sidebar-user-row wrapper or sign-out form is emitted.
    let default_user = Shell::new("Northwind")
        .user(UserMenu::new("Rohan Verma", "rohan@northwind.example"))
        .page("Orders", "/orders")
        .to_view()
        .to_html();
    assert!(!default_user.contains("sidebar-user-row"), "{default_user}");
    assert!(!default_user.contains("sidebar-sign-out"), "{default_user}");
}

#[test]
fn page_header_end_and_bell_component() {
    let bell = Bell::new("header-bell")
        .unread(4)
        .label("Notifications")
        .side(Side::Bottom)
        .align(PopupAlign::End)
        .body(el("p").child("Four unread updates."));
    let bell_node: Node = bell.clone().into();
    let measured = measure(&bell_node);
    assert!(measured.uses.has(Uses::OVERLAY));
    assert!(measured.uses.has(Uses::SHELL_PARTS));

    let bell_html = render(&bell_node);
    assert!(
        bell_html.contains(r#"<button data-slot="bell""#),
        "{bell_html}"
    );
    assert!(
        bell_html.contains(r#"popovertarget="header-bell" aria-haspopup="dialog" aria-label="Notifications, 4 unread""#),
        "{bell_html}"
    );
    assert!(bell_html.contains(icons::BELL.shapes()), "{bell_html}");
    assert!(
        bell_html.contains(r#"<span data-slot="bell-dot" aria-hidden="true"></span>"#),
        "{bell_html}"
    );
    assert!(
        bell_html.contains(
            r#"<div data-slot="popover-content" id="header-bell" popover="auto" role="dialog" tabindex="-1" autofocus aria-label="Notifications" data-ui-place data-side="bottom" data-align="end"><p>Four unread updates.</p></div>"#
        ),
        "{bell_html}"
    );

    // Zero unread: no dot, plain accessible name.
    let quiet_html = render(&Bell::new("quiet-bell").body("Nothing new.").into());
    assert!(
        quiet_html.contains(r#"aria-label="Notifications""#),
        "{quiet_html}"
    );
    assert!(!quiet_html.contains("unread"), "{quiet_html}");
    assert!(!quiet_html.contains("bell-dot"), "{quiet_html}");

    // AppPage::header_end places nodes after page-actions in the page header.
    let page_html = Shell::new("Kesar")
        .head("Kesar")
        .page("Orders", "/orders")
        .actions((Button::outline("Import"), Button::primary("New order")))
        .header_end((
            Presence::new(Avatar::initials("Meera Nair").size(Size::Xs), "2 here"),
            bell,
        ))
        .to_view()
        .to_html();
    let title = page_html.find(r#"data-slot="page-title""#).unwrap();
    let actions = page_html.find(r#"data-slot="page-actions""#).unwrap();
    let end = page_html.find(r#"data-slot="page-header-end""#).unwrap();
    assert!(title < actions && actions < end, "{page_html}");
    assert!(page_html[end..].contains(r#"data-slot="presence""#));
    assert!(page_html[end..].contains(r#"data-slot="bell""#));

    // Without header_end, no page-header-end slot is emitted.
    let plain = Shell::new("Kesar")
        .page("Orders", "/orders")
        .actions(Button::primary("New order"))
        .to_view()
        .to_html();
    assert!(!plain.contains("page-header-end"), "{plain}");
}

#[test]
fn nav_icon_role_emits_css_and_shell_stylesheets_use_tokens_only() {
    let theme = Theme::NAVREE
        .renamed(ThemeId::parse("kesar-frame").unwrap(), "Kesar Frame")
        .with_roles(Roles::new().nav_icon(Rgb::hex(0x0b5cad), Rgb::hex(0x93c5fd)))
        .expect("nav-icon passes 3:1 in light and dark");
    let css = theme.css().expect("custom theme writes CSS");
    assert!(
        css.contains("--nav-icon:light-dark(#0b5cad,#93c5fd)"),
        "{css}"
    );

    // Unset nav-icon writes no --nav-icon property, leaving themes unchanged.
    let plain_theme = Theme::NAVREE.renamed(ThemeId::parse("kesar-plain").unwrap(), "Kesar Plain");
    assert!(
        plain_theme
            .css()
            .is_none_or(|sheet| !sheet.contains("--nav-icon")),
        "default theme must not emit --nav-icon"
    );

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles");
    let shell_css = std::fs::read_to_string(root.join("40-shell.css")).unwrap();
    let parts_css = std::fs::read_to_string(root.join("41-shell-parts.css")).unwrap();

    // Neither shell stylesheet contains raw hex colours.
    assert!(
        !shell_css.contains('#'),
        "40-shell.css must not use hex colours"
    );
    assert!(
        !parts_css.contains('#'),
        "41-shell-parts.css must not use hex colours"
    );

    // Part 9 (crumbs) and Part 11 (nav-icon) rules are present in 40-shell.css.
    assert!(shell_css.contains("var(--nav-icon,currentColor)"));
    assert!(
        shell_css.contains("[data-slot=topbar][data-head]:has([data-slot=breadcrumb] li + li)")
    );
    assert!(shell_css.contains("border-bottom-color:transparent"));

    // Optional frame part selectors are present in 41-shell-parts.css.
    for slot in [
        "[data-slot=sidebar-head]",
        "[data-slot=switcher-heading]",
        "[data-slot=command-field]",
        "[data-slot=command-keys]",
        "[data-slot=command-plus]",
        "[data-slot=sidebar-group-rule]",
        "[data-slot=sidebar-foot-groups]",
        "[data-slot=sidebar-chevron]",
        "[data-slot=sidebar-user-row]",
        "[data-slot=sidebar-sign-out]",
        "[data-slot=page-header-end]",
        "[data-slot=bell]",
        "[data-slot=bell-dot]",
        "[data-slot=subnav]",
        "[data-slot=subnav-head]",
        "[data-slot=subnav-item]",
    ] {
        assert!(
            parts_css.contains(slot),
            "{slot} missing from 41-shell-parts.css"
        );
    }
    assert!(
        parts_css.contains(
            "[data-slot=sidebar-head] [data-ui-sidebar-trigger] > [data-slot=icon]{transform:scaleX(-1)}"
        ),
        "collapsed head toggle flips horizontally in 41-shell-parts.css"
    );
    assert!(
        parts_css.contains("height:var(--field-sm,var(--control-sm,1.75rem))"),
        "command-field uses the small field height token in 41-shell-parts.css"
    );
    assert!(
        parts_css.contains("color:var(--fg-2);font-size:13px;font-weight:500"),
        "command-field uses secondary text ink at 13px/500 in 41-shell-parts.css"
    );
}

#[test]
fn subnav_renders_beside_sidebar_with_active_prefix_match_and_search_palette() {
    let nav = SubNav::new("Settings")
        .action("All", "/settings")
        .search("settings-find", "Search settings")
        .group(
            SubNavGroup::new("General")
                .item(SubNavItem::new("Profile", "/settings/profile").icon(icons::USER))
                .item(
                    SubNavItem::new("Roles", "/settings/roles")
                        .icon(icons::LOCK)
                        .caption("Access rules")
                        .badge("4"),
                ),
        );
    let html = Shell::new("Kesar")
        .head("Kesar HQ")
        .page("Roles", "/settings/roles/admin?tab=access")
        .subnav(nav)
        .to_view()
        .to_html();

    let aside_end = html.find("</aside>").unwrap();
    let subnav_start = html
        .find(r#"<nav data-slot="subnav" aria-label="Settings">"#)
        .unwrap();
    let inset_start = html.find(r#"<div data-slot="sidebar-inset">"#).unwrap();
    assert!(
        aside_end < subnav_start && subnav_start < inset_start,
        "{html}"
    );
    assert!(
        html.contains(r#"<h2 data-slot="subnav-title">Settings</h2>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<a data-slot="subnav-action" href="/settings">All</a>"#),
        "{html}"
    );
    assert!(html.contains(r#"commandfor="settings-find""#), "{html}");
    assert!(html.contains(r#"id="settings-find""#), "{html}");
    assert!(
        html.contains(r#"<a data-slot="subnav-item" href="/settings/roles" aria-current="page">"#),
        "prefix matching marks /settings/roles current for /settings/roles/admin: {html}"
    );
    assert!(
        !html.contains(r#"href="/settings/profile" aria-current="page""#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="subnav-caption">Access rules</span>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="subnav-badge">4</span>"#),
        "{html}"
    );
}
