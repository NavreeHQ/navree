//! A small HTML scanner and the [`Link`] and [`Form`] extractors behind
//! [`TestResponse::links`](crate::TestResponse::links) and
//! [`TestResponse::forms`](crate::TestResponse::forms).
//!
//! This scanner is written for well-formed HTML, which is what Navree emits:
//! start and end tags, double-quoted, single-quoted and bare attributes,
//! ASCII case-insensitive tag and attribute names, comments, `<script>` and
//! `<style>` raw-text bodies, `<textarea>` text, and the standard HTML
//! character references (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`,
//! `&nbsp;`, and decimal or hexadecimal numeric references). It does not
//! implement full browser error recovery for malformed markup.

/// A link (`<a href="...">`) found in an HTML response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The `href` attribute, with HTML character references decoded.
    pub href: String,
    /// The link's text: nested tags dropped, character references decoded, and
    /// runs of whitespace collapsed to a single space.
    pub text: String,
}

/// A `<form>` found in an HTML response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    /// The HTTP method in upper case (`GET` when the attribute is absent or
    /// empty).
    pub method: String,
    /// The `action` attribute as written, with HTML character references
    /// decoded (empty when absent).
    pub action: String,
    /// The form's controls as `(name, value)` pairs in document order: every
    /// named `input` (excluding unchecked checkboxes and radios), `select`
    /// (its selected option, else the first), `textarea`, and named
    /// `button[type=submit]`.
    pub fields: Vec<(String, String)>,
}

impl Form {
    /// The value of the first field named `name`, if present.
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, value)| value.as_str())
    }
}

/// A scanned start tag with lower-cased tag and attribute names.
#[derive(Debug, PartialEq, Eq)]
struct StartTag {
    name: String,
    attrs: Vec<(String, String)>,
    self_closing: bool,
}

impl StartTag {
    /// The first value of attribute `name` (lower-case), if present.
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    /// Whether attribute `name` (lower-case) is present.
    fn has_attr(&self, name: &str) -> bool {
        self.attrs.iter().any(|(k, _)| k == name)
    }
}

/// One token from the HTML scanner.
#[derive(Debug, PartialEq, Eq)]
enum Token {
    Start(StartTag),
    End(String),
    Text(String),
}

/// Scans well-formed HTML into start tags, end tags and decoded text tokens,
/// skipping comments, declarations, `<script>` and `<style>` bodies, and
/// reading `<textarea>` bodies as character data rather than markup.
struct Scanner<'a> {
    input: &'a str,
    bytes: &'a [u8],
    pos: usize,
    /// When set, the next call consumes raw text up to `</textarea>` (RCDATA)
    /// and emits it as a `Text` token (followed by the `End("textarea")` token
    /// on the next call).
    pending_textarea: bool,
}

