//! A theme sets the details of the shell and of a segmented group: the sidebar's group label and
//! links and the person's row, the foot card, the current link's and the rest links' text, the
//! breadcrumb's separator, and a segmented group's labels and track. The sheets read each with
//! today's value behind it, and a theme that sets none writes what it wrote.

use navree_ui::theme::{
    Corner, Corners, Inverse, Rgb, Roles, Shape, SidebarSizes, Sizes, TextStyle, Theme, ThemeId,
    TypeScale,
};
use navree_ui::{Button, ButtonGroup, Uses, View, render};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

fn sidebar() -> SidebarSizes {
    SidebarSizes::new()
        .width(248)
        .label_height(20)
        .label_padding_bottom(6)
        .item_padding_x(10)
        .item_gap(10)
        .user_height(44)
        .user_padding_x(8)
        .user_gap(10)
        .card_padding(14)
}

fn shaped() -> Theme {
    agra()
        .with_shape(
            Shape::new()
                .type_scale(
                    TypeScale::new()
                        .sidebar_label(TextStyle::px(12).weight(500))
                        .segment(TextStyle::px(13).weight(500).tracking(0.01)),
                )
                .corners(Corners::new().sidebar_card(Corner::Px(14)))
                .sizes(Sizes::new().sidebar(sidebar()).segment_height(40)),
        )
        .unwrap()
}

