//! A text as HTML, as the site's page draws it (website-rs public/js
//! md-dom.mjs `render`: the same elements and classes): the marks gone,
//! the text escaped, nothing of it as HTML; links only to http(s) and the
//! site's own paths (the parser makes no others). Not drawn: code's
//! colours and the names code links, diagrams (a code block), an
//! include's part (a link to it), formulas (their TeX), callouts' icons.

use crate::{CALLOUTS, Kind, Node, Part, headings, parse, post_key, post_of, slug};
use std::collections::HashMap;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// A path's part: what's not plain %-escaped (UTF-8's bytes).
fn uri(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// How a text is drawn: the reader's language (`ru`, `en`, `zh`: callouts'
/// names), the post (its headings' links), the wiki links' posts (a title
/// in lower case → its id).
#[derive(Default)]
pub struct Opts<'a> {
    pub lang: &'a str,
    pub post: &'a str,
    pub wiki: HashMap<String, String>,
    /// Links with no text to other posts: what they show (`post_key` →
    /// the post's title › the heading's words; none: the address).
    pub links: HashMap<String, String>,
}

/// A text as HTML, md-dom.mjs's `render`'s: its parts' elements, the marks
/// gone, its text escaped, links only to http(s) and the site's own.
pub fn html(src: &str, o: &Opts) -> String {
    let (doc, chars) = parse(src);
    let hs = headings(&doc, &chars);
    let words = hs.iter().filter(|h| !h.id.is_empty()).map(|h| (h.id.clone(), h.words.trim().to_string())).collect();
    let ids = hs.into_iter().rev().map(|h| h.id).collect();
    let mut r = Render { s: chars, o, ids, words };
    format!("<div class=\"md\">{}</div>", r.add(&doc))
}

struct Render<'a> {
    s: Vec<char>,
    o: &'a Opts<'a>,
    /// The headings' ids, the next last.
    ids: Vec<String>,
    /// Its headings' words by their ids.
    words: HashMap<String, String>,
}

