//! The `README.md` of a package, as HTML for its page. The text comes from the archive,
//! so it is not trusted: raw HTML is shown as text (escaped), links keep only `https:`,
//! `http:`, `mailto:` and relative addresses (no `javascript:` or `data:`), images only
//! `https:` ones, and titles start at `<h2>` (the page has its `<h1>`).

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

/// The HTML of a Markdown text.
pub fn render(text: &str) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_FOOTNOTES;
    let events = Parser::new_ext(text, options).map(|event| match event {
        // Never HTML from the package: its text, escaped by the writer.
        Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
        Event::Start(Tag::Link { link_type, dest_url, title, id }) => {
            Event::Start(Tag::Link { link_type, dest_url: safe_link(dest_url), title, id })
        }
        Event::Start(Tag::Image { link_type, dest_url, title, id }) => {
            Event::Start(Tag::Image { link_type, dest_url: safe_image(dest_url), title, id })
        }
        Event::Start(Tag::Heading { level, id, classes, attrs }) => Event::Start(Tag::Heading { level: lower(level), id, classes, attrs }),
        Event::End(TagEnd::Heading(level)) => Event::End(TagEnd::Heading(lower(level))),
        other => other,
    });
    let mut out = String::with_capacity(text.len() * 3 / 2);
    html::push_html(&mut out, events);
    out
}

/// One level lower: `#` is `<h2>`, `######` stays `<h6>`.
fn lower(level: HeadingLevel) -> HeadingLevel {
    match level {
        HeadingLevel::H1 => HeadingLevel::H2,
        HeadingLevel::H2 => HeadingLevel::H3,
        HeadingLevel::H3 => HeadingLevel::H4,
        HeadingLevel::H4 => HeadingLevel::H5,
        _ => HeadingLevel::H6,
    }
}

/// The scheme of an address (`https`), if it has one.
fn scheme(url: &str) -> Option<String> {
    let end = url.find([':', '/', '?', '#'])?;
    (url.as_bytes()[end] == b':').then(|| url[..end].trim().to_ascii_lowercase())
}

fn safe_link(url: CowStr<'_>) -> CowStr<'_> {
    let trimmed = url.trim();
    let control = trimmed.chars().any(char::is_control);
    match scheme(trimmed).as_deref() {
        _ if control => CowStr::Borrowed("#"),
        None | Some("https" | "http" | "mailto") => url,
        Some(_) => CowStr::Borrowed("#"),
    }
}

fn safe_image(url: CowStr<'_>) -> CowStr<'_> {
    let trimmed = url.trim();
    if scheme(trimmed).as_deref() == Some("https") && !trimmed.chars().any(char::is_control) { url } else { CowStr::Borrowed("") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_html_is_text() {
        let html = render("# Title\n\n<script>alert(1)</script>\n\nHello <b onclick=x>you</b>");
        assert!(html.contains("<h2>Title</h2>"), "{html}");
        assert!(!html.contains("<script"), "{html}");
        assert!(html.contains("&lt;script&gt;"), "{html}");
        assert!(!html.contains("<b "), "{html}");
    }

    #[test]
    fn dangerous_links_are_removed() {
        let html = render(
            "[a](javascript:alert(1)) [b](JaVaScRiPt:x) [c](https://example.com) [d](docs/x.md) \
             ![e](data:image/png;base64,xx) ![f](https://example.com/f.png) [g](data:text/html,x)",
        );
        assert!(!html.to_lowercase().contains("javascript"), "{html}");
        assert!(!html.contains("data:"), "{html}");
        assert!(html.contains(r#"href="https://example.com""#), "{html}");
        assert!(html.contains(r#"href="docs/x.md""#), "{html}");
        assert!(html.contains(r#"src="https://example.com/f.png""#), "{html}");
    }
}
