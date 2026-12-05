//! A theme's values for a record page's parts and for tabs: their colours (`RecordRoles`,
//! `TabRoles`), sizes (`RecordSizes`, `TabSizes`), corners (`Corners::tab_count`,
//! `Corners::tag`) and kinds of text. Each is written as a custom property the stylesheet reads
//! with the toolkit's own value behind it, carried by the short form, the stored theme and the
//! Rust export, and checked; a theme that sets none writes none.

use navree_ui::theme::{
    Corner, Corners, ImportError, RecordRoles, RecordSizes, Rgb, Roles, Shape, Sizes, TabRoles,
    TabSizes, TextStyle, Theme, ThemeId, TypeScale,
};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

/// The toolkit's stylesheet sources: the ones every page loads and each module's own.
fn sources() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles");
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&root)
        .unwrap()
        .chain(std::fs::read_dir(root.join("extra")).unwrap())
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "css"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap().replace("\r\n", "\n"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn shape() -> Shape {
    let text = TextStyle::px(13).line(1.4).weight(600).tracking(0.01);
    Shape::new()
        .corners(Corners::new().tab_count(Corner::Px(4)).tag(Corner::Pill))
        .type_scale(
            TypeScale::new()
                .tab(text)
                .tab_current(TextStyle::new().weight(700))
                .tab_count(TextStyle::px(11).line(1.45).weight(700))
                .record_meta(text)
                .step(text)
                .step_caption(TextStyle::px(11).line(1.27))
                .callout_title(text)
                .radial(text),
        )
        .sizes(
            Sizes::new()
                .record(
                    RecordSizes::new()
                        .gap(4)
                        .fact_gap_x(16)
                        .fact_gap_y(6)
                        .fact_height(20)
                        .step_mark(22)
                        .select_menu_width(160)
                        .pip(16)
                        .callout_icon(36)
                        .item_min_height(36)
                        .check_height(32)
                        .tag_height(22),
                )
                .tabs(
                    TabSizes::new()
                        .height(32)
                        .padding_x(10)
                        .gap(6)
                        .list_gap(4)
                        .line_inset(0)
                        .count_height(16)
                        .count_padding_x(4),
                ),
        )
}

fn roles() -> Roles {
    let orange = (Rgb::hex(0xe66301), Rgb::hex(0xff9a4d));
    Roles::new()
        .record(
            RecordRoles::new()
                .avatar_ring(orange.0, orange.1)
                .success_mark(Rgb::hex(0x18ba92), Rgb::hex(0x2dd4a7))
                .steps_fill(Rgb::hex(0xf7f7f8), Rgb::hex(0x18171c))
                .fact_text(Rgb::hex(0x55535c), Rgb::hex(0xb4b2bb))
                .fact_icon(Rgb::hex(0x8e8c94), Rgb::hex(0x77757e))
                .pip_lit(Rgb::hex(0xff8a33), Rgb::hex(0xff9a4d))
                .pip_empty(Rgb::hex(0x8e8c94), Rgb::hex(0x55535c)),
        )
        .tabs(
            TabRoles::new()
                .text(Rgb::hex(0x2a2830), Rgb::hex(0xe4e3e8))
                .hover_text(Rgb::hex(0x2a2830), Rgb::hex(0xe4e3e8))
                .current_text(Rgb::hex(0x0d0c10), Rgb::hex(0xffffff))
                .current_line(orange.0, orange.1)
                .hover_line(Rgb::hex(0xc9c8ce), Rgb::hex(0x3a3940))
                .count_fill(Rgb::hex(0xffe2cc), Rgb::hex(0x4a2a12))
                .count_text(Rgb::hex(0xb83e0b), Rgb::hex(0xff9a4d))
                .current_count_fill(orange.0, orange.0)
                .current_count_text(Rgb::hex(0xffffff), Rgb::hex(0xffffff)),
        )
}

fn themed() -> Theme {
    agra()
        .with_shape(shape())
        .unwrap()
        .with_roles(roles())
        .unwrap()
}

/// The custom properties the theme's block sets, with their values.
fn said(theme: &Theme) -> Vec<(String, String)> {
    let css = theme.css().unwrap();
    let plain = agra().css().unwrap();
    let block = css
        .lines()
        .find(|line| line.starts_with(&format!(":where([data-theme={}]){{", theme.key())))
        .unwrap();
    let body = &block[block.find('{').unwrap() + 1..block.len() - 1];
    body.split(';')
        .filter_map(|decl| decl.split_once(':'))
        .filter(|(name, _)| {
            !plain.contains(&format!(";{name}:")) && !plain.contains(&format!("{{{name}:"))
        })
        .map(|(name, value)| (name.trim_start_matches("--").to_owned(), value.to_owned()))
        .collect()
}

#[test]
fn every_value_is_written_and_read_by_the_stylesheet() {
    let theme = themed();
    let names = said(&theme);
    // 2 corners; 8 kinds of text: 4 values for each of five, the open tab's weight, 3 of the
    // count's and 2 of a step's caption; 18 sizes and 16 colours.
    assert_eq!(names.len(), 2 + (5 * 4 + 1 + 3 + 2) + 18 + 16, "{names:?}");
    let css = sources();
    for (name, _) in &names {
        assert!(
            css.contains(&format!("var(--{name}")),
            "{name} is read by no rule"
        );
    }
    let written = theme.css().unwrap();
    for property in [
        "--radius-tab-count:4px",
        "--radius-tag:999px",
        "--text-tab-current-weight:700",
        "--record-meta-gap-x:16px",
        "--select-menu-w:160px",
        "--tab-line-inset:0px",
        "--tab-count-h:16px",
        "--avatar-ring:light-dark(#e66301,#ff9a4d)",
        "--tab-current-count:#e66301",
    ] {
        assert!(written.contains(property), "{property}: {written}");
    }
}

#[test]
fn each_value_is_read_with_the_toolkits_own_behind_it() {
    let css = sources();
    for (name, fallback) in [
        ("radius-tab-count", "var(--radius-badge,var(--radius)))"),
        ("radius-tag", "var(--radius-badge,var(--radius)))"),
        ("record-gap", ".375rem)"),
        ("record-meta-gap-y", ".25rem)"),
        ("step-mark", "1.5rem)"),
        ("select-menu-w", "9rem)"),
        ("pip", "14px)"),
        ("callout-icon", "2rem)"),
        ("item-min-h", "2.25rem)"),
        ("check-h", "1.875rem)"),
        ("tag-h", "1.25rem)"),
        ("tab-h", "2.25rem)"),
        ("tab-list-gap", ".125rem)"),
        ("tab-count-px", ".3125rem)"),
        ("avatar-ring", "var(--accent))"),
        ("success-mark", "var(--success))"),
        ("record-steps", "var(--ink-2))"),
        ("record-meta", "var(--fg-2))"),
        ("pip-empty", "var(--fg-3))"),
        ("tab-fg", "var(--fg-2))"),
        ("tab-count", "var(--ink-3))"),
        ("text-record-meta-size", "12px)"),
        ("text-callout-title-size", "14px)"),
    ] {
        assert!(
            css.contains(&format!("var(--{name},{fallback}")),
            "{name} falls back to {fallback}"
        );
    }
}

#[test]
fn a_theme_that_sets_none_of_them_writes_none() {
    let plain = agra().css().unwrap();
    for name in [
        "--radius-tab-count",
        "--radius-tag",
        "--text-tab-",
        "--record-meta",
        "--tab-h",
        "--step-mark",
        "--avatar-ring",
        "--success-mark",
        "--tab-count",
    ] {
        assert!(!plain.contains(name), "{name}");
    }
}

#[test]
fn the_short_form_the_stored_theme_and_the_rust_export_carry_them() {
    let theme = themed();
    let form = theme.short_form();
    assert!(form.contains("-v"), "the third type group: {form}");
    assert!(form.contains("-d"), "the record sizes group: {form}");
    let back = Theme::from_short_form(form).unwrap();
    assert_eq!(back.shape(), theme.shape());
    assert_eq!(back.roles(), theme.roles());
    assert_eq!(back.short_form(), form);
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    assert_eq!(stored.roles(), theme.roles());
    let rust = theme.to_rust("navree::ui");
    for call in [
        ".tab_count(Corner::Px(4))",
        ".tag(Corner::Pill)",
        ".record(RecordSizes::new().gap(4)",
        ".tabs(TabSizes::new().height(32)",
        ".record(RecordRoles::new()",
        ".tabs(TabRoles::new()",
        ".callout_title(",
    ] {
        assert!(rust.contains(call), "{call}: {rust}");
    }
}

#[test]
fn a_value_out_of_range_is_refused_by_its_name() {
    for (sizes, name, rule) in [
        (
            Sizes::new().record(RecordSizes::new().select_menu_width(40)),
            "select-menu-w",
            "This takes 64 to 480 px.",
        ),
        (
            Sizes::new().tabs(TabSizes::new().count_height(40)),
            "tab-count-h",
            "This takes 12 to 32 px.",
        ),
    ] {
        match agra().with_shape(Shape::new().sizes(sizes)) {
            Err(ImportError::Fields(fields)) => {
                assert_eq!(fields, vec![(name.to_owned(), rule.to_owned())]);
            }
            other => panic!("{name}: {other:?}"),
        }
    }
}

#[test]
fn tab_text_and_a_records_facts_that_fall_short_are_refused() {
    let faint = Rgb::hex(0xd4d4d4);
    let refused = |roles: Roles| match agra().with_roles(roles) {
        Err(ImportError::Fields(fields)) => {
            fields.into_iter().map(|(name, _)| name).collect::<Vec<_>>()
        }
        other => panic!("{other:?}"),
    };
    assert!(
        refused(Roles::new().tabs(TabRoles::new().text(faint, Rgb::hex(0x2a2a2a))))
            .iter()
            .any(|name| name.contains("tab-fg"))
    );
    assert!(
        refused(Roles::new().record(RecordRoles::new().fact_text(faint, Rgb::hex(0x2a2a2a))))
            .iter()
            .any(|name| name.contains("record-meta"))
    );
    assert!(
        refused(
            Roles::new().tabs(
                TabRoles::new()
                    .count_fill(Rgb::hex(0xffffff), Rgb::hex(0x000000))
                    .count_text(Rgb::hex(0xeeeeee), Rgb::hex(0x111111))
            )
        )
        .iter()
        .any(|name| name.contains("tab-count"))
    );
    // A count's figures need 3:1: white on a design's brand orange is a design's own choice.
    assert!(agra().with_roles(roles()).is_ok());
}
