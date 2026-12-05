//! File rows: one row per file with an icon for its type, its name and size, and a download
//! button; escaping, refused links, the sheet a page links and its theme parameters.

use navree_ui::{FileRows, Uses, View, render};

#[test]
fn each_file_is_a_row_with_a_link_and_a_download_button() {
    let html = render(
        &FileRows::new("Uploaded documents")
            .file(
                "IELTS TRF.pdf",
                "840 KB",
                "/files/31",
                "Download IELTS TRF.pdf",
            )
            .file("Photo.JPG", "2 MB", "/files/32", "Download Photo.JPG")
            .into(),
    );
    assert!(
        html.starts_with(r#"<ul data-slot="file-rows" aria-label="Uploaded documents"><li data-slot="file-row"><a data-slot="file-row-link" href="/files/31"><svg data-slot="icon""#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="file-row-name">IELTS TRF.pdf</span><span data-slot="file-row-size">840 KB</span></a>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<a data-slot="button" data-icon-only download="" data-variant="ghost" data-size="sm" aria-label="Download IELTS TRF.pdf" href="/files/31">"#),
        "{html}"
    );
    assert_eq!(html.matches(r#"<li data-slot="file-row">"#).count(), 2);
    assert!(html.ends_with("</a></li></ul>"), "{html}");
}

#[test]
fn a_files_icon_follows_its_extension() {
    let icon_of = |name: &str| {
        let html = render(
            &FileRows::new("Files")
                .file(name, "1 KB", "/f", "Download")
                .into(),
        );
        let start = html.find("<svg").unwrap();
        html[start..html.find("</svg>").unwrap()].to_owned()
    };
    assert_eq!(icon_of("a.pdf"), icon_of("b.DOCX"));
    assert_eq!(icon_of("a.png"), icon_of("b.jpeg"));
    assert_ne!(icon_of("a.pdf"), icon_of("a.png"));
    assert_ne!(icon_of("a.xlsx"), icon_of("a.pdf"));
    assert_eq!(icon_of("README"), icon_of("archive.unknown"));
}

#[test]
fn names_are_escaped_and_a_refused_link_goes_nowhere() {
    let html = render(
        &FileRows::new("Files <all>")
            .file(
                "<b>x</b>.pdf",
                "1 KB",
                "javascript:alert(1)",
                "Download <b>",
            )
            .into(),
    );
    assert!(html.contains(r#"aria-label="Files &lt;all&gt;""#), "{html}");
    assert!(html.contains("&lt;b&gt;x&lt;/b&gt;.pdf"), "{html}");
    assert!(!html.contains("javascript:"), "{html}");
    assert_eq!(html.matches(r##"href="#""##).count(), 2, "{html}");
}

#[test]
fn file_rows_link_the_activity_sheet_and_no_script_and_read_the_theme() {
    let page = View::new("Files").body(FileRows::new("Files").file("a.pdf", "1 KB", "/a", "Get"));
    assert!(page.uses().has(Uses::ACTIVITY_CARDS));
    assert!(!page.to_html().contains("<script"));
    let css = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/extra/activity-cards.css"),
    )
    .unwrap();
    for needle in [
        "[data-slot=file-rows]",
        "--activity-files-line,var(--line-2)",
        "--activity-card-line,var(--line)",
        "--activity-file-hover,var(--ink-2)",
        "--activity-file-h,32px",
        "--radius-activity-inset,var(--radius)",
    ] {
        assert!(css.contains(needle), "missing `{needle}`");
    }
}
