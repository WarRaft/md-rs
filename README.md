# md-rs

WarRaft's Markdown: Discord's, with the site's additions. A parser whose
tree knows where each part is in the text (so one parse serves a post
shown, its marks gone, and an editor, its marks dimmed), and the HTML of
it as the site's page draws it.

Used by [website-rs](../website-rs), its only reading of a text: a
post's elements (`<title>`, `<tags>` …) and mentions, a translation's
units and what each keeps (code, addresses, formulas, `@names`), a
book's contents, an `<include>`'s section, the code checked and the
names it has, a description's words, and a post's page as HTML before
its JavaScript runs (search engines, readers without scripts).

`Doc::new(text)`: the tree with its positions as the text's bytes too
(`byte`), `headings()` with their ids; `Node::inner` (what's between its
marks), `Node::each` (every node, in order).

## The source of the rules

This crate is where the rules are. The page's parser, website-rs
`public/js/md.mjs` (the site's pages, the editor, the VS Code extension),
follows it: a rule changed here is changed there, and `check-js.sh` says
whether both give the same trees on a set of texts (a JSON string a
line; real posts and made-up ones). The rules came from md.mjs as it
was: on every post of the site and 3,000 texts made of every mark mixed,
both give the same tree.

Later the page may run this crate itself (WebAssembly), and md.mjs go.

Positions are characters (md.mjs's are UTF-16's: the same but for
characters past the BMP, emoji; marks never are those).

Not built on [parser-rs](../parser-rs): that's for languages of tokens
(a lexer, keywords, punctuation); Markdown is read by lines and by
characters, its marks meaning what's around them.

## The rules

Blocks, at a line's start:

- `# `, `## `, `### ` headings (an id each: `slug` of its words; the same
  twice: `-2`, `-3` …); `-# ` small text.
- `- `, `* `, `1. ` list items (two spaces of indent a level); items one
  after another a list, ordered as its first.
- `> ` a quoted line (`>` alone too), quoted lines together a quote;
  `>>> ` the rest of the text quoted.
- A callout: a quote whose first line is `> [!KIND]` (any case) and its
  title: `note`, `tip`, `important`, `warning`, `caution`, and a doc
  comment's tags (jassdoc's `@param x` …): `param` (its title the
  argument), `bug`, `patch`, `event`, `async`, `pure`, `commonai`. No
  title: the kind's name (`CALLOUTS`, in ru, en, zh).
- ```` ```lang ```` … ```` ``` ````: a code block (in a quote too, its
  lines each after `> `), closed by as many backticks as it opened with
  (````` ````lang ````` … ````` ```` `````: ```` ``` ```` in it is its text).
- `<math>` and `</math>` each a line of its own: a formula (LaTeX's math).
- `<include>https://warraft.org/post/<id>#heading</include>` (or
  `/post/<id>…`) a line of its own: another post's section, by its
  address (the heading as the address bar has it, %-escaped or not).
- `<table>` and `</table>` each a line of its own: HTML's table, `<tr>`
  rows of `<th>`, `<td>` cells (`colspan`, `rowspan`), a cell's content
  inline Markdown; a cell's closing tag may be left out; in code a tag
  is text.
- A post's elements (`META`: `<title>`, `<tags>`, `<reply>`, `<files>`,
  `<preview>`, `<minimap>`, `<author>`, `<tags add>`, `<tags rm>`,
  `<author add>`, `<author rm>`, `<lang>`, `<translation>`, `<native>`,
  `<map>`, `<edit>`): at a line's start of the document's own level (not
  in quotes or code), `<name>` to `</name>` across lines; what's after it
  on its line is text. Not shown in the text (the page shows them).
- Other lines together: one run of inline text (a span may cross lines).

Inline: `**bold**`, `*italic*` and `_italic_` (not inside a word),
`__underline__`, `~~strike~~`, `||spoiler||`, `` `code` `` (any number of
backticks), `***both***`; `\` before a mark: the mark as itself;
`[text](url)`, `[](url)` (Writerside's: named by what it links to: a
post its title, `› the heading's words` with an anchor; `#heading` its
words; any other its address); `[[Title]]`, `[[Title#Heading]]`, `[[#Heading]]`, each with
`|text` (a post by its title); `<math>x^2</math>`; bare `https://…` and
`<https://…>` (a trailing `.,:;"')]!?` not its); `#tag`; `@name`, `<@id>`.

Addresses: `http(s)://…`, `#heading`, the site's own `/…`; any other a
link isn't made of (`javascript:` stays text).

## HTML

`html::html(text, &Opts { lang, post, wiki })`: md-dom.mjs's `render` as
a string (the same elements and classes, the site's CSS draws it), the
text escaped, nothing of it taken as HTML. `post` its headings' links
(`/post/<id>#…`), `wiki` its wiki links' posts (a title in lower case →
an id; `wikis(text)` names them; one not there: `span.wiki.missing`),
`links` what its links with no text to other posts show (`post_key` →
title › heading; `empty_links(text)` names them; the site's
`/api/links` for the page),
`lang` callouts' names. Not drawn (the page's JavaScript does): code's
colours, the names code links, diagrams (a code block), an include's
part (a link to it), formulas (their TeX), callouts' icons.

`plain(text)`: the text without its marks (a wiki link its title ›
heading, `#tag` and `@name` as shown, a table's row a line and its cells
apart, the elements and code blocks left out).
