//! Two-line table cells (`TableCell::lines`, `CellLines`, `CellWriter::lines`,
//! `DescribedCell::lines`) and regression checks for single-line tables.

use navree_ui::described::{ColumnSpec, DescribedCell, DescribedRow, DescribedTable};
use navree_ui::table::{CellLines, CellValue, CellWriter, ColumnValue, ValueKind};
use navree_ui::{
    DataTable, Table, TableCell, TableHead, TableQuery, TableRow, TableRowEl, Uses, View, render,
};

#[derive(Clone, TableRow)]
struct Contact {
    #[col(skip)]
    id: i64,
    #[col(link = "/contacts/{id}")]
    person: CellLines,
    #[col(cell = role_cell)]
    role: String,
    city: String,
}

fn role_cell(row: &Contact) -> CellLines {
    CellLines::new(&row.role, &row.city)
}

#[derive(Clone)]
struct CustomPair(&'static str, &'static str);

impl ColumnValue for CustomPair {
    const KIND: ValueKind = ValueKind::Text;
}

impl CellValue for CustomPair {
    fn write_cell(&self, out: &mut CellWriter<'_>) {
        out.lines(self.0, self.1);
    }

    fn write_text(&self, out: &mut String) {
        out.push_str(self.0);
        out.push_str(" · ");
        out.push_str(self.1);
    }
}

#[test]
fn plain_table_cell_lines_renders_slots_escapes_and_links_looks() {
    let table = Table::new()
        .head((TableHead::new("Contact"), TableHead::new("Stage")))
        .rows(TableRowEl::new((
            TableCell::lines("Ananya <Sharma>", "ananya@acme.test"),
            TableCell::new("Active"),
        )));
    let view = View::new("Contacts").body(table);
    assert!(view.uses().has(Uses::LOOKS));
    assert!(!view.uses().has(Uses::TABLE));
    let html = view.to_html();
    assert!(
        html.contains(concat!(
            r#"<td><span data-slot="cell-lines">"#,
            r#"<span data-slot="cell-main">Ananya &lt;Sharma&gt;</span>"#,
            r#"<span data-slot="cell-sub">ananya@acme.test</span>"#,
            "</span></td>"
        )),
        "{html}"
    );

    // A plain table without `TableCell::lines` stays unchanged and does not link LOOKS.
    let plain = View::new("Plain").body(
        Table::new()
            .head(TableHead::new("Contact"))
            .rows(TableRowEl::new(TableCell::new("Ananya Sharma"))),
    );
    assert!(!plain.uses().has(Uses::LOOKS));
    assert!(!plain.to_html().contains("cell-lines"));
}

#[test]
fn data_table_renders_two_line_cells_through_cell_lines_and_cell_writer() {
    let rows = vec![Contact {
        id: 7,
        person: CellLines::new("Ananya Sharma", "ananya@acme.test"),
        role: "VP Operations".to_owned(),
        city: "Mumbai".to_owned(),
    }];
    let query = TableQuery::<Contact>::parse("/contacts", "");
    let html = render(&DataTable::new("contacts", &query, &rows).into());
    // Linked CellLines field renders valid `<span>` inside `<a>`.
    assert!(
        html.contains(concat!(
            r#"<a href="/contacts/7">"#,
            r#"<span data-slot="cell-lines">"#,
            r#"<span data-slot="cell-main"><bdi>Ananya Sharma</bdi></span>"#,
            r#"<span data-slot="cell-sub"><bdi>ananya@acme.test</bdi></span>"#,
            "</span></a>"
        )),
        "{html}"
    );
    // `#[col(cell = ...)]` returning `CellLines` renders the same structure.
    assert!(
        html.contains(concat!(
            r#"<span data-slot="cell-lines">"#,
            r#"<span data-slot="cell-main"><bdi>VP Operations</bdi></span>"#,
            r#"<span data-slot="cell-sub"><bdi>Mumbai</bdi></span>"#,
            "</span>"
        )),
        "{html}"
    );

    // Custom CellValue using `CellWriter::lines`.
    #[derive(Clone, TableRow)]
    struct CustomRow {
        #[col(skip)]
        id: i64,
        pair: CustomPair,
    }
    let custom_rows = vec![CustomRow {
        id: 1,
        pair: CustomPair("<b>Main</b>", "Sub & Co"),
    }];
    let custom_q = TableQuery::<CustomRow>::parse("/custom", "");
    let custom_html = render(&DataTable::new("custom", &custom_q, &custom_rows).into());
    assert!(
        custom_html.contains(
            r#"<span data-slot="cell-main"><bdi>&lt;b&gt;Main&lt;/b&gt;</bdi></span><span data-slot="cell-sub"><bdi>Sub &amp; Co</bdi></span>"#
        ),
        "{custom_html}"
    );
}

#[test]
fn described_table_supports_two_line_cells() {
    let spec = DescribedTable::new().column(ColumnSpec::new("contact", "Contact"));
    let query = spec.query("/contacts", "");
    let rows = vec![DescribedRow::new(
        "c1",
        vec![DescribedCell::lines("Kabir Bedi", "kabir@example.com")],
    )];
    let html = render(&DataTable::new("contacts", &query, &rows).into());
    assert!(
        html.contains(r#"<span data-slot="cell-main"><bdi>Kabir Bedi</bdi></span>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="cell-sub"><bdi>kabir@example.com</bdi></span>"#),
        "{html}"
    );
}

#[test]
fn table_stylesheet_styles_cell_lines_with_caption_step_and_ellipsis() {
    let css = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/25-table.css"),
    )
    .unwrap();
    for needle in [
        "[data-slot=cell-lines]",
        "[data-slot=cell-main],[data-slot=cell-sub]",
        "text-overflow:ellipsis",
        "[data-slot=cell-sub]{color:var(--fg-2)",
        "--text-caption-size",
    ] {
        assert!(css.contains(needle), "missing `{needle}` in 25-table.css");
    }
}