impl<'a> Scanner<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input,
            bytes: input.as_bytes(),
            pos: 0,
            pending_textarea: false,
        }
    }

    fn next_token(&mut self) -> Option<Token> {
        if self.pending_textarea {
            self.pending_textarea = false;
            return Some(self.scan_textarea_body());
        }

        loop {
            if self.pos >= self.bytes.len() {
                return None;
            }
            if self.bytes[self.pos] != b'<' {
                return Some(Token::Text(self.scan_text()));
            }

            // Comment: `<!-- ... -->`
            if self.input[self.pos..].starts_with("<!--") {
                self.pos += 4;
                if let Some(end) = self.input[self.pos..].find("-->") {
                    self.pos += end + 3;
                } else {
                    self.pos = self.bytes.len();
                }
                continue;
            }

            // CDATA: `<![CDATA[ ... ]]>`
            if self.input[self.pos..].starts_with("<![CDATA[") {
                self.pos += 9;
                if let Some(end) = self.input[self.pos..].find("]]>") {
                    self.pos += end + 3;
                } else {
                    self.pos = self.bytes.len();
                }
                continue;
            }

            // Declaration (`<!DOCTYPE ...>`) or processing instruction (`<?...?>`)
            if matches!(self.bytes.get(self.pos + 1), Some(b'!' | b'?')) {
                self.skip_to_gt();
                continue;
            }

            // End tag: `</name ...>`
            if self.bytes.get(self.pos + 1) == Some(&b'/') {
                if self
                    .bytes
                    .get(self.pos + 2)
                    .is_some_and(u8::is_ascii_alphabetic)
                {
                    return Some(self.scan_end_tag());
                }
                self.skip_to_gt();
                continue;
            }

            // Start tag: `<name ...>`
            if self
                .bytes
                .get(self.pos + 1)
                .is_some_and(u8::is_ascii_alphabetic)
            {
                let tag = self.scan_start_tag();
                if tag.name == "script" || tag.name == "style" {
                    if !tag.self_closing {
                        self.skip_raw_text_element(&tag.name);
                    }
                    continue;
                }
                if tag.name == "textarea" && !tag.self_closing {
                    self.pending_textarea = true;
                }
                return Some(Token::Start(tag));
            }

            // Bare `<` (e.g. `1 < 2`) is text.
            return Some(Token::Text(self.scan_text()));
        }
    }

    /// Reads text up to the next `<` (always consuming at least one byte when
    /// sitting on a stray `<`), decoding HTML character references.
    fn scan_text(&mut self) -> String {
        let start = self.pos;
        if self.bytes.get(self.pos) == Some(&b'<') {
            self.pos += 1;
        }
        while self.pos < self.bytes.len() && self.bytes[self.pos] != b'<' {
            self.pos += 1;
        }
        decode_entities(&self.input[start..self.pos])
    }

    /// Reads the raw body of a `<textarea>` up to (but not consuming) its
    /// matching `</textarea>` end tag, stripping at most one leading newline as
    /// HTML specifies and decoding character references.
    fn scan_textarea_body(&mut self) -> Token {
        let start = self.pos;
        let end = find_closing_tag(self.input, self.pos, "textarea").unwrap_or(self.bytes.len());
        self.pos = end;
        let mut raw = &self.input[start..end];
        if let Some(rest) = raw.strip_prefix("\r\n") {
            raw = rest;
        } else if let Some(rest) = raw.strip_prefix('\n') {
            raw = rest;
        }
        Token::Text(decode_entities(raw))
    }

    /// Skips the body and closing tag of a raw-text element (`script` or
    /// `style`).
    fn skip_raw_text_element(&mut self, tag: &str) {
        if let Some(close_start) = find_closing_tag(self.input, self.pos, tag) {
            self.pos = close_start;
            self.skip_to_gt();
        } else {
            self.pos = self.bytes.len();
        }
    }

    /// Advances past the next `>`, or to the end of input.
    fn skip_to_gt(&mut self) {
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            if b == b'>' {
                return;
            }
        }
    }

    /// Scans `</name ...>`.
    fn scan_end_tag(&mut self) -> Token {
        self.pos += 2; // skip `</`
        let name_start = self.pos;
        while self.pos < self.bytes.len()
            && !self.bytes[self.pos].is_ascii_whitespace()
            && self.bytes[self.pos] != b'>'
            && self.bytes[self.pos] != b'/'
        {
            self.pos += 1;
        }
        let name = self.input[name_start..self.pos].to_ascii_lowercase();
        self.skip_to_gt();
        Token::End(name)
    }

    /// Scans `<name attr="val" attr2='val' attr3=bare flag />`.
    fn scan_start_tag(&mut self) -> StartTag {
        self.pos += 1; // skip `<`
        let name_start = self.pos;
        while self.pos < self.bytes.len()
            && !self.bytes[self.pos].is_ascii_whitespace()
            && self.bytes[self.pos] != b'>'
            && self.bytes[self.pos] != b'/'
        {
            self.pos += 1;
        }
        let name = self.input[name_start..self.pos].to_ascii_lowercase();
        let mut attrs = Vec::new();
        let mut self_closing = false;

        loop {
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                break;
            }
            match self.bytes[self.pos] {
                b'>' => {
                    self.pos += 1;
                    break;
                }
                b'/' => {
                    self.pos += 1;
                    if self.bytes.get(self.pos) == Some(&b'>') {
                        self.pos += 1;
                        self_closing = true;
                        break;
                    }
                }
                _ => {
                    let attr_start = self.pos;
                    while self.pos < self.bytes.len()
                        && !self.bytes[self.pos].is_ascii_whitespace()
                        && !matches!(self.bytes[self.pos], b'=' | b'>' | b'/')
                    {
                        self.pos += 1;
                    }
                    if self.pos == attr_start {
                        // Stray `=`; skip to guarantee progress.
                        self.pos += 1;
                        continue;
                    }
                    let attr_name = self.input[attr_start..self.pos].to_ascii_lowercase();
                    self.skip_ws();
                    let attr_value = if self.bytes.get(self.pos) == Some(&b'=') {
                        self.pos += 1;
                        self.skip_ws();
                        self.scan_attr_value()
                    } else {
                        String::new()
                    };
                    attrs.push((attr_name, attr_value));
                }
            }
        }

        StartTag {
            name,
            attrs,
            self_closing,
        }
    }

    fn scan_attr_value(&mut self) -> String {
        if self.pos >= self.bytes.len() {
            return String::new();
        }
        let first = self.bytes[self.pos];
        if first == b'"' || first == b'\'' {
            self.pos += 1;
            let start = self.pos;
            while self.pos < self.bytes.len() && self.bytes[self.pos] != first {
                self.pos += 1;
            }
            let raw = &self.input[start..self.pos];
            if self.pos < self.bytes.len() {
                self.pos += 1; // closing quote
            }
            decode_entities(raw)
        } else {
            let start = self.pos;
            while self.pos < self.bytes.len()
                && !self.bytes[self.pos].is_ascii_whitespace()
                && self.bytes[self.pos] != b'>'
            {
                self.pos += 1;
            }
            decode_entities(&self.input[start..self.pos])
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
}

/// Finds the byte offset of `</{tag}` (ASCII case-insensitive) followed by
/// ASCII whitespace, `>`, `/` or end-of-input, starting at `from`.
fn find_closing_tag(input: &str, from: usize, tag: &str) -> Option<usize> {
    let bytes = input.as_bytes();
    let tag_len = tag.len();
    let mut i = from;
    while i + 2 + tag_len <= bytes.len() {
        if bytes[i] == b'<'
            && bytes[i + 1] == b'/'
            && bytes[i + 2..i + 2 + tag_len].eq_ignore_ascii_case(tag.as_bytes())
        {
            let after = bytes.get(i + 2 + tag_len).copied();
            if after.is_none_or(|b| b == b'>' || b == b'/' || b.is_ascii_whitespace()) {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// Decodes HTML character references in `input`: `&amp;`, `&lt;`, `&gt;`,
/// `&quot;`, `&apos;`, `&nbsp;`, decimal (`&#39;`), and hexadecimal
/// (`&#x27;`, `&#X27;`). Unknown or malformed references stay verbatim, and
/// decoded text is never scanned a second time.
pub(crate) fn decode_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_owned();
    }
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut plain_start = 0;

    while i < bytes.len() {
        if bytes[i] != b'&' {
            i += 1;
            continue;
        }
        if let Some((decoded, end)) = parse_entity(input, i) {
            out.push_str(&input[plain_start..i]);
            out.push(decoded);
            i = end;
            plain_start = end;
        } else {
            i += 1;
        }
    }
    out.push_str(&input[plain_start..]);
    out
}

/// Parses one character reference starting at the `&` at byte offset `start`.
/// Returns `(decoded_char, offset_after_semicolon)`.
fn parse_entity(input: &str, start: usize) -> Option<(char, usize)> {
    let bytes = input.as_bytes();
    // Cap lookahead so stray `&` in large text stays linear.
    let limit = (start + 16).min(bytes.len());
    let mut semi = None;
    let mut i = start + 1;
    while i < limit {
        match bytes[i] {
            b';' => {
                semi = Some(i);
                break;
            }
            b'&' | b'<' | b'>' => return None,
            b if b.is_ascii_whitespace() => return None,
            _ => i += 1,
        }
    }
    let semi = semi?;
    let body = &input[start + 1..semi];
    let decoded = if let Some(rest) = body.strip_prefix('#') {
        let code = if let Some(hex) = rest.strip_prefix(['x', 'X']) {
            if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            u32::from_str_radix(hex, 16).ok()?
        } else {
            if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            rest.parse::<u32>().ok()?
        };
        if code == 0 {
            return None;
        }
        char::from_u32(code)?
    } else {
        match body {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            "nbsp" => '\u{00A0}',
            _ => return None,
        }
    };
    Some((decoded, semi + 1))
}

/// Collapses runs of whitespace (including leading and trailing whitespace) to
/// a single ASCII space.
fn collapse_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// Extracts every `<a href>` from `html` in document order.
pub(crate) fn extract_links(html: &str) -> Vec<Link> {
    let mut scanner = Scanner::new(html);
    let mut links = Vec::new();
    let mut open: Option<(String, String)> = None;

    while let Some(token) = scanner.next_token() {
        match token {
            Token::Start(tag) if tag.name == "a" => {
                if let Some((href, text)) = open.take() {
                    links.push(Link {
                        href,
                        text: collapse_whitespace(&text),
                    });
                }
                if let Some(href) = tag.attr("href") {
                    if tag.self_closing {
                        links.push(Link {
                            href: href.to_owned(),
                            text: String::new(),
                        });
                    } else {
                        open = Some((href.to_owned(), String::new()));
                    }
                }
            }
            Token::End(name) if name == "a" => {
                if let Some((href, text)) = open.take() {
                    links.push(Link {
                        href,
                        text: collapse_whitespace(&text),
                    });
                }
            }
            Token::Text(text) => {
                if let Some((_, buf)) = &mut open {
                    buf.push_str(&text);
                }
            }
            Token::Start(_) | Token::End(_) => {}
        }
    }

    if let Some((href, text)) = open {
        links.push(Link {
            href,
            text: collapse_whitespace(&text),
        });
    }
    links
}

/// State tracked while scanning inside a `<select>`.
struct OpenSelect {
    name: String,
    multiple: bool,
    options: Vec<(bool, String)>,
    current_option: Option<OpenOption>,
}

/// State tracked while scanning inside an `<option>`.
struct OpenOption {
    selected: bool,
    explicit_value: Option<String>,
    text: String,
}

impl OpenSelect {
    fn finish_option(&mut self) {
        if let Some(opt) = self.current_option.take() {
            let value = opt
                .explicit_value
                .unwrap_or_else(|| collapse_whitespace(&opt.text));
            self.options.push((opt.selected, value));
        }
    }

    fn into_fields(mut self, out: &mut Vec<(String, String)>) {
        self.finish_option();
        if self.name.is_empty() {
            return;
        }
        if self.multiple {
            for (selected, value) in self.options {
                if selected {
                    out.push((self.name.clone(), value));
                }
            }
        } else if let Some((_, value)) = self
            .options
            .iter()
            .find(|(selected, _)| *selected)
            .or_else(|| self.options.first())
        {
            out.push((self.name, value.clone()));
        }
    }
}

/// Extracts every `<form>` from `html` in document order.
pub(crate) fn extract_forms(html: &str) -> Vec<Form> {
    let mut scanner = Scanner::new(html);
    let mut forms = Vec::new();
    let mut current_form: Option<Form> = None;
    let mut open_select: Option<OpenSelect> = None;
    let mut open_textarea: Option<(String, String)> = None;

    let flush_controls = |form: &mut Form,
                          select: &mut Option<OpenSelect>,
                          textarea: &mut Option<(String, String)>| {
        if let Some(sel) = select.take() {
            sel.into_fields(&mut form.fields);
        }
        if let Some((name, value)) = textarea.take()
            && !name.is_empty()
        {
            form.fields.push((name, value));
        }
    };

    while let Some(token) = scanner.next_token() {
        match token {
            Token::Start(tag) if tag.name == "form" => {
                if let Some(mut form) = current_form.take() {
                    flush_controls(&mut form, &mut open_select, &mut open_textarea);
                    forms.push(form);
                }
                let method = tag
                    .attr("method")
                    .map(str::trim)
                    .filter(|m| !m.is_empty())
                    .map_or_else(|| "GET".to_owned(), str::to_ascii_uppercase);
                let action = tag.attr("action").unwrap_or_default().to_owned();
                let form = Form {
                    method,
                    action,
                    fields: Vec::new(),
                };
                if tag.self_closing {
                    forms.push(form);
                } else {
                    current_form = Some(form);
                }
            }
            Token::End(name) if name == "form" => {
                if let Some(mut form) = current_form.take() {
                    flush_controls(&mut form, &mut open_select, &mut open_textarea);
                    forms.push(form);
                }
            }
            Token::Start(tag) => {
                let Some(form) = current_form.as_mut() else {
                    continue;
                };
                match tag.name.as_str() {
                    "input" => {
                        if let Some(name) = tag.attr("name").filter(|n| !n.is_empty()) {
                            let kind = tag.attr("type").unwrap_or("text");
                            let checkable = kind.eq_ignore_ascii_case("checkbox")
                                || kind.eq_ignore_ascii_case("radio");
                            if !checkable || tag.has_attr("checked") {
                                let value = match tag.attr("value") {
                                    Some(value) => value.to_owned(),
                                    None if checkable => "on".to_owned(),
                                    None => String::new(),
                                };
                                form.fields.push((name.to_owned(), value));
                            }
                        }
                    }
                    "select" => {
                        if let Some(sel) = open_select.take() {
                            sel.into_fields(&mut form.fields);
                        }
                        if !tag.self_closing {
                            open_select = Some(OpenSelect {
                                name: tag.attr("name").unwrap_or_default().to_owned(),
                                multiple: tag.has_attr("multiple"),
                                options: Vec::new(),
                                current_option: None,
                            });
                        }
                    }
                    "option" => {
                        if let Some(sel) = open_select.as_mut() {
                            sel.finish_option();
                            let opt = OpenOption {
                                selected: tag.has_attr("selected"),
                                explicit_value: tag.attr("value").map(str::to_owned),
                                text: String::new(),
                            };
                            if tag.self_closing {
                                sel.current_option = Some(opt);
                                sel.finish_option();
                            } else {
                                sel.current_option = Some(opt);
                            }
                        }
                    }
                    "optgroup" => {
                        if let Some(sel) = open_select.as_mut() {
                            sel.finish_option();
                        }
                    }
                    "textarea" => {
                        let name = tag.attr("name").unwrap_or_default().to_owned();
                        if tag.self_closing {
                            if !name.is_empty() {
                                form.fields.push((name, String::new()));
                            }
                        } else {
                            open_textarea = Some((name, String::new()));
                        }
                    }
                    "button" => {
                        let is_submit = tag
                            .attr("type")
                            .is_none_or(|kind| kind.eq_ignore_ascii_case("submit"));
                        if is_submit && let Some(name) = tag.attr("name").filter(|n| !n.is_empty())
                        {
                            let value = tag.attr("value").unwrap_or_default().to_owned();
                            form.fields.push((name.to_owned(), value));
                        }
                    }
                    _ => {}
                }
            }
            Token::End(name) => {
                let Some(form) = current_form.as_mut() else {
                    continue;
                };
                match name.as_str() {
                    "option" | "optgroup" => {
                        if let Some(sel) = open_select.as_mut() {
                            sel.finish_option();
                        }
                    }
                    "select" => {
                        if let Some(sel) = open_select.take() {
                            sel.into_fields(&mut form.fields);
                        }
                    }
                    "textarea" => {
                        if let Some((name, value)) = open_textarea.take()
                            && !name.is_empty()
                        {
                            form.fields.push((name, value));
                        }
                    }
                    _ => {}
                }
            }
            Token::Text(text) => {
                if let Some((_, buf)) = open_textarea.as_mut() {
                    buf.push_str(&text);
                } else if let Some(sel) = open_select.as_mut()
                    && let Some(opt) = sel.current_option.as_mut()
                {
                    opt.text.push_str(&text);
                }
            }
        }
    }

    if let Some(mut form) = current_form {
        flush_controls(&mut form, &mut open_select, &mut open_textarea);
        forms.push(form);
    }
    forms
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan_all(html: &str) -> Vec<Token> {
        let mut scanner = Scanner::new(html);
        let mut tokens = Vec::new();
        while let Some(token) = scanner.next_token() {
            tokens.push(token);
        }
        tokens
    }

    #[test]
    fn scanner_handles_double_single_bare_and_boolean_attributes() {
        let html = r#"<A HREF="/deals?a=1&amp;b=2" data-x='say "hi"' class=nav-link data-gt="a > b" disabled />"#;
        let tokens = scan_all(html);
        assert_eq!(tokens.len(), 1);
        let Token::Start(tag) = &tokens[0] else {
            panic!("expected start tag, got {tokens:?}");
        };
        assert_eq!(tag.name, "a");
        assert!(tag.self_closing);
        assert_eq!(tag.attr("href"), Some("/deals?a=1&b=2"));
        assert_eq!(tag.attr("data-x"), Some(r#"say "hi""#));
        assert_eq!(tag.attr("class"), Some("nav-link"));
        assert_eq!(tag.attr("data-gt"), Some("a > b"));
        assert!(tag.has_attr("disabled"));
        assert_eq!(tag.attr("disabled"), Some(""));
    }

    #[test]
    fn scanner_keeps_trailing_slash_in_bare_attribute_value() {
        let links = extract_links("<a href=/deals/>Deals</a>");
        assert_eq!(
            links,
            vec![Link {
                href: "/deals/".into(),
                text: "Deals".into(),
            }]
        );
    }

    #[test]
    fn scanner_decodes_named_and_numeric_entities_without_double_decoding() {
        assert_eq!(
            decode_entities("&amp; &lt; &gt; &quot; &#39; &#x27; &#X27; &apos;"),
            "& < > \" ' ' ' '"
        );
        assert_eq!(decode_entities("&#65;&#x42;&#8212;&#x1F600;"), "AB—😀");
        assert_eq!(
            decode_entities("&amp;lt; R&D a=1&b=2 &unknown; &#; &#x; &#0; &#99999999999;"),
            "&lt; R&D a=1&b=2 &unknown; &#; &#x; &#0; &#99999999999;"
        );
    }

    #[test]
    fn scanner_skips_comments_doctype_script_and_style_bodies() {
        let html = r#"
            <!DOCTYPE html>
            <!-- <a href="/commented">nope</a> -->
            <style>
                .a > b { content: "<a href='/in-style'>nope</a>"; }
            </style>
            <SCRIPT type="module">
                const html = "<a href='/in-script'>nope</a><form action='/no'></form>";
                if (a < b && c > d) {}
            </SCRIPT >
            <a href="/real">Real</a>
            <!----><a href="/after-empty-comment">After</a>
        "#;
        let links = extract_links(html);
        assert_eq!(
            links,
            vec![
                Link {
                    href: "/real".into(),
                    text: "Real".into(),
                },
                Link {
                    href: "/after-empty-comment".into(),
                    text: "After".into(),
                },
            ]
        );
        assert!(extract_forms(html).is_empty());
    }

    #[test]
    fn scanner_handles_case_insensitivity_and_stray_less_than() {
        let html = r#"<A HREF="/math">1 < 2 &amp; 3 > 2</A>"#;
        assert_eq!(
            extract_links(html),
            vec![Link {
                href: "/math".into(),
                text: "1 < 2 & 3 > 2".into(),
            }]
        );
    }

    #[test]
    fn links_extracts_anchors_in_document_order_with_collapsed_text() {
        let html = r#"
            <nav>
                <a>Not a link</a>
                <a href="/deals">
                    <svg><path d="M0 0"/></svg>
                    <span>All</span>
                    <strong>deals &amp;   quotes</strong>
                </a>
                <a href='/customers?q=O&#39;Brien&amp;page=2'>O&#x27;Brien</a>
                <textarea name="raw"><a href="/inside-textarea">ignored</a></textarea>
                <a href="">Self</a>
            </nav>
        "#;
        assert_eq!(
            extract_links(html),
            vec![
                Link {
                    href: "/deals".into(),
                    text: "All deals & quotes".into(),
                },
                Link {
                    href: "/customers?q=O'Brien&page=2".into(),
                    text: "O'Brien".into(),
                },
                Link {
                    href: "".into(),
                    text: "Self".into(),
                },
            ]
        );
    }

    #[test]
    fn forms_extracts_method_action_and_all_controls_in_order() {
        let html = r#"
            <input name="outside" value="ignored">
            <form>
                <input name="q" value="hello">
            </form>
            <FORM method="post" action="/deals?tab=new&amp;ref=1">
                <input type="hidden" name="_token" value="tok&amp;1">
                <input type="text" name="title" value="Agra &quot;Q4&quot;">
                <input type="text" name="empty">
                <input type="text" value="unnamed-ignored">
                <input type="checkbox" name="unchecked" value="true">
                <input type="checkbox" name="checked_val" value="true" checked>
                <input type="CHECKBOX" name="checked_default" CHECKED>
                <input type="radio" name="tier" value="free">
                <input type="radio" name="tier" value="pro" checked>
                <select name="stage">
                    <optgroup label="Open">
                        <option value="lead">Lead</option>
                        <option value="won" selected>Closed Won</option>
                    </optgroup>
                </select>
                <select name="fallback">
                    <option value="">Choose...</option>
                    <option value="a">A</option>
                </select>
                <select name="by_text">
                    <option>First   choice</option>
                    <option>Second</option>
                </select>
                <textarea name="notes">
Line 1 &amp; <b>raw</b>
Line 2</textarea>
                <button type="button" name="cancel" value="1">Cancel</button>
                <button type="reset" name="reset" value="1">Reset</button>
                <button type="submit">Unnamed submit</button>
                <button type="SUBMIT" name="intent" value="draft">Save draft</button>
                <button name="implicit" value="go">Implicit submit</button>
            </FORM>
        "#;
        let forms = extract_forms(html);
        assert_eq!(forms.len(), 2);

        assert_eq!(
            forms[0],
            Form {
                method: "GET".into(),
                action: "".into(),
                fields: vec![("q".into(), "hello".into())],
            }
        );

        assert_eq!(forms[1].method, "POST");
        assert_eq!(forms[1].action, "/deals?tab=new&ref=1");
        assert_eq!(
            forms[1].fields,
            vec![
                ("_token".into(), "tok&1".into()),
                ("title".into(), r#"Agra "Q4""#.into()),
                ("empty".into(), "".into()),
                ("checked_val".into(), "true".into()),
                ("checked_default".into(), "on".into()),
                ("tier".into(), "pro".into()),
                ("stage".into(), "won".into()),
                ("fallback".into(), "".into()),
                ("by_text".into(), "First choice".into()),
                ("notes".into(), "Line 1 & <b>raw</b>\nLine 2".into()),
                ("intent".into(), "draft".into()),
                ("implicit".into(), "go".into()),
            ]
        );
        assert_eq!(forms[1].field("_token"), Some("tok&1"));
        assert_eq!(forms[1].field("missing"), None);
    }

    #[test]
    fn forms_textarea_double_leading_newline_preserves_one_and_multi_select_collects_selected() {
        let html = r#"
            <form method="POST" action="/save">
                <textarea name="body">

starts with newline</textarea>
                <select name="tags" multiple>
                    <option value="a" selected>A</option>
                    <option value="b">B</option>
                    <option value="c" selected>C</option>
                </select>
                <select name="empty"></select>
            </form>
        "#;
        let forms = extract_forms(html);
        assert_eq!(
            forms[0].fields,
            vec![
                ("body".into(), "\nstarts with newline".into()),
                ("tags".into(), "a".into()),
                ("tags".into(), "c".into()),
            ]
        );
    }

    #[test]
    fn scanner_handles_unclosed_constructs_and_multibyte_utf8_without_panicking() {
        assert!(extract_links("<!-- unclosed comment").is_empty());
        assert!(extract_links("<script>unclosed script").is_empty());
        assert!(extract_links("<style>unclosed style").is_empty());
        assert_eq!(
            extract_links("<script>const x = '</scé';</script><a href='/ਗਾਹਕ'>ਗਾਹਕ</a>"),
            vec![Link {
                href: "/ਗਾਹਕ".into(),
                text: "ਗਾਹਕ".into(),
            }]
        );
        assert_eq!(
            extract_links("<a href=\"/x\">unclosed link"),
            vec![Link {
                href: "/x".into(),
                text: "unclosed link".into(),
            }]
        );
        assert_eq!(
            extract_forms("<form><textarea name=t>hello </texté</textarea></form>")[0].fields,
            vec![("t".into(), "hello </texté".into())]
        );
        assert_eq!(extract_forms("<form><textarea name=t>hello").len(), 1);
    }
}
