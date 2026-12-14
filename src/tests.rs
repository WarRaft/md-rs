use crate::html::{Opts, html};
use crate::*;

fn h(src: &str) -> String {
    html(src, &Opts { lang: "en", post: "p1", ..Default::default() })
}

fn kinds(src: &str) -> Vec<String> {
    fn walk(n: &Node, out: &mut Vec<String>) {
        for p in &n.parts {
            if let Part::Node(c) = p {
                out.push(format!("{:?}", c.kind).split([' ', '{', '(']).next().unwrap_or("").to_string());
                walk(c, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(&parse(src).0, &mut out);
    out
}

#[test]
fn inline_marks() {
    let out = h("**b** *i* _i_ __u__ ~~s~~ ||sp|| `c`");
    for want in ["<strong>b</strong>", "<em>i</em>", "<u>u</u>", "<s>s</s>", "<span class=\"spoiler\">sp</span>", "<code>c</code>"] {
        assert!(out.contains(want), "{want} in {out}");
    }
}

#[test]
fn bold_italic_and_escapes() {
    assert!(h("***x***").contains("<em><strong>x</strong></em>") || h("***x***").contains("<strong><em>x</em></strong>"), "{}", h("***x***"));
    assert!(h(r"\*not\*").contains("<span>*</span>not<span>*</span>"), "{}", h(r"\*not\*"));
    assert!(!h("snake_case_name").contains("<em>"), "{}", h("snake_case_name"));
    assert!(!h("a * b * c").contains("<em>"), "{}", h("a * b * c"));
}

#[test]
fn blocks() {
    assert_eq!(kinds("# H\n-# small\n- a\n  - b\n1. one\n> q\n```jass\nx\n```"), ["Heading", "Subtext", "List", "Item", "Item", "List", "Item", "Quote", "Codeblock"]);
    let out = h("## Two\n- a\n  - b");
    assert!(out.contains("<h4 id=\"two\">Two<a class=\"anchor\" href=\"/post/p1#two\">#</a></h4>"), "{out}");
    assert!(out.contains("<li style=\"margin-left: 1.5em\">b</li>"), "{out}");
}

#[test]
fn the_same_heading_twice() {
    let out = h("# A\n# A");
    assert!(out.contains("id=\"a\"") && out.contains("id=\"a-2\""), "{out}");
}

#[test]
fn a_code_block_keeps_its_text() {
    let out = h("```jass\ncall X(**y**)\n```");
    assert_eq!(out, "<div class=\"md\"><pre><code data-lang=\"jass\" class=\"language-jass\">call X(**y**)</code></pre></div>");
}

#[test]
fn callouts() {
    let out = h("> [!PARAM] id\n> The owner.");
    assert!(out.contains("<div class=\"callout callout-param\" role=\"note\"><div class=\"callout-title\">id</div>"), "{out}");
    assert!(h("> [!NOTE]\n> x").contains("<div class=\"callout-title\">Note</div>"), "{}", h("> [!NOTE]\n> x"));
    assert!(html("> [!NOTE]\n> x", &Opts { lang: "ru", ..Default::default() }).contains("Заметка"));
    // Not a kind: a quote.
    assert!(h("> [!WHAT] x").contains("<blockquote>"), "{}", h("> [!WHAT] x"));
}

#[test]
fn a_quote_to_the_end() {
    assert_eq!(kinds(">>> a\n# b"), ["Quote", "Heading"]);
}

#[test]
fn links_only_safe() {
    let out = h("[a](https://x.org) [b](/post/1) [c](#Two Words) [d](javascript:alert(1)) <https://y.org> https://z.org.");
    assert!(out.contains("<a href=\"https://x.org\" target=\"_blank\" rel=\"noopener nofollow ugc\">a</a>"), "{out}");
    assert!(out.contains("<a href=\"/post/1\">b</a>"), "{out}");
    assert!(!out.contains("javascript:alert(1)\""), "{out}");
    assert!(out.contains("href=\"https://y.org\"") && out.contains("href=\"https://z.org\""), "{out}");
}

#[test]
fn nothing_of_it_as_html() {
    let out = h("<script>alert(1)</script> <img src=x onerror=alert(1)>");
    assert!(!out.contains("<script") && !out.contains("<img"), "{out}");
}

#[test]
fn wiki_links() {
    let mut o = Opts { lang: "en", post: "p1", ..Default::default() };
    o.wiki.insert("createunit".into(), "abc".into());
    let out = html("[[CreateUnit]] [[CreateUnit#Example|see]] [[Missing]] [[#Head]]", &o);
    assert!(out.contains("<a class=\"wiki\" href=\"/post/abc\">CreateUnit</a>"), "{out}");
    assert!(out.contains("<a class=\"wiki\" href=\"/post/abc#example\">see</a>"), "{out}");
    assert!(out.contains("<span class=\"wiki missing\">Missing</span>"), "{out}");
    assert!(out.contains("<a class=\"wiki\" href=\"/post/p1#head\">Head</a>"), "{out}");
    assert_eq!(wikis("[[A]] [[B#x]] [[A]] [[#y]]"), ["A", "B"]);
}

#[test]
fn tags_and_mentions() {
    let out = h("#jass and @lobbyhost and <@123456789>, not a#b");
    assert!(out.contains("<a class=\"tag\" href=\"/t/jass\">#jass</a>"), "{out}");
    assert!(out.contains("<a class=\"mention\" href=\"/u/lobbyhost\">@lobbyhost</a>"), "{out}");
    assert!(out.contains("href=\"/u/123456789\""), "{out}");
    assert!(!out.contains("/t/b"), "{out}");
}

#[test]
fn a_table() {
    let out = h("<table>\n<tr><th colspan=\"2\">A</th></tr>\n<tr><td>**1**</td><td>`<td>`</td></tr>\n</table>");
    assert!(out.contains("<table><tr><th colspan=\"2\">A</th></tr><tr><td><strong>1</strong></td><td><code>&lt;td&gt;</code></td></tr></table>"), "{out}");
}

#[test]
fn formulas_and_includes() {
    assert!(h("<math>x^2</math>").contains("<code class=\"math\">x^2</code>"));
    assert!(h("<math>\nx^2\n</math>").contains("<pre class=\"math\">\nx^2\n</pre>"), "{}", h("<math>\nx^2\n</math>"));
    let id = "6b12ad448dbae91f7e660a90";
    let out = h(&format!("<include>https://warraft.org/post/{id}#%D0%9F%D1%80%D0%B8</include>"));
    assert!(out.contains(&format!("href=\"/post/{id}#При\"")), "{out}");
}

#[test]
fn a_posts_elements_arent_its_text() {
    let out = h("<title>T</title>\n<tags>a b</tags>\nText.");
    assert_eq!(out, "<div class=\"md\">Text.</div>");
    assert_eq!(plain("<title>T</title>\n**Bold** [[A#B]]"), "Bold A › B");
    // Not at the document's level: text.
    assert!(h("> <title>x</title>").contains("&lt;title&gt;"));
}

#[test]
fn plain_text() {
    let p = plain("<title>T</title>\n**Bold** [[Post#Part]] [it](https://x.org) #tag @name\n```jass\ncall X()\n```\n<table>\n<tr><td>A</td><td>B</td></tr>\n<tr><td>C</td><td>D</td></tr>\n</table>");
    assert!(p.starts_with("Bold Post › Part it #tag @name\n"), "{p}");
    assert!(!p.contains("call X") && !p.starts_with('T'), "{p}");
    assert!(p.contains("A B \nC D"), "{p}");
}

#[test]
fn headings_and_their_ids() {
    let d = Doc::new("# A\n> ## A\ntext\n## **B** x\n#  \n### Ё");
    let hs: Vec<_> = d.headings().into_iter().map(|h| (h.level, h.words, h.id, h.top)).collect();
    assert_eq!(hs, [(1, "A".into(), "a".into(), true), (2, "A".into(), "a-2".into(), false), (2, "B x".into(), "b-x".into(), true), (3, "Ё".into(), "ё".into(), true)]);
    // The page's ids: the HTML's are the same.
    let out = html::html("# A\n> ## A\n", &html::Opts::default());
    assert!(out.contains("id=\"a\"") && out.contains("id=\"a-2\""), "{out}");
}

#[test]
fn a_nodes_inner_and_bytes() {
    let src = "ё **жир** x";
    let d = Doc::new(src);
    let mut bold = None;
    d.root.each(&mut |n, _| {
        if n.kind == Kind::Bold {
            bold = Some(n.inner());
        }
    });
    let (a, b) = bold.unwrap();
    assert_eq!(&src[d.byte(a)..d.byte(b)], "жир");
}

#[test]
fn a_fence_closed_by_as_many_backticks() {
    let out = h("a\n\n````lua\nx = 1\n```\ny\n````\n\nb");
    assert!(out.contains("<pre><code data-lang=\"lua\" class=\"language-lua\">x = 1\n```\ny</code></pre>"), "{out}");
    assert!(!out.contains("`</"), "{out}");
    let q = h("> ````jass\n> call X()\n> ```\n> ````\nafter");
    assert!(q.contains("language-jass\">call X()\n```\n</code>") || q.contains("language-jass\">call X()\n```</code>"), "{q}");
}

#[test]
fn a_link_with_no_text_named_by_what_it_links_to() {
    let id = "6b123c90d9f313a70224ae74";
    let src = format!("## Loops\n[]({}) [](/post/{id}#if) [](#loops) [](https://x.org) [](/post/{id}x)", format!("/post/{id}"));
    assert_eq!(empty_links(&src), [(id.to_string(), String::new()), (id.to_string(), "if".to_string())]);
    let mut o = html::Opts::default();
    o.links.insert(id.into(), "boolean".into());
    o.links.insert(format!("{id}#if"), "Statements › If".into());
    let out = html::html(&src, &o);
    assert!(out.contains(&format!("<a href=\"/post/{id}\">boolean</a>")), "{out}");
    assert!(out.contains("Statements › If</a>") && out.contains("href=\"#loops\">Loops</a>"), "{out}");
    assert!(out.contains(">https://x.org</a>"), "{out}");
}

/// Items on a quote's lines: one list (numbered on), till a line that
/// isn't its item.
#[test]
fn a_list_in_a_quote() {
    let out = h("> [!NOTE]\n> 1. a\n> 2. b\n> 3. c");
    assert_eq!(out.matches("<ol").count(), 1, "{out}");
    assert_eq!(out.matches("<li").count(), 3, "{out}");
    assert_eq!(h("> 1. a\n> text\n> 2. b").matches("<ol").count(), 2);
    let out = h("> 1. a\n> - b");
    assert!(out.contains("<ol") && out.contains("<ul"), "{out}");
}
