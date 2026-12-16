# md-rs

WarRaft's Markdown (Discord's plus the site's additions): a parser whose
tree knows where each part is in the text, and its HTML as the site draws
it. [website-rs](../website-rs)'s only reading of a text: a post's elements
and mentions, translation units and what each keeps, a book's contents, an
`<include>`'s section, code checked and its names, a description's words,
a post's page as HTML before its JavaScript (search engines, no-script
readers).

## At a glance

- **Code:** `src/lib.rs` (parser: `Doc::new`, `headings`, `Node::inner`,
  `Node::each`, `plain`, `CALLOUTS`, `META`), `src/html.rs` (`html`,
  `wikis`, `empty_links`), `src/tests.rs`.
- **Build / test:** `cargo test`; `check-js.sh` checks md.mjs gives the
  same trees on a set of texts (a JSON string a line; real posts and
  made-up ones).

## Rules

- **This crate is where the rules are.** website-rs `public/js/md.mjs`
  (site pages, editor, VS Code extension) follows it: a rule changed here
  is changed there, then `check-js.sh`. (The rules came from md.mjs: on
  every site post and 3,000 mixed texts both give the same tree.) Later
  the page may run this crate as WebAssembly and md.mjs go. No JS engine on
  the server.
- **Positions are characters** (also as bytes: `byte`); md.mjs's are
  UTF-16 (differ only past the BMP; marks never are).
- **Not on [parser-rs](../parser-rs):** Markdown is read by lines and
  characters, its marks meaning what's around them.
- **HTML:** the text escaped, nothing of it taken as HTML.

## Reference: blocks (at a line's start)

- `# `, `## `, `### ` headings (id: `slug` of the words; repeats `-2`,
  `-3` …); `-# ` small text.
- `- `, `* `, `1. ` list items (two spaces a level); consecutive items a
  list, ordered as its first (in a quote too, each line its `> `).
- `> ` quoted line (`>` alone too); `>>> ` the rest quoted.
- Callout: a quote starting `> [!KIND] title` (any case): `note`, `tip`,
  `important`, `warning`, `caution`, and jassdoc's tags: `param` (title:
  the argument), `bug`, `patch` (whose version, then it: `Blizzard 1.29`), `event`, `async`, `pure`, `effect`, `commonai`; and what's of one
  platform alone, the game's own text around it: `jvm`, `ujapi`, `reforged`. No
  title: the kind's name (`CALLOUTS`: ru, en, zh).
- ```` ```lang ```` … closed by as many backticks as opened (in a quote
  too, each line after `> `).
- `<math>` / `</math>` each on its own line: a LaTeX formula.
- `<include>https://warraft.org/post/<id>#heading</include>` (or
  `/post/<id>…`) on its own line: another post's section (heading
  %-escaped or not).
- `<table>` / `</table>` on their own lines: HTML `<tr>` of `<th>`/`<td>`
  (`colspan`, `rowspan`), cells inline Markdown, closing tag optional; in
  code a tag is text.
- Post elements (`META`: `<title>`, `<tags>`, `<reply>`, `<files>`,
  `<preview>`, `<minimap>`, `<author>`, `<tags add>`, `<tags rm>`,
  `<author add>`, `<author rm>`, `<lang>`, `<translation>`, `<declaration>`,
  `<map>`, `<edit>`, `<sidebar>`: a book's tree, a list inside, read by
  website-rs `series.rs`; `<gamepath>`: the game's path an asset
  replaces, the asset store's (the game's files only); `<replaces>`: the
  textures (their posts) a texture can stand for; `<bundle>`: what the
  post's files are for, website-rs `bundles.rs`; `<model>`, `<texture>`: the post is one): at a line's start of the document's own level (not
  in quotes or code), `<name>` to `</name>` across lines; the rest of its
  line is text. Not shown in the text.
- Other lines together: one run of inline text (spans cross lines).

## Reference: inline

`**bold**`, `*italic*`/`_italic_` (not inside a word), `__underline__`,
`~~strike~~`, `||spoiler||`, `` `code` `` (any number of backticks),
`***both***`; `\` before a mark: literal. `[text](url)`; `[](url)` named by
its target (a post: its title, `› heading` with an anchor; `#heading`: its
words; else the address). `[[Title]]`, `[[Title#Heading]]`,
`[[#Heading]]`, each with `|text`. `<math>x^2</math>`. Bare `https://…` and
`<https://…>` (trailing `.,:;"')]!?` not included). `#tag`, `@name`,
`<@id>`.

Addresses: `http(s)://…`, `#heading`, the site's `/…`; anything else isn't
a link (`javascript:` stays text).

## Reference: HTML and plain

- `html::html(text, &Opts { lang, post, wiki, links })`: md-dom.mjs's
  `render` as a string (same elements and classes). `post`: headings'
  links (`/post/<id>#…`); `wiki`: lower-case title → id (`wikis(text)`
  names them; missing → `span.wiki.missing`); `links`: what textless links
  to posts show (`post_key` → title › heading; `empty_links(text)`; the
  site's `/api/links`); `lang`: callout names. Left to the page's JS: code
  colours and name links, diagrams, include parts (a link), formulas (TeX),
  callout icons.
- `plain(text)`: no marks (a wiki link its title › heading, `#tag`/`@name`
  as shown, a table row a line, elements and code blocks left out).
