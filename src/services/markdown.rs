//! Markdown rendering for journal entries, built on [`markdown-rs`](https://github.com/wooorm/markdown-rs),
//! a CommonMark parser with GitHub-flavored extensions (tables, strikethrough, task lists).
//!
//! The parser's own safety settings decide what reaches the page: raw HTML is escaped rather than
//! passed through, and links or images with dangerous protocols such as `javascript:` are dropped.

use laravel::view::Html;
use markdown::mdast::Node;
use markdown::{CompileOptions, Options, ParseOptions, to_html_with_options, to_mdast};

fn options() -> Options {
    Options {
        parse: ParseOptions::gfm(),
        compile: CompileOptions {
            // Written out, not left to the defaults, because they are what keeps entries safe.
            allow_dangerous_html: false,
            allow_dangerous_protocol: false,
            ..CompileOptions::gfm()
        },
    }
}

/// Renders a journal entry body written in Markdown into HTML that is safe to print unescaped.
pub fn render(source: &str) -> Html {
    match to_html_with_options(source, &options()) {
        Ok(html) => Html::raw(html),
        // GFM options never fail on plain Markdown, but if they did, show the text rather than nothing.
        Err(_) => Html::raw(format!("<p>{}</p>", escape(source))),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

/// Strips Markdown formatting to produce a plain-text excerpt for the timeline.
pub fn plain_excerpt(source: &str, max_chars: usize) -> String {
    let mut text = String::new();
    if let Ok(root) = to_mdast(source, &ParseOptions::gfm()) {
        collect_text(&root, &mut text);
    }

    let cleaned = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.chars().count() <= max_chars {
        return cleaned;
    }

    let truncated: String = cleaned.chars().take(max_chars).collect();
    match truncated.rfind(' ') {
        Some(last_space) => format!("{}…", &truncated[..last_space]),
        None => format!("{truncated}…"),
    }
}

fn collect_text(node: &Node, out: &mut String) {
    match node {
        Node::Text(text) => out.push_str(&text.value),
        Node::InlineCode(code) => out.push_str(&code.value),
        // Code blocks are not prose, so the excerpt leaves them out.
        Node::Code(_) => {}
        _ => {
            if let Some(children) = node.children() {
                for child in children {
                    collect_text(child, out);
                }
            }
            // Block ends separate words, while inline markers such as **bold** do not.
            if matches!(
                node,
                Node::Paragraph(_) | Node::Heading(_) | Node::ListItem(_) | Node::Blockquote(_)
            ) {
                out.push(' ');
            }
        }
    }
}
