//! The looks of `CodeBlock`: no header bar with a copy button over the corner, wrapped lines,
//! plain text with no token colours, and a copy button with a word on it. A block that asks for
//! none of them is held as it was drawn before they existed.

use navree_ui::{CodeBlock, Uses, View, render};

fn html(block: CodeBlock) -> String {
    render(&block.into())
}

#[test]
fn a_block_that_asks_for_none_of_the_looks_is_drawn_as_before() {
    let plain = html(CodeBlock::new("sh", "navree dev"));
    assert_eq!(
        plain,
        r#"<div data-slot="code-block"><div data-slot="code-block-bar"><span data-slot="code-block-language">sh</span></div><pre tabindex="0"><code>navree dev</code></pre></div>"#
    );
    let copy = html(CodeBlock::new("sh", "navree dev").copy_button());
    assert!(
        copy.starts_with(
            r#"<div data-slot="code-block"><div data-slot="code-block-bar" data-ui-own>"#
        ),
        "{copy}"
    );
    assert!(copy.contains(r#"aria-label="Copy code""#), "{copy}");
    let inverse = html(CodeBlock::new("", "x").inverse());
    assert_eq!(
        inverse,
        r#"<div data-slot="code-block" data-inverse><pre tabindex="0"><code>x</code></pre></div>"#
    );
    for out in [&plain, &copy, &inverse] {
        assert!(
            !out.contains("data-bare") && !out.contains("data-wrap"),
            "{out}"
        );
    }
}

#[test]
fn a_block_with_no_bar_has_no_bar_and_no_language_and_its_button_over_the_corner() {
    let out = html(CodeBlock::new("sh", "navree dev").without_bar());
    assert_eq!(
        out,
        r#"<div data-slot="code-block" data-bare><pre tabindex="0"><code>navree dev</code></pre></div>"#
    );
    let copy = html(
        CodeBlock::new("sh", "navree dev")
            .copy_text("Copy")
            .without_bar(),
    );
    assert!(
        !copy.contains("code-block-bar") && !copy.contains("code-block-language"),
        "{copy}"
    );
    // The button sits in a part of the toolkit's own, before the code, so it works in stored text.
    assert!(
        copy.contains(r#"<div data-slot="code-block-copy" data-ui-own><button"#),
        "{copy}"
    );
    assert!(
        copy.find("code-block-copy").unwrap() < copy.find("<pre").unwrap(),
        "{copy}"
    );
}

#[test]
fn a_copy_button_with_a_word_shows_it_and_is_named_by_the_labels() {
    let out = html(CodeBlock::new("sh", "navree dev").copy_text("Copy"));
    assert!(out.contains(">Copy</button>"), "{out}");
    assert!(out.contains(r#"aria-label="Copy code""#), "{out}");
    assert!(
        !out.contains("<svg"),
        "no icon in a button with a word: {out}"
    );
    // A block too long to copy has no button, as before.
    let long = "x".repeat(20_000);
    assert!(!html(CodeBlock::new("sh", long).copy_text("Copy")).contains("Copy</button>"));
}

#[test]
fn wrapped_and_plain_blocks_say_so_and_plain_text_has_no_tokens() {
    let wrapped = html(CodeBlock::new("rust", "let total = 42;").wrap());
    assert!(
        wrapped.starts_with(r#"<div data-slot="code-block" data-wrap>"#),
        "{wrapped}"
    );
    assert!(
        wrapped.contains(r#"<span data-t="k">let</span>"#),
        "{wrapped}"
    );
    let plain = html(CodeBlock::new("rust", "let total = 42;").plain());
    assert!(!plain.contains("data-t="), "{plain}");
    assert!(plain.contains("<code>let total = 42;</code>"), "{plain}");
    // The language is still named in the bar, and a plain text is escaped as any is.
    assert!(plain.contains(">rust</span>"), "{plain}");
    assert!(html(CodeBlock::new("", "<b>").plain()).contains("&lt;b&gt;"));
}

#[test]
fn the_page_links_the_markdown_sheet_for_each_look() {
    for block in [
        CodeBlock::new("sh", "x").without_bar(),
        CodeBlock::new("sh", "x").wrap(),
        CodeBlock::new("sh", "x").plain(),
        CodeBlock::new("sh", "x").copy_text("Copy"),
    ] {
        assert!(View::new("x").body(block).uses().has(Uses::MARKDOWN));
    }
}
