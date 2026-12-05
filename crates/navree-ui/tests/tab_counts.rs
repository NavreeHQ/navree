//! Tabs' counts and sizes read the theme: the open tab's count in its own colours, and every
//! size, colour and type of a tab a value of the theme with today's behind it.

use navree_ui::assets;
use navree_ui::{Tab, Tabs, TabsVariant, render};

#[test]
fn the_open_tabs_count_is_inside_the_selected_tab() {
    let html = render(
        &Tabs::new("lead", "Lead sections")
            .variant(TabsVariant::Underline)
            .tab(Tab::new("activity", "Activity").count("24"))
            .tab(Tab::new("details", "Details"))
            .tab(Tab::new("documents", "Documents").count("6"))
            .active("activity")
            .into(),
    );
    let selected = html.find(r#"aria-selected="true""#).expect("the open tab");
    let count = html
        .find(r#"<span data-slot="tab-count">24</span>"#)
        .expect("its count");
    assert!(selected < count, "{html}");
    assert!(
        html.contains(r#"<span data-slot="tab-count">6</span>"#),
        "{html}"
    );
}

#[test]
fn the_menus_sheet_reads_every_tab_value_from_the_theme_with_todays_behind_it() {
    let css = String::from_utf8(assets::get("menus-styles").unwrap().bytes.to_vec()).unwrap();
    for read in [
        "var(--tab-h,2.25rem)",
        "var(--tab-px,.75rem)",
        "var(--tab-gap,.5rem)",
        "var(--tab-list-gap,.125rem)",
        "var(--tab-line-inset,.75rem)",
        "var(--tab-fg,var(--fg-2))",
        "var(--tab-hover-fg,var(--fg))",
        "var(--tab-current-fg,var(--fg))",
        "var(--tab-line,var(--fg))",
        "var(--tab-hover-line,var(--line-3))",
        "var(--tab-count-h,1.125rem)",
        "var(--tab-count-px,.3125rem)",
        "var(--radius-tab-count,var(--radius-badge,var(--radius)))",
        "var(--tab-count,var(--ink-3))",
        "var(--tab-count-fg,var(--fg-2))",
        "var(--tab-current-count,var(--tab-count,var(--ink-3)))",
        "var(--tab-current-count-fg,var(--tab-count-fg,var(--fg-2)))",
        "var(--text-tab-size,14px)",
        "var(--text-tab-current-weight,var(--text-tab-weight,500))",
        "var(--text-tab-count-size,12px)",
    ] {
        assert!(css.contains(read), "{read}");
    }
}