fn roles() -> Roles {
    let rgb = Rgb::hex;
    Roles::new()
        .nav_text(rgb(0x3d3d3a), rgb(0xd6d6d2))
        .nav_text_current(rgb(0x0a0a0a), rgb(0xffffff))
        .breadcrumb_separator(rgb(0xc4c4bf), rgb(0x4a4a47))
}

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn a_theme_writes_each_value_as_a_custom_property() {
    let css = shaped().css().unwrap();
    for property in [
        "--sidebar-w:248px",
        "--sidebar-label-h:20px",
        "--sidebar-label-pb:6px",
        "--sidebar-item-px:10px",
        "--sidebar-item-gap:10px",
        "--sidebar-user-h:44px",
        "--sidebar-user-px:8px",
        "--sidebar-user-gap:10px",
        "--sidebar-card-pad:14px",
        "--segment-h:40px",
        "--radius-sidebar-card:14px",
        "--text-sidebar-label-size:12px",
        "--text-sidebar-label-weight:500",
        "--text-segment-size:13px",
        "--text-segment-tracking:0.01em",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
}

#[test]
fn a_theme_that_sets_none_writes_none() {
    let css = agra().css().unwrap();
    for name in [
        "sidebar-label",
        "sidebar-item-",
        "sidebar-user-",
        "sidebar-card",
        "segment",
        "nav-fg",
        "crumb-sep",
    ] {
        assert!(!css.contains(name), "{name}");
    }
    // A sidebar with only its width says nothing of the new values.
    let narrow = agra()
        .with_shape(Shape::new().sizes(Sizes::new().sidebar(SidebarSizes::new().width(240))))
        .unwrap()
        .css()
        .unwrap();
    assert!(narrow.contains("--sidebar-w:240px"));
    for name in [
        "sidebar-label",
        "sidebar-item-",
        "sidebar-user-",
        "sidebar-card",
    ] {
        assert!(!narrow.contains(name), "{name}");
    }
}

#[test]
fn the_short_form_the_stored_theme_and_the_rust_export_carry_them() {
    let theme = shaped();
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    assert_eq!(back.css().unwrap(), theme.css().unwrap());
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    let rust = theme.to_rust("navree::ui");
    // One call to the sidebar's builder holds every value of it, those the sizes' first group
    // keeps and those it does not.
    assert!(
        rust.contains(".sidebar(SidebarSizes::new().width(248).label_height(20).label_padding_bottom(6).item_padding_x(10).item_gap(10).user_height(44).user_padding_x(8).user_gap(10).card_padding(14))"),
        "{rust}"
    );
    assert_eq!(rust.matches(".sidebar(").count(), 1, "{rust}");
    for call in [
        ".segment_height(40)",
        ".sidebar_card(Corner::Px(14))",
        ".sidebar_label(TextStyle::px(12).weight(500))",
        ".segment(TextStyle::px(13).weight(500).tracking(0.01))",
    ] {
        assert!(rust.contains(call), "{call}: {rust}");
    }
}

#[test]
fn the_roles_are_written_listed_by_key_and_carried_in_every_form() {
    let theme = agra().with_roles(roles()).unwrap();
    let css = theme.css().unwrap();
    for property in [
        "--nav-fg:light-dark(#3d3d3a,#d6d6d2)",
        "--nav-fg-current:light-dark(#0a0a0a,#ffffff)",
        "--crumb-sep:light-dark(#c4c4bf,#4a4a47)",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
    for name in ["nav-fg", "nav-fg-current", "crumb-sep"] {
        assert!(!agra().css().unwrap().contains(name), "{name}");
    }
    // With the inverse surface's parts too, whose keys come between the plain roles', the short
    // form lists every role by key, so the one spelling reads back.
    let both = agra()
        .with_roles(
            roles().inverse(
                Inverse::new()
                    .surface(Rgb::hex(0x0a0a0a), Rgb::hex(0xffffff))
                    .text(Rgb::hex(0xffffff), Rgb::hex(0x0a0a0a)),
            ),
        )
        .unwrap();
    let form = both.short_form();
    let at = form.find("-r").expect("the roles' group");
    let keys: Vec<char> = form.as_bytes()[at + 2..]
        .chunks(13)
        .map(|chunk| chunk[0] as char)
        .collect();
    assert_eq!(keys, ['h', 'k', 'm', 'n', 'o'], "{form}");
    let back = Theme::from_short_form(form).unwrap();
    assert_eq!(back.roles(), both.roles());
    let stored = Theme::from_json(&both.to_json()).unwrap();
    assert_eq!(stored.roles(), both.roles());
    let rust = both.to_rust("navree::ui");
    for call in [
        ".nav_text(rgb(0x3d3d3a), rgb(0xd6d6d2))",
        ".nav_text_current(rgb(0x0a0a0a), rgb(0xffffff))",
        ".breadcrumb_separator(rgb(0xc4c4bf), rgb(0x4a4a47))",
    ] {
        assert!(rust.contains(call), "{call}: {rust}");
    }
    // The short form of a theme with only the roles the toolkit had is as it was.
    let old = agra()
        .with_roles(Roles::new().card(Rgb::hex(0xffffff), Rgb::hex(0x121212)))
        .unwrap();
    assert!(
        old.short_form().contains("-raffffff121212"),
        "{}",
        old.short_form()
    );
}

#[test]
fn a_link_text_that_fails_contrast_is_refused_and_a_faint_separator_is_not() {
    let rgb = Rgb::hex;
    let faint = agra().with_roles(Roles::new().nav_text(rgb(0xcccccc), rgb(0xd6d6d2)));
    let errors = format!("{:?}", faint.unwrap_err());
    assert!(errors.contains("nav-fg"), "{errors}");
    let current = agra().with_roles(Roles::new().nav_text_current(rgb(0xdddddd), rgb(0xffffff)));
    assert!(format!("{:?}", current.unwrap_err()).contains("nav-fg-current"));
    // A separator is a mark with no meaning of its own: it may be as faint as a rule.
    let separator =
        agra().with_roles(Roles::new().breadcrumb_separator(rgb(0xeeeeee), rgb(0x1a1a1a)));
    assert!(separator.is_ok());
}

#[test]
fn the_sheets_read_each_value_with_the_toolkits_own_behind_it() {
    let shell = source("styles/40-shell.css");
    for read in [
        "height:var(--sidebar-label-h,2rem);padding:0 var(--sidebar-item-px,.5rem) var(--sidebar-label-pb,0)",
        "font-size:var(--text-sidebar-label-size,12px);font-weight:var(--text-sidebar-label-weight)",
        "gap:var(--sidebar-item-gap,.5rem);height:var(--sidebar-item-h,2rem);padding:0 var(--sidebar-item-px,.5rem)",
        "color:var(--nav-fg,var(--fg-2))",
        ":is([data-slot=sidebar-item],[data-slot=sidebar-sub-item])[aria-current=page]{color:var(--nav-fg-current,var(--fg))}",
        "gap:var(--sidebar-user-gap,.5rem);width:100%;height:var(--sidebar-user-h,auto);padding:.25rem var(--sidebar-user-px,.25rem)",
    ] {
        assert!(shell.contains(read), "{read}");
    }
    assert!(
        source("styles/20-display.css")
            .contains("content:\"/\";color:var(--crumb-sep,var(--fg-3))")
    );
    let parts = source("styles/41-shell-parts.css");
    for read in [
        "[data-slot=sidebar-footer-slot] [data-slot=card]{border-radius:var(--radius-sidebar-card,var(--radius-card,var(--radius-lg)))}",
        "[data-slot=sidebar-footer-slot] [data-slot=card-content]{padding:var(--sidebar-card-pad,var(--card-pad,1rem))}",
    ] {
        assert!(parts.contains(read), "{read}");
    }
    let looks = source("styles/39-looks.css");
    for read in [
        "[data-slot=button-group][data-variant=segmented][data-flat] > [data-slot=button][aria-current]{border-color:transparent}",
        "min-height:calc(var(--segment-h) - .375rem);max-height:calc(var(--segment-h) - .375rem)",
        "font-size:var(--text-segment-size,var(--text-button-size,14px))",
    ] {
        assert!(looks.contains(read), "{read}");
    }
}

#[test]
fn a_flat_segmented_group_is_a_flag_and_links_the_looks_sheet() {
    let group = |flat: bool| {
        let group = ButtonGroup::new("Mode").segmented().children((
            Button::new("Mine").href("/m").current(true),
            Button::new("Team").href("/t"),
        ));
        if flat { group.flat() } else { group }
    };
    let plain = render(&group(false).into());
    let flat = render(&group(true).into());
    assert!(!plain.contains("data-flat"), "{plain}");
    assert!(flat.contains(r#" data-flat"#), "{flat}");
    assert_eq!(flat.replace(" data-flat", ""), plain);
    // Alone, it still links the sheet its rule is in.
    let alone = View::new("x")
        .body(
            ButtonGroup::new("Mode")
                .flat()
                .children(Button::new("Mine")),
        )
        .to_html();
    assert!(alone.contains("looks-"), "{alone}");
    let _ = Uses::LOOKS;
}

#[test]
fn values_out_of_range_are_refused_by_name() {
    let refused = agra().with_shape(
        Shape::new()
            .sizes(
                Sizes::new().segment_height(20).sidebar(
                    SidebarSizes::new()
                        .label_height(8)
                        .user_height(100)
                        .item_gap(33),
                ),
            )
            .corners(Corners::new().sidebar_card(Corner::Px(40))),
    );
    let text = format!("{:?}", refused.unwrap_err());
    for name in [
        "segment-h",
        "sidebar-label-h",
        "sidebar-user-h",
        "sidebar-item-gap",
        "radius-sidebar-card",
    ] {
        assert!(text.contains(name), "{name}: {text}");
    }
}
