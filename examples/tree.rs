//! Each text's tree as lines (`kind from to`), a text a JSON string a line
//! on stdin: to compare with the page's parser (md.mjs) on real posts.
use md::{Kind, Node, Part, parse};
use std::io::BufRead;

fn name(k: &Kind) -> &'static str {
    match k {
        Kind::Doc => "doc", Kind::Escape => "escape", Kind::Math => "math", Kind::Code => "code", Kind::Wiki { .. } => "wiki", Kind::Link { .. } => "link", Kind::Url { .. } => "url",
        Kind::Hashtag { .. } => "hashtag", Kind::Mention { .. } => "mention", Kind::Bold => "bold", Kind::Underline => "underline", Kind::Strike => "strike", Kind::Spoiler => "spoiler",
        Kind::Italic => "italic", Kind::Table => "table", Kind::Row => "row", Kind::Cell { .. } => "cell", Kind::Codeblock { .. } => "codeblock", Kind::Include { .. } => "include",
        Kind::Mathblock => "mathblock", Kind::Meta { .. } => "meta", Kind::Quote => "quote", Kind::Callout { .. } => "callout", Kind::CalloutTitle { .. } => "callout-title",
        Kind::List { .. } => "list", Kind::Item { .. } => "item", Kind::Heading { .. } => "heading", Kind::Subtext => "subtext",
    }
}

fn walk(n: &Node, out: &mut Vec<String>) {
    out.push(format!("{} {} {}", name(&n.kind), n.from, n.to));
    for p in &n.parts {
        match p {
            Part::Node(c) => walk(c, out),
            Part::Text(a, b) => out.push(format!("t {a} {b}")),
            Part::Mark(a, b) => out.push(format!("m {a} {b}")),
        }
    }
}

fn main() {
    for line in std::io::stdin().lock().lines() {
        let text: String = serde_json::from_str(&line.unwrap()).unwrap();
        let mut out = Vec::new();
        walk(&parse(&text).0, &mut out);
        println!("{}", out.join("|"));
    }
}
