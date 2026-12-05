//! FileRows: files as rows in one bordered box, each a link to open it with its name and size,
//! and an icon button to download it.

use super::actions::{Button, ButtonVariant};
use super::{Size, icon, root_methods};
use crate::html::Href;
use crate::icons::{self, Icon};
use crate::node::{Element, Node, Uses, el, into_node};

/// A list of files as rows: each a link that opens the file, led by an icon for its type, with
/// its name and its size, then a button that downloads it. The rows share one border with a
/// line between them, as the files of an activity entry are drawn.
///
/// ```
/// use navree_ui::{FileRows, render};
///
/// let files = FileRows::new("Uploaded documents")
///     .file("IELTS TRF.pdf", "840 KB", "/files/31", "Download IELTS TRF.pdf");
/// let html = render(&files.into());
/// assert!(html.starts_with(r#"<ul data-slot="file-rows" aria-label="Uploaded documents">"#));
/// assert!(html.contains(r#"<span data-slot="file-row-name">IELTS TRF.pdf</span>"#));
/// assert!(html.contains(r#"aria-label="Download IELTS TRF.pdf""#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct FileRows {
    el: Element,
    files: Vec<Node>,
}

impl FileRows {
    /// No files yet, the list labelled `label` for assistive technology.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            el: el("ul")
                .slot("file-rows")
                .attr("aria-label", label.into())
                .uses(Uses::ACTIVITY_CARDS),
            files: Vec::new(),
        }
    }

    /// Adds the file `name`, `size` as people read it ("840 KB"), at `href`, with
    /// `download_label` naming its download button ("Download IELTS TRF.pdf"). The icon
    /// follows the name's extension.
    pub fn file(
        mut self,
        name: impl Into<String>,
        size: impl Into<String>,
        href: impl Into<Href>,
        download_label: impl Into<String>,
    ) -> Self {
        let name = name.into();
        let href = href.into();
        let open = el("a").slot("file-row-link").href(href.clone()).children((
            icon(kind_of(&name)),
            el("span").slot("file-row-name").child(name),
            el("span").slot("file-row-size").child(size.into()),
        ));
        let download = Button::icon_only(icons::DOWNLOAD, download_label)
            .variant(ButtonVariant::Ghost)
            .size(Size::Sm)
            .href(href)
            .attr("download", "");
        self.files
            .push(el("li").slot("file-row").children((open, download)).into());
        self
    }

    fn into_node(self) -> Node {
        self.el.children(self.files).into()
    }
}

/// The icon for a file named `name`, by its extension.
fn kind_of(name: &str) -> Icon {
    let extension = name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" => icons::FILE_TEXT,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "svg" | "heic" => icons::FILE_IMAGE,
        "xls" | "xlsx" | "ods" | "csv" | "tsv" => icons::FILE_SPREADSHEET,
        "zip" | "rar" | "7z" | "gz" | "tar" => icons::FILE_ARCHIVE,
        "mp3" | "wav" | "m4a" | "ogg" | "aac" | "flac" => icons::FILE_MUSIC,
        "mp4" | "mov" | "webm" | "mkv" | "avi" => icons::FILE_VIDEO_CAMERA,
        _ => icons::FILE,
    }
}

root_methods!(FileRows);
into_node!(FileRows);
