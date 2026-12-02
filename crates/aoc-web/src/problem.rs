//! Turning a puzzle page into Markdown.
//!
//! Advent of Code wraps each part's description in
//! `<article class="day-desc">…</article>`, so a day page is converted by
//! finding those blocks and running each one through [`htmd`] on its own. Part
//! One is on the page for everyone; Part Two only shows up once that account
//! has answered Part One correctly, which is why the number of blocks varies.

use htmd::node::Node;
use htmd::HtmlToMarkdown;

use crate::error::WebError;

/// The class `AoC` puts on one part's description block.
pub const DAY_DESC_CLASS: &str = "day-desc";

/// Converts every `<article class="day-desc">` block in `html` to Markdown.
///
/// The blocks come out in document order (Part One, then Part Two when it is
/// there), separated by a blank line. A page with no such block is
/// [`WebError::Parse`]: that is a login page or a day that has not unlocked,
/// never something worth caching as a description.
///
/// # Errors
///
/// Returns [`WebError::Parse`] when the HTML cannot be parsed or contains no
/// description block.
pub fn articles_to_markdown(html: &str) -> Result<String, WebError> {
    let converter = HtmlToMarkdown::new();
    let tree = converter
        .html_to_tree(html)
        .map_err(|err| WebError::Parse(err.to_string()))?;

    let mut parts = Vec::new();
    collect_articles(&tree.root(), &converter, &mut parts);

    let markdown = parts.join("\n\n");
    if markdown.is_empty() {
        return Err(WebError::Parse(
            "the page has no <article class=\"day-desc\"> block".to_owned(),
        ));
    }
    Ok(markdown)
}

/// Appends the Markdown of every day-description block under `node`, in
/// document order.
///
/// Matching blocks are not descended into: the whole block is converted as one
/// subtree, so nested content keeps whatever structure `htmd` gives it.
fn collect_articles(node: &Node<'_>, converter: &HtmlToMarkdown, out: &mut Vec<String>) {
    if is_day_desc(node) {
        if let Ok(markdown) = converter.convert(node) {
            let markdown = markdown.trim();
            if !markdown.is_empty() {
                out.push(markdown.to_owned());
            }
        }
        return;
    }
    for child in &node.children() {
        collect_articles(&child, converter, out);
    }
}

/// Whether `node` is one of the `<article class="day-desc">` blocks.
///
/// The class attribute is a whitespace-separated list, so it is matched token by
/// token rather than as a substring.
fn is_day_desc(node: &Node<'_>) -> bool {
    node.tag_name() == Some("article")
        && node.attr("class").is_some_and(|class| {
            class
                .split_whitespace()
                .any(|token| token == DAY_DESC_CLASS)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One part of a day, shaped like the real page's markup.
    const PART_ONE: &str = r#"<article class="day-desc"><h2>--- Day 1: Historian Hysteria ---</h2><p>Text with <code>code</code> and <em>emphasis</em>.</p><ul><li>one</li><li>two</li></ul></article>"#;

    /// What the real site serves once Part Two is unlocked: a second block, and
    /// (in between) an `<article class="day-success">` that is not a description.
    const PART_TWO: &str =
        r#"<article class="day-desc"><h2>--- Part Two ---</h2><p>Now twice.</p></article>"#;

    #[test]
    fn converts_a_day_desc_block_to_markdown() {
        // `htmd` renders `h2` as `##`, inline tags as `` `code` `` / `*em*`, and
        // list items with a `*` bullet; the article wrapper itself adds nothing.
        let expected = "## --- Day 1: Historian Hysteria ---\n\n\
                        Text with `code` and *emphasis*.\n\n\
                        *   one\n\
                        *   two";
        assert_eq!(articles_to_markdown(PART_ONE).unwrap(), expected);
    }

    #[test]
    fn joins_part_one_and_part_two_in_document_order() {
        let page = format!(
            r#"<main>{PART_ONE}<p>Your puzzle answer was <code>11</code>.</p><article class="day-success">That's the right answer!</article>{PART_TWO}</main>"#
        );
        let markdown = articles_to_markdown(&page).unwrap();
        let one = markdown.find("Historian Hysteria").expect("part one");
        let two = markdown.find("Part Two").expect("part two");
        assert!(one < two, "parts out of order: {markdown}");
        assert!(
            !markdown.contains("right answer"),
            "the success banner is not a description: {markdown}"
        );
        assert!(markdown.contains("\n\n"), "parts are separated: {markdown}");
    }

    #[test]
    fn a_page_without_a_description_is_a_parse_error() {
        let err = articles_to_markdown("<main><p>Please log in.</p></main>").unwrap_err();
        assert!(matches!(err, WebError::Parse(_)), "got {err:?}");
    }

    #[test]
    fn class_matching_is_token_based() {
        let page = r#"<article class="day-desc extra"><p>kept</p></article><article class="not-day-desc"><p>dropped</p></article>"#;
        let markdown = articles_to_markdown(page).unwrap();
        assert!(markdown.contains("kept"), "got {markdown}");
        assert!(!markdown.contains("dropped"), "got {markdown}");
    }
}