impl Render<'_> {
    fn text(&self, a: usize, b: usize) -> String {
        self.s[a.min(self.s.len())..b.min(self.s.len())].iter().collect()
    }

    fn own(&self, anchor: &str) -> String {
        let post = if self.o.post.is_empty() { String::new() } else { format!("/post/{}", self.o.post) };
        format!("{post}#{anchor}")
    }

    fn add(&mut self, n: &Node) -> String {
        let mut out = String::new();
        let mut after_block = false;
        let last_text = n.parts.iter().rposition(|p| matches!(p, Part::Text(..)));
        for (idx, p) in n.parts.iter().enumerate() {
            match p {
                Part::Mark(..) => {}
                Part::Text(a, b) => {
                    let (mut a, mut b) = (*a, *b);
                    // The newline after a block is the block's end.
                    if after_block && self.s.get(a) == Some(&'\n') {
                        a += 1;
                    }
                    // The text's start: not blank lines.
                    if n.kind == Kind::Doc && out.is_empty() {
                        while a < b && self.s.get(a) == Some(&'\n') {
                            a += 1;
                        }
                    }
                    // A code block's last newline (before its closing ```).
                    if matches!(n.kind, Kind::Codeblock { .. }) && b > 0 && self.s.get(b - 1) == Some(&'\n') && Some(idx) == last_text {
                        b -= 1;
                    }
                    if a < b {
                        out += &esc(&self.text(a, b));
                    }
                    after_block = false;
                }
                Part::Node(c) => {
                    // A post's elements: shown by the page, not in its text.
                    if matches!(c.kind, Kind::Meta { .. }) {
                        after_block = true;
                        continue;
                    }
                    out += &self.element(c);
                    after_block = c.kind.block();
                }
            }
        }
        out
    }

    fn link(&self, href: &str, inner: &str, class: &str) -> String {
        let class = if class.is_empty() { String::new() } else { format!(" class=\"{class}\"") };
        if let Some(h) = href.strip_prefix('#') {
            return format!("<a{class} href=\"{}\">{inner}</a>", esc(&self.own(&slug(h))));
        }
        if href.starts_with('/') {
            return format!("<a{class} href=\"{}\">{inner}</a>", esc(href));
        }
        format!("<a{class} href=\"{}\" target=\"_blank\" rel=\"noopener nofollow ugc\">{inner}</a>", esc(href))
    }

    fn element(&mut self, n: &Node) -> String {
        let simple = |tag: &str, inner: String| format!("<{tag}>{inner}</{tag}>");
        match &n.kind {
            Kind::Heading { level } => {
                let inner = self.add(n);
                let h = level + 2;
                let id = self.ids.pop().unwrap_or_default();
                if id.is_empty() {
                    return format!("<h{h}>{inner}</h{h}>");
                }
                format!("<h{h} id=\"{}\">{inner}<a class=\"anchor\" href=\"{}\">#</a></h{h}>", esc(&id), esc(&self.own(&id)))
            }
            Kind::List { ordered } => simple(if *ordered { "ol" } else { "ul" }, self.add(n)),
            Kind::Table => simple("table", self.add(n)),
            Kind::Callout { kind } => format!("<div class=\"callout callout-{}\" role=\"note\">{}</div>", esc(kind), self.add(n)),
            Kind::CalloutTitle { kind } => {
                let inner = self.add(n);
                let i = match self.o.lang {
                    "en" => 1,
                    "zh" => 2,
                    _ => 0,
                };
                let name = CALLOUTS.iter().find(|(k, _)| k == kind).map_or(CALLOUTS[0].1[i], |(_, n)| n[i]);
                format!("<div class=\"callout-title\">{}</div>", if inner.trim().is_empty() { esc(name) } else { inner })
            }
            Kind::Row => simple("tr", self.add(n)),
            Kind::Cell { head, span, rows } => {
                let tag = if *head { "th" } else { "td" };
                let mut attrs = String::new();
                if *span > 1 {
                    attrs += &format!(" colspan=\"{span}\"");
                }
                if *rows > 1 {
                    attrs += &format!(" rowspan=\"{rows}\"");
                }
                format!("<{tag}{attrs}>{}</{tag}>", self.add(n))
            }
            // Its TeX (the page draws the formula).
            Kind::Math | Kind::Mathblock => {
                let tex: String = n.parts.iter().find_map(|p| if let Part::Text(a, b) = p { Some(self.text(*a, *b)) } else { None }).unwrap_or_default();
                let tag = if n.kind == Kind::Math { "code" } else { "pre" };
                format!("<{tag} class=\"math\">{}</{tag}>", esc(&tex))
            }
            Kind::Codeblock { lang } => {
                let attrs = if lang.is_empty() { String::new() } else { format!(" data-lang=\"{}\" class=\"language-{}\"", esc(lang), esc(&lang.to_lowercase())) };
                format!("<pre><code{attrs}>{}</code></pre>", self.add(n))
            }
            Kind::Link { href } | Kind::Url { href } => {
                let inner = self.add(n);
                if !n.parts.iter().all(|p| matches!(p, Part::Mark(..))) {
                    return self.link(href, &inner, "");
                }
                // No text (Writerside's `[](x.md)`): what it links to named.
                let named = match (href.strip_prefix('#'), post_of(href)) {
                    (Some(a), _) => self.words.get(&slug(a)).cloned(),
                    (_, Some((id, anchor))) => self.o.links.get(&post_key(&id, &anchor)).cloned(),
                    _ => None,
                };
                self.link(href, &esc(&named.filter(|w| !w.is_empty()).unwrap_or_else(|| href.clone())), "")
            }
            Kind::Include { id, anchor } => {
                let href = format!("/post/{id}{}", if anchor.is_empty() { String::new() } else { format!("#{anchor}") });
                format!("<div class=\"include\"><a class=\"include-from\" href=\"{0}\">{0}</a></div>", esc(&href))
            }
            Kind::Wiki { title, heading, anchor, label } => {
                let inner = if *label { self.add(n) } else { esc(&[title.as_str(), heading.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" › ")) };
                if title.is_empty() {
                    return format!("<a class=\"wiki\" href=\"{}\">{inner}</a>", esc(&self.own(anchor)));
                }
                match self.o.wiki.get(&title.to_lowercase()) {
                    Some(id) => format!("<a class=\"wiki\" href=\"/post/{}{}\">{inner}</a>", esc(id), if anchor.is_empty() { String::new() } else { format!("#{}", esc(anchor)) }),
                    None => format!("<span class=\"wiki missing\">{inner}</span>"),
                }
            }
            Kind::Hashtag { tag } => format!("<a class=\"tag\" href=\"/t/{}\">#{}</a>", uri(tag), esc(tag)),
            Kind::Mention { name, id } => {
                let who = name.as_deref().or(id.as_deref()).unwrap_or("");
                format!("<a class=\"mention\" href=\"/u/{}\">@{}</a>", uri(who), esc(who))
            }
            Kind::Spoiler => format!("<span class=\"spoiler\">{}</span>", self.add(n)),
            Kind::Bold => simple("strong", self.add(n)),
            Kind::Italic => simple("em", self.add(n)),
            Kind::Underline => simple("u", self.add(n)),
            Kind::Strike => simple("s", self.add(n)),
            Kind::Code => simple("code", self.add(n)),
            Kind::Subtext => simple("small", self.add(n)),
            Kind::Quote => simple("blockquote", self.add(n)),
            Kind::Item { depth } => {
                let style = if *depth > 0 { format!(" style=\"margin-left: {}em\"", *depth as f64 * 1.5) } else { String::new() };
                format!("<li{style}>{}</li>", self.add(n))
            }
            Kind::Escape | Kind::Doc | Kind::Meta { .. } => simple("span", self.add(n)),
        }
    }
}

