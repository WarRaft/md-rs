//! The site's Markdown (WarRaft, website-rs): Discord's Markdown with the
//! site's additions, parsed into a tree whose every part knows where it is
//! in the text, so one parse serves the post shown (the marks gone: html.rs)
//! and an editor (the text as typed, its marks dimmed). The rules: README.md.
//! This crate is their source: the page's parser (website-rs public/js
//! md.mjs) follows it. Positions are characters.

pub mod html;

/// A heading's anchor (its id, a link's `#…`): its words, lower case,
/// joined by `-`. The same for a wiki link's `#Heading`.
pub fn slug(s: &str) -> String {
    s.to_lowercase().split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-")
}

/// What a node is (md.mjs's `type`, with what that type has).
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Doc,
    Escape,
    Math,
    Code,
    Wiki { title: String, heading: String, anchor: String, label: bool },
    Link { href: String },
    Url { href: String },
    Hashtag { tag: String },
    Mention { name: Option<String>, id: Option<String> },
    Bold,
    Underline,
    Strike,
    Spoiler,
    Italic,
    Table,
    Row,
    Cell { head: bool, span: u32, rows: u32 },
    Codeblock { lang: String },
    Include { id: String, anchor: String },
    Mathblock,
    Meta { name: String },
    Quote,
    Callout { kind: String },
    CalloutTitle { kind: String },
    List { ordered: bool },
    Item { depth: usize },
    Heading { level: usize },
    Subtext,
}

impl Kind {
    /// A block (md.mjs's `BLOCKS`; the newline after one is its), not
    /// inline text.
    pub fn block(&self) -> bool {
        matches!(self, Kind::Meta { .. } | Kind::Heading { .. } | Kind::Subtext | Kind::Quote | Kind::Callout { .. } | Kind::CalloutTitle { .. } | Kind::List { .. } | Kind::Item { .. } | Kind::Codeblock { .. } | Kind::Mathblock | Kind::Include { .. } | Kind::Table)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Mark(usize, usize),
    Text(usize, usize),
    Node(Node),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub kind: Kind,
    pub from: usize,
    pub to: usize,
    pub parts: Vec<Part>,
}

fn node(kind: Kind, from: usize, to: usize, parts: Vec<Part>) -> Part {
    Part::Node(Node { kind, from, to, parts })
}

const PUNCT: &str = "\\*_~`|[]()<>#-.>!@";

/// md.mjs's callouts' kinds (`> [!NOTE]`), each its name when it has no title of its own: ru, en, zh.
pub const CALLOUTS: [(&str, [&str; 3]); 16] = [
    ("note", ["Заметка", "Note", "注意"]),
    ("tip", ["Совет", "Tip", "提示"]),
    ("important", ["Важно", "Important", "重要"]),
    ("warning", ["Внимание", "Warning", "警告"]),
    ("caution", ["Осторожно", "Caution", "小心"]),
    ("param", ["Параметр", "Parameter", "参数"]),
    ("bug", ["Баг", "Bug", "缺陷"]),
    ("patch", ["Патч", "Patch", "补丁"]),
    ("event", ["Событие", "Event", "事件"]),
    ("async", ["Асинхронно", "Async", "异步"]),
    ("pure", ["Чистая функция", "Pure function", "纯函数"]),
    ("effect", ["Эффект", "Effect", "副作用"]),
    ("commonai", ["Только common.ai", "common.ai only", "仅 common.ai"]),
    // What's of one platform alone: its name.
    ("jvm", ["jvm", "jvm", "jvm"]),
    ("ujapi", ["UjAPI", "UjAPI", "UjAPI"]),
    ("reforged", ["Reforged", "Reforged", "Reforged"]),
];

/// md.mjs's `META`: a post's elements.
pub const META: [&str; 23] = ["title", "tags", "reply", "files", "preview", "minimap", "author", "tags add", "tags rm", "author add", "author rm", "lang", "translation", "declaration", "map", "edit", "sidebar", "gamepath", "replaces", "elements", "carrier", "model", "texture"];

/// The text as characters, md.mjs's string.
struct Src(Vec<char>);

impl Src {
    fn at(&self, i: usize) -> Option<char> {
        self.0.get(i).copied()
    }
    /// `src[i - 1]` (none before the start).
    fn before(&self, i: usize) -> Option<char> {
        i.checked_sub(1).and_then(|j| self.at(j))
    }
    fn starts(&self, i: usize, s: &str) -> bool {
        let mut k = i;
        for c in s.chars() {
            if self.at(k) != Some(c) {
                return false;
            }
            k += 1;
        }
        true
    }
    /// `src.indexOf(s, from)`.
    fn find(&self, s: &str, from: usize) -> Option<usize> {
        let n = s.chars().count();
        (from..=self.0.len().saturating_sub(n)).find(|&j| self.starts(j, s))
    }
    fn slice(&self, a: usize, b: usize) -> String {
        self.0[a.min(self.0.len())..b.min(self.0.len())].iter().collect()
    }
    fn run(&self, i: usize, c: char) -> usize {
        let mut n = 0;
        while self.at(i + n) == Some(c) {
            n += 1;
        }
        n
    }
}

fn is_space(c: Option<char>) -> bool {
    matches!(c, Some(' ' | '\t' | '\n' | '\r'))
}

fn is_word(c: Option<char>) -> bool {
    c.is_some_and(char::is_alphanumeric)
}

fn not_space(c: Option<char>) -> bool {
    c.is_some_and(|c| !c.is_whitespace())
}

/// The web's, a heading's (`#…`), the site's own pages (`/post/<id>#…`).
fn safe_url(u: &str) -> bool {
    let lower = u.to_ascii_lowercase();
    let web = ["http://", "https://"].iter().any(|p| lower.starts_with(p) && u.len() > p.len()) && !u.chars().any(char::is_whitespace);
    let heading = u.len() > 1 && u.starts_with('#') && !u[1..].chars().any(|c| c.is_whitespace() || c == '#');
    let own = u.starts_with('/') && u[1..].chars().next().is_some_and(|c| !c.is_whitespace() && c != '/') && !u.chars().any(char::is_whitespace);
    web || heading || own
}

fn push_text(parts: &mut Vec<Part>, from: usize, to: usize) {
    if from >= to {
        return;
    }
    if let Some(Part::Text(_, end)) = parts.last_mut()
        && *end == from
    {
        *end = to;
        return;
    }
    parts.push(Part::Text(from, to));
}

/// Where `d` closes a span opened before `from` (lazily, before `to`).
fn closing(s: &Src, d: &str, from: usize, to: usize) -> Option<usize> {
    let dl = d.chars().count();
    let mut j = from + 1;
    while j + dl <= to {
        if s.at(j) == Some('\\') {
            j += 2;
            continue;
        }
        // Code inside isn't searched (its marks are its own).
        if s.at(j) == Some('`') {
            let n = s.run(j, '`');
            if let Some(end) = s.find(&"`".repeat(n), j + n)
                && end + n <= to
            {
                j = end + n;
                continue;
            }
        }
        if !s.starts(j, d) {
            j += 1;
            continue;
        }
        match d {
            "**" => {
                // `***`: the bold's end is the last two.
                if j + 3 <= to && s.at(j + 2) == Some('*') && s.at(j + 3) != Some('*') {
                    return Some(j + 1);
                }
                return Some(j);
            }
            "*" => {
                if is_space(s.before(j)) || s.before(j) == Some('*') || (j + 1 < to && s.at(j + 1) == Some('*')) {
                    j += 1;
                    continue;
                }
                return Some(j);
            }
            "_" => {
                if is_word(s.at(j + 1)) {
                    j += 1;
                    continue;
                }
                return Some(j);
            }
            "__" => {
                if s.at(j + 2) == Some('_') {
                    j += 1;
                    continue;
                }
                return Some(j);
            }
            _ => return Some(j),
        }
    }
    None
}

/// `^<?(https?://[^\s<>]*[^\s<>.,:;"')\]!?])(>?)` at `i` (up to `to`): the
/// whole's length, the address, whether a `>` ended it.
fn url_at(s: &Src, i: usize, to: usize) -> Option<(usize, String, bool)> {
    let angle = s.at(i) == Some('<');
    let start = if angle { i + 1 } else { i };
    let head = s.slice(start, (start + 8).min(to)).to_ascii_lowercase();
    let scheme = if head.starts_with("https://") {
        8
    } else if head.starts_with("http://") {
        7
    } else {
        return None;
    };
    let mut end = start + scheme;
    while end < to && s.at(end).is_some_and(|c| !c.is_whitespace() && c != '<' && c != '>') {
        end += 1;
    }
    while end > start + scheme && s.at(end - 1).is_some_and(|c| ".,:;\"')]!?".contains(c)) {
        end -= 1;
    }
    if end <= start + scheme {
        return None;
    }
    let gt = end < to && s.at(end) == Some('>');
    let whole = end - i + usize::from(gt);
    Some((whole, s.slice(start, end), gt))
}

/// Inline parts from `from` to `to`.
fn inline(s: &Src, from: usize, to: usize) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut i = from;
    while i < to {
        let c = s.at(i).unwrap_or('\0');
        // An escaped mark: shown as itself.
        if c == '\\' && i + 1 < to && s.at(i + 1).is_some_and(|n| PUNCT.contains(n)) {
            parts.push(node(Kind::Escape, i, i + 2, vec![Part::Mark(i, i + 1), Part::Text(i + 1, i + 2)]));
            i += 2;
            continue;
        }
        if c == '<' && s.starts(i, "<math>")
            && let Some(end) = s.find("</math>", i + 6)
            && end > i + 6
            && end + 7 <= to
        {
            parts.push(node(Kind::Math, i, end + 7, vec![Part::Mark(i, i + 6), Part::Text(i + 6, end), Part::Mark(end, end + 7)]));
            i = end + 7;
            continue;
        }
        if c == '`' {
            let n = s.run(i, '`');
            if let Some(end) = s.find(&"`".repeat(n), i + n)
                && end > i + n
                && end + n <= to
                && s.at(end + n) != Some('`')
            {
                parts.push(node(Kind::Code, i, end + n, vec![Part::Mark(i, i + n), Part::Text(i + n, end), Part::Mark(end, end + n)]));
                i = end + n;
                continue;
            }
        }
        // [[Title]], [[Title#Heading]], [[#Heading]], each with |text.
        if c == '[' && s.at(i + 1) == Some('[') {
            let end = s.find("]]", i + 2);
            let body = match end {
                Some(e) if e > i + 2 && e + 2 <= to => s.slice(i + 2, e),
                _ => String::new(),
            };
            if !body.is_empty() && !body.contains(['\n', '[', ']']) {
                let end = end.unwrap_or(0);
                let chars: Vec<char> = body.chars().collect();
                let bar = chars.iter().position(|&c| c == '|');
                let target: String = chars[..bar.unwrap_or(chars.len())].iter().collect();
                let (title, heading) = match target.split_once('#') {
                    Some((t, h)) => (t.trim().to_string(), h.trim().to_string()),
                    None => (target.trim().to_string(), String::new()),
                };
                let anchor = slug(&heading);
                if !title.is_empty() || !anchor.is_empty() {
                    let label = bar.is_some_and(|b| b + 1 < chars.len());
                    let p = match bar {
                        Some(b) if label => {
                            let mut v = vec![Part::Mark(i, i + 3 + b)];
                            v.extend(inline(s, i + 3 + b, end));
                            v.push(Part::Mark(end, end + 2));
                            v
                        }
                        _ => vec![Part::Mark(i, i + 2), Part::Text(i + 2, end), Part::Mark(end, end + 2)],
                    };
                    parts.push(node(Kind::Wiki { title, heading, anchor, label }, i, end + 2, p));
                    i = end + 2;
                    continue;
                }
            }
        }
        if c == '['
            && let Some(close) = s.find("](", i + 1)
            && let Some(end) = s.find(")", close + 2)
            && end > close
            && end < to
            && !s.slice(i + 1, close).contains('[')
        {
            let href = s.slice(close + 2, end);
            if safe_url(&href) {
                let mut p = vec![Part::Mark(i, i + 1)];
                p.extend(inline(s, i + 1, close));
                p.push(Part::Mark(close, end + 1));
                parts.push(node(Kind::Link { href }, i, end + 1, p));
                i = end + 1;
                continue;
            }
        }
        if (c == 'h' || c == '<')
            && let Some((whole, href, gt)) = url_at(s, i, to)
            && (c != '<' || gt)
            && (c == '<' || !is_word(s.before(i)))
        {
            let angle = c == '<';
            let len = whole - usize::from(!angle && gt);
            let p = if angle { vec![Part::Mark(i, i + 1), Part::Text(i + 1, i + len - 1), Part::Mark(i + len - 1, i + len)] } else { vec![Part::Text(i, i + len)] };
            parts.push(node(Kind::Url { href }, i, i + len, p));
            i += len;
            continue;
        }
        // #tag and @name, <@id> (a user).
        if c == '#' && !is_word(s.before(i)) && is_word(s.at(i + 1)) && i + 1 < to {
            let mut end = i + 2;
            while end < to && end - (i + 1) < 32 && s.at(end).is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-') {
                end += 1;
            }
            parts.push(node(Kind::Hashtag { tag: s.slice(i + 1, end) }, i, end, vec![Part::Mark(i, i + 1), Part::Text(i + 1, end)]));
            i = end;
            continue;
        }
        if c == '@' && !is_word(s.before(i)) {
            let mut end = i + 1;
            while end < to && end - (i + 1) < 32 && s.at(end).is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.') {
                end += 1;
            }
            if end - (i + 1) >= 2 {
                parts.push(node(Kind::Mention { name: Some(s.slice(i + 1, end)), id: None }, i, end, vec![Part::Mark(i, i + 1), Part::Text(i + 1, end)]));
                i = end;
                continue;
            }
        }
        if c == '<' && s.at(i + 1) == Some('@') {
            let mut end = i + 2;
            while end < to && s.at(end).is_some_and(|c| c.is_ascii_digit()) {
                end += 1;
            }
            let n = end - (i + 2);
            if (5..=20).contains(&n) && end < to && s.at(end) == Some('>') {
                let end = end + 1;
                parts.push(node(Kind::Mention { name: None, id: Some(s.slice(i + 2, end - 1)) }, i, end, vec![Part::Mark(i, i + 2), Part::Text(i + 2, end - 1), Part::Mark(end - 1, end)]));
                i = end;
                continue;
            }
        }
        let mut done = false;
        for (d, kind) in [("**", Kind::Bold), ("__", Kind::Underline), ("~~", Kind::Strike), ("||", Kind::Spoiler), ("*", Kind::Italic), ("_", Kind::Italic)] {
            if !s.starts(i, d) {
                continue;
            }
            let open = i + d.chars().count();
            if d == "*" && is_space(s.at(open)) {
                continue;
            }
            if d == "_" && is_word(s.before(i)) {
                continue;
            }
            let Some(j) = closing(s, d, open, to).filter(|&j| j > open) else { continue };
            let mut p = vec![Part::Mark(i, open)];
            p.extend(inline(s, open, j));
            p.push(Part::Mark(j, j + d.chars().count()));
            parts.push(node(kind, i, j + d.chars().count(), p));
            i = j + d.chars().count();
            done = true;
            break;
        }
        if done {
            continue;
        }
        push_text(&mut parts, i, i + 1);
        i += 1;
    }
    parts
}

/// The lines from `from` to `to`: each `(start, end)` (end before its `\n`).
fn lines(s: &Src, from: usize, to: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut at = from;
    while at <= to {
        let end = s.find("\n", at).filter(|&e| e <= to).unwrap_or(to);
        out.push((at, end));
        if end >= to {
            break;
        }
        at = end + 1;
    }
    out
}

/// A line's block: what it is, its mark's length.
enum LineBlock {
    Heading(usize, usize),
    Subtext(usize),
    Item { depth: usize, ordered: bool, mark: usize },
}

fn line_block(s: &Src, a: usize, b: usize) -> Option<LineBlock> {
    // `#{1,3} +` then not a space.
    let hashes = s.run(a, '#').min(b - a);
    if (1..=3).contains(&hashes) {
        let sp = s.run(a + hashes, ' ');
        if sp > 0 && a + hashes + sp < b && not_space(s.at(a + hashes + sp)) {
            return Some(LineBlock::Heading(hashes, hashes + sp));
        }
    }
    if s.starts(a, "-#") {
        let sp = s.run(a + 2, ' ');
        if sp > 0 && a + 2 + sp < b && not_space(s.at(a + 2 + sp)) {
            return Some(LineBlock::Subtext(2 + sp));
        }
    }
    let lead = s.run(a, ' ');
    let m = a + lead;
    let (marker, ordered) = match s.at(m) {
        Some('-' | '*') => (1, false),
        Some(c) if c.is_ascii_digit() => {
            let mut n = 0;
            while s.at(m + n).is_some_and(|c| c.is_ascii_digit()) {
                n += 1;
            }
            if n > 9 || s.at(m + n) != Some('.') {
                return None;
            }
            (n + 1, true)
        }
        _ => return None,
    };
    let sp = s.run(m + marker, ' ');
    if sp > 0 && m + marker + sp < b && not_space(s.at(m + marker + sp)) {
        return Some(LineBlock::Item { depth: lead / 2, ordered, mark: lead + marker + sp });
    }
    None
}

/// `<(/?)(tr|th|td)((?:\s+(?:colspan|rowspan)="?\d{1,2}"?)*)\s*>` at `j`:
/// its length, whether it closes, its name, its attributes as written.
fn table_tag(s: &Src, j: usize) -> Option<(usize, bool, String, String)> {
    if s.at(j) != Some('<') {
        return None;
    }
    let mut k = j + 1;
    let closing = s.at(k) == Some('/');
    if closing {
        k += 1;
    }
    let name = ["tr", "th", "td"].into_iter().find(|n| s.starts(k, n))?;
    k += 2;
    let attrs_from = k;
    loop {
        let mut p = k;
        let ws = (0..).take_while(|&n| s.at(p + n).is_some_and(char::is_whitespace)).count();
        if ws == 0 {
            break;
        }
        p += ws;
        if !(s.starts(p, "colspan") || s.starts(p, "rowspan")) {
            break;
        }
        p += 7;
        if s.at(p) != Some('=') {
            break;
        }
        p += 1;
        if s.at(p) == Some('"') {
            p += 1;
        }
        let digits = (0..2).take_while(|&n| s.at(p + n).is_some_and(|c| c.is_ascii_digit())).count();
        if digits == 0 {
            break;
        }
        p += digits;
        if s.at(p) == Some('"') {
            p += 1;
        }
        k = p;
    }
    let attrs = s.slice(attrs_from, k);
    while s.at(k).is_some_and(char::is_whitespace) {
        k += 1;
    }
    if s.at(k) != Some('>') {
        return None;
    }
    Some((k + 1 - j, closing, name.to_string(), attrs))
}

fn attr(attrs: &str, name: &str) -> u32 {
    attrs.find(name).map(|i| attrs[i + name.len()..].trim_start_matches(['=', '"']).chars().take_while(char::is_ascii_digit).collect::<String>()).and_then(|d| d.parse().ok()).unwrap_or(1)
}

/// A table, HTML's (md.mjs's `tableAt`).
fn table_at(s: &Src, a: usize, to: usize) -> Option<Node> {
    if !s.starts(a, "<table>") {
        return None;
    }
    let first = s.find("\n", a).filter(|&f| f < to)?;
    if !s.slice(a + 7, first).trim().is_empty() {
        return None;
    }
    let close = s.find("\n</table>", first.saturating_sub(1)).filter(|&c| c + 9 <= to)?;
    let end = close + 9;
    let mut parts = vec![Part::Mark(a, first + 1)];
    let mut row: Option<Node> = None;
    let mut cell: Option<Node> = None;
    let mut at = first + 1;
    let up_to = |b: usize, at: &mut usize, row: &mut Option<Node>, cell: &mut Option<Node>, parts: &mut Vec<Part>| {
        if b <= *at {
            return;
        }
        if let Some(c) = cell {
            c.parts.extend(inline(s, *at, b));
            c.to = b;
        } else {
            row.as_mut().map_or(&mut *parts, |r| &mut r.parts).push(Part::Mark(*at, b));
        }
        *at = b;
    };
    let end_cell = |row: &mut Option<Node>, cell: &mut Option<Node>| {
        if let (Some(c), Some(r)) = (cell.take(), row.as_mut()) {
            r.parts.push(Part::Node(c));
        }
    };
    let mut j = at;
    while j < close + 1 {
        let Some((len, closing, name, attrs)) = table_tag(s, j) else {
            j += 1;
            continue;
        };
        let m = j;
        j += len;
        // In code (`...`) a tag is a cell's text.
        if cell.is_some() && s.slice(at, m).matches('`').count() % 2 == 1 {
            continue;
        }
        up_to(m, &mut at, &mut row, &mut cell, &mut parts);
        if name == "tr" {
            end_cell(&mut row, &mut cell);
            if let Some(r) = row.take() {
                parts.push(Part::Node(r));
            }
            if !closing {
                row = Some(Node { kind: Kind::Row, from: m, to: m, parts: Vec::new() });
            }
        } else if !closing && row.is_some() {
            end_cell(&mut row, &mut cell);
            cell = Some(Node { kind: Kind::Cell { head: name == "th", span: attr(&attrs, "colspan"), rows: attr(&attrs, "rowspan") }, from: m + len, to: m + len, parts: Vec::new() });
        } else if closing && cell.is_some() {
            end_cell(&mut row, &mut cell);
            if let Some(r) = row.as_mut() {
                r.parts.push(Part::Mark(m, m + len));
                r.to = m + len;
            }
            at = m + len;
            continue;
        }
        row.as_mut().map_or(&mut parts, |r| &mut r.parts).push(Part::Mark(m, m + len));
        at = m + len;
        if let Some(r) = row.as_mut() {
            r.to = at;
        }
    }
    up_to(close + 1, &mut at, &mut row, &mut cell, &mut parts);
    end_cell(&mut row, &mut cell);
    if let Some(r) = row.take() {
        parts.push(Part::Node(r));
    }
    parts.push(Part::Mark(close + 1, end));
    Some(Node { kind: Kind::Table, from: a, to: end, parts })
}

/// The element starting at `a`: its name, where its text starts and ends, its end.
fn meta_at(s: &Src, a: usize, to: usize) -> Option<(String, usize, usize, usize)> {
    if s.at(a) != Some('<') {
        return None;
    }
    let head = s.slice(a + 1, (a + 14).min(to));
    let gt = head.find('>')?;
    let name = &head[..gt];
    let ok = !name.is_empty() && name.split(' ').count() <= 2 && name.split(' ').all(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase()));
    if !ok || !META.contains(&name) {
        return None;
    }
    let open = a + 2 + name.chars().count();
    let closer = name.split(' ').next().unwrap_or(name);
    let close = s.find(&format!("</{closer}>"), open)?;
    let end = close + closer.len() + 3;
    if end > to {
        return None;
    }
    Some((name.to_string(), open, close, end))
}

/// `<include>…/post/<id>[#heading]…</include>` on the line `a..b`: its id,
/// its heading, where its address ends.
fn include_at(s: &Src, a: usize, b: usize) -> Option<(String, String, usize)> {
    let line = s.slice(a, b);
    let rest = line.strip_prefix("<include>")?;
    let close = rest.find("</include>")?;
    if !rest[close + 10..].trim().is_empty() {
        return None;
    }
    let inner = &rest[..close];
    let t = inner.trim_start();
    let lower = t.to_ascii_lowercase();
    let after_host = if lower.starts_with("http://") || lower.starts_with("https://") {
        let scheme = if lower.starts_with("https") { 8 } else { 7 };
        let host_end = t[scheme..].find(|c: char| c == '/' || c.is_whitespace() || c == '<' || c == '>').map(|i| i + scheme)?;
        if host_end == scheme {
            return None;
        }
        &t[host_end..]
    } else {
        t
    };
    let id_part = after_host.strip_prefix("/post/")?;
    let id: String = id_part.chars().take(24).collect();
    if id.len() != 24 || !id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    let mut r = &id_part[24..];
    r = r.strip_prefix('/').unwrap_or(r);
    let mut anchor = String::new();
    if let Some(h) = r.strip_prefix('#') {
        let n = h.find(|c: char| c.is_whitespace() || c == '<' || c == '>').unwrap_or(h.len());
        anchor = h[..n].to_string();
        r = &h[n..];
    }
    if !r.trim().is_empty() {
        return None;
    }
    // Its letters %-escaped or not.
    let decoded = percent_decode(&anchor).unwrap_or(anchor);
    Some((id, decoded, a + 9 + inner.chars().count()))
}

fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let h = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(h, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// A quote's `parts` end with a list (and its line's newline, taken off
/// then) that `line`, the next line's blocks, goes on: that list.
fn list_going_on<'a>(parts: &'a mut Vec<Part>, line: &[Part]) -> Option<&'a mut Node> {
    let [Part::Node(next)] = line else { return None };
    let [.., Part::Node(last), Part::Text(..)] = parts.as_slice() else { return None };
    if !matches!(next.kind, Kind::List { .. }) || last.kind != next.kind {
        return None;
    }
    parts.pop();
    match parts.last_mut() {
        Some(Part::Node(n)) => Some(n),
        _ => None,
    }
}

/// A quoted line (`> …`, or `>` alone).
fn quoted(s: &Src, (a, b): (usize, usize)) -> bool {
    s.starts(a, "> ") || (s.at(a) == Some('>') && a + 1 == b)
}

/// `> [!KIND] ` at a line's start: its kind (lower case) and the mark's length.
fn callout_at(s: &Src, a: usize, b: usize) -> Option<(String, usize)> {
    if !s.starts(a, "> [!") {
        return None;
    }
    let mut k = a + 4;
    while k < b && s.at(k).is_some_and(|c| c.is_ascii_alphabetic()) {
        k += 1;
    }
    if k == a + 4 || s.at(k) != Some(']') {
        return None;
    }
    let kind = s.slice(a + 4, k).to_lowercase();
    k += 1;
    while k < b && matches!(s.at(k), Some(' ' | '\t')) {
        k += 1;
    }
    Some((kind, k - a))
}

fn lang_ok(l: &str, empty: bool) -> bool {
    (empty || !l.is_empty()) && l.chars().all(|c| c.is_ascii_alphanumeric() || "_+#.-".contains(c))
}

/// The blocks from `from` to `to` (`quotes`: whether `>` quotes here; `top`: the document's own level).
fn blocks(s: &Src, from: usize, to: usize, quotes: bool, top: bool) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    let ls = lines(s, from, to);
    let mut k = 0;
    let newline = |parts: &mut Vec<Part>, end: usize| {
        if end < to {
            push_text(parts, end, end + 1);
        }
    };
    // On from the line a block ending at `end` ends on: the rest of it text.
    let on_from = |parts: &mut Vec<Part>, k: &mut usize, end: usize| {
        while *k < ls.len() && ls[*k].1 < end {
            *k += 1;
        }
        if *k < ls.len() {
            let e = ls[*k].1;
            push_text(parts, end, e);
            if e < to {
                push_text(parts, e, e + 1);
            }
            *k += 1;
        }
    };
    while k < ls.len() {
        let (a, b) = ls[k];
        // A code block: ```lang, its lines, ``` (as many backticks as it
        // opened with, or more: ```` lets ``` be its text).
        let n = s.run(a, '`');
        if n >= 3
            && let Some(close) = s.find(&"`".repeat(n), a + n).filter(|&c| c + n <= to)
        {
            let first = s.slice(a + n, b.min(close));
            let lang = if close > b && lang_ok(&first, false) { first } else { String::new() };
            let body = a + n + if lang.is_empty() { 0 } else { lang.chars().count() + 1 };
            let mut p = vec![Part::Mark(a, body)];
            if close > body {
                p.push(Part::Text(body, close));
            }
            p.push(Part::Mark(close, close + n));
            parts.push(node(Kind::Codeblock { lang }, a, close + n, p));
            on_from(&mut parts, &mut k, close + n);
            continue;
        }
        if let Some((id, anchor, end)) = include_at(s, a, b) {
            parts.push(node(Kind::Include { id, anchor }, a, b, vec![Part::Mark(a, a + 9), Part::Text(a + 9, end), Part::Mark(end, b)]));
            newline(&mut parts, b);
            k += 1;
            continue;
        }
        // A formula's block: `<math>` and `</math>` each a line of its own.
        if s.slice(a, b).trim() == "<math>" {
            let close = (k + 1..ls.len()).find_map(|e| {
                let l = s.slice(ls[e].0, ls[e].1);
                (l.trim() == "</math>").then(|| ls[e].0 + l.chars().take_while(|&c| c != '<').count())
            });
            if let Some(close) = close {
                let open = a + s.slice(a, b).chars().take_while(|&c| c != '<').count() + 6;
                parts.push(node(Kind::Mathblock, a, close + 7, vec![Part::Mark(a, open), Part::Text(open, close), Part::Mark(close, close + 7)]));
                on_from(&mut parts, &mut k, close + 7);
                continue;
            }
        }
        if let Some(t) = table_at(s, a, to) {
            let end = t.to;
            parts.push(Part::Node(t));
            on_from(&mut parts, &mut k, end);
            continue;
        }
        if top && let Some((name, open, close, end)) = meta_at(s, a, to) {
            let mut p = vec![Part::Mark(a, open)];
            if close > open {
                p.push(Part::Text(open, close));
            }
            p.push(Part::Mark(close, end));
            parts.push(node(Kind::Meta { name }, a, end, p));
            on_from(&mut parts, &mut k, end);
            continue;
        }
        if quotes && s.starts(a, ">>> ") {
            let mut p = vec![Part::Mark(a, a + 4)];
            p.extend(blocks(s, a + 4, to, false, false));
            parts.push(node(Kind::Quote, a, to, p));
            break;
        }
        if quotes && quoted(s, (a, b)) {
            // Quoted lines together: each its mark and its line's blocks.
            let mut q = Node { kind: Kind::Quote, from: a, to: b, parts: Vec::new() };
            let c = callout_at(s, a, b).filter(|(kind, _)| CALLOUTS.iter().any(|(k, _)| k == kind));
            let mut first = c.is_some();
            if let Some((kind, _)) = &c {
                q.kind = Kind::Callout { kind: kind.clone() };
            }
            while k < ls.len() && quoted(s, ls[k]) {
                let qa = ls[k].0;
                let mut qb = ls[k].1;
                let m = (qa + 2).min(qb);
                if first {
                    let (kind, len) = c.clone().unwrap_or_default();
                    let t = a + len;
                    q.parts.push(Part::Mark(qa, t));
                    q.parts.push(node(Kind::CalloutTitle { kind }, t, qb, inline(s, t, qb)));
                    first = false;
                } else if s.starts(m, "```") {
                    // A code block in it: its lines each after its `> `,
                    // closed by as many backticks as it opened with.
                    let fence = "`".repeat(s.run(m, '`'));
                    let is_q = |i: usize| i < ls.len() && quoted(s, ls[i]);
                    let mut e = k + 1;
                    while is_q(e) && !s.starts((ls[e].0 + 2).min(ls[e].1), &fence) {
                        e += 1;
                    }
                    let lang = s.slice(m + fence.len(), qb);
                    let lang_fits = lang_ok(&lang, true);
                    if !is_q(e) || !lang_fits || e == k + 1 {
                        q.parts.push(Part::Mark(qa, m));
                        q.parts.extend(blocks(s, m, qb, false, false));
                    } else {
                        let (ea, eb) = ls[e];
                        let mut code = Node { kind: Kind::Codeblock { lang }, from: m, to: eb, parts: vec![Part::Mark(m, qb + 1)] };
                        for &(la, lb) in &ls[k + 1..e] {
                            let c = (la + 2).min(lb);
                            code.parts.push(Part::Mark(la, c));
                            code.parts.push(Part::Text(c, lb + 1));
                        }
                        code.parts.push(Part::Mark(ea, eb));
                        q.parts.push(Part::Mark(qa, m));
                        q.parts.push(Part::Node(code));
                        k = e;
                        qb = eb;
                    }
                } else {
                    let line = blocks(s, m, qb, false, false);
                    if let Some(list) = list_going_on(&mut q.parts, &line) {
                        // An item after an item: the same list's.
                        list.parts.push(Part::Text(qa - 1, qa));
                        list.parts.push(Part::Mark(qa, m));
                        list.parts.extend(line.into_iter().flat_map(|p| if let Part::Node(l) = p { l.parts } else { Vec::new() }));
                        list.to = qb;
                    } else {
                        q.parts.push(Part::Mark(qa, m));
                        q.parts.extend(line);
                    }
                }
                q.to = qb;
                k += 1;
                if k < ls.len() && quoted(s, ls[k]) {
                    push_text(&mut q.parts, qb, qb + 1);
                }
            }
            let end = q.to;
            parts.push(Part::Node(q));
            newline(&mut parts, end);
            continue;
        }
        let bl = line_block(s, a, b);
        if let Some(LineBlock::Item { ordered, .. }) = bl {
            // Items together: a list (ordered as its first).
            let mut list = Node { kind: Kind::List { ordered }, from: a, to: b, parts: Vec::new() };
            while k < ls.len() {
                let (ia, ib) = ls[k];
                let Some(LineBlock::Item { depth, ordered: o, mark }) = line_block(s, ia, ib) else { break };
                if o != ordered {
                    break;
                }
                let mut p = vec![Part::Mark(ia, ia + mark)];
                p.extend(inline(s, ia + mark, ib));
                list.parts.push(node(Kind::Item { depth }, ia, ib, p));
                list.to = ib;
                k += 1;
                if k < ls.len() && matches!(line_block(s, ls[k].0, ls[k].1), Some(LineBlock::Item { ordered: o, .. }) if o == ordered) {
                    push_text(&mut list.parts, ib, ib + 1);
                }
            }
            let end = list.to;
            parts.push(Part::Node(list));
            newline(&mut parts, end);
            continue;
        }
        if let Some(bl) = bl {
            let (kind, mark) = match bl {
                LineBlock::Heading(level, mark) => (Kind::Heading { level }, mark),
                LineBlock::Subtext(mark) => (Kind::Subtext, mark),
                LineBlock::Item { .. } => unreachable!(),
            };
            let mut p = vec![Part::Mark(a, a + mark)];
            p.extend(inline(s, a + mark, b));
            parts.push(node(kind, a, b, p));
            newline(&mut parts, b);
            k += 1;
            continue;
        }
        // Plain lines together: one run of inline text.
        let mut end = k;
        while end + 1 < ls.len() {
            let (na, nb) = ls[end + 1];
            if s.starts(na, "```") || s.slice(na, nb).trim() == "<math>" || s.starts(na, "<include>") || (quotes && s.starts(na, ">")) || line_block(s, na, nb).is_some() || (top && meta_at(s, na, to).is_some()) || table_at(s, na, to).is_some() {
                break;
            }
            end += 1;
        }
        let pb = ls[end].1;
        parts.extend(inline(s, a, pb));
        newline(&mut parts, pb);
        k = end + 1;
    }
    parts
}

impl Node {
    /// What's between its marks: from after those it opens with to before
    /// those it closes with (a heading's words, a cell's content …).
    pub fn inner(&self) -> (usize, usize) {
        let first = self.parts.iter().position(|p| !matches!(p, Part::Mark(..)));
        let last = self.parts.iter().rposition(|p| !matches!(p, Part::Mark(..)));
        let start = |p: &Part| match p {
            Part::Mark(a, _) | Part::Text(a, _) => *a,
            Part::Node(n) => n.from,
        };
        let end = |p: &Part| match p {
            Part::Mark(_, b) | Part::Text(_, b) => *b,
            Part::Node(n) => n.to,
        };
        match (first, last) {
            (Some(f), Some(l)) => (start(&self.parts[f]), end(&self.parts[l])),
            // Marks only: the place between them.
            _ => {
                let at = self.parts.iter().take_while(|p| matches!(p, Part::Mark(..))).last().map_or(self.from, end);
                (at, at)
            }
        }
    }

    /// Each node in it (itself first), in the text's order, with how deep it is.
    pub fn each(&self, f: &mut impl FnMut(&Node, usize)) {
        fn go(n: &Node, depth: usize, f: &mut impl FnMut(&Node, usize)) {
            f(n, depth);
            for p in &n.parts {
                if let Part::Node(c) = p {
                    go(c, depth + 1, f);
                }
            }
        }
        go(self, 0, f);
    }
}

/// A text parsed, its positions as the text's bytes too (what a Rust
/// string is cut by).
pub struct Doc {
    pub root: Node,
    chars: Vec<char>,
    bytes: Vec<usize>,
}

impl Doc {
    pub fn new(src: &str) -> Doc {
        let (root, chars) = parse(src);
        let mut bytes: Vec<usize> = src.char_indices().map(|(b, _)| b).collect();
        bytes.push(src.len());
        Doc { root, chars, bytes }
    }

    /// A position's byte.
    pub fn byte(&self, i: usize) -> usize {
        self.bytes[i.min(self.bytes.len() - 1)]
    }

    /// The text from `a` to `b` (positions).
    pub fn text(&self, a: usize, b: usize) -> String {
        self.chars[a.min(self.chars.len())..b.min(self.chars.len())].iter().collect()
    }

    /// The text's characters.
    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    /// A node's text without its marks.
    pub fn words(&self, n: &Node) -> String {
        words(n, &self.chars)
    }

    /// Its headings, in order.
    pub fn headings(&self) -> Vec<Heading> {
        headings(&self.root, &self.chars)
    }
}

/// A node's text without its marks.
fn words(n: &Node, chars: &[char]) -> String {
    let mut out = String::new();
    for p in &n.parts {
        match p {
            Part::Text(a, b) => out.extend(&chars[(*a).min(chars.len())..(*b).min(chars.len())]),
            Part::Mark(..) => {}
            Part::Node(c) => out += &words(c, chars),
        }
    }
    out
}

/// A heading: its level (1-3), its words, its id (`slug` of its words;
/// one met again `-2`, `-3` …; none for no words), where it is, whether
/// it's the document's own (not in a quote or a list).
#[derive(Debug, Clone, PartialEq)]
pub struct Heading {
    pub level: usize,
    pub words: String,
    pub id: String,
    pub from: usize,
    pub to: usize,
    pub top: bool,
}

/// The headings of a tree, in order, ids as the page gives them.
pub fn headings(root: &Node, chars: &[char]) -> Vec<Heading> {
    let mut ids: Vec<String> = Vec::new();
    let mut out = Vec::new();
    root.each(&mut |n, depth| {
        let Kind::Heading { level } = n.kind else { return };
        let words = words(n, chars);
        let base = slug(&words);
        let mut id = base.clone();
        if !base.is_empty() {
            let mut k = 2;
            while ids.contains(&id) {
                id = format!("{base}-{k}");
                k += 1;
            }
            ids.push(id.clone());
        }
        out.push(Heading { level, words, id, from: n.from, to: n.to, top: depth == 1 });
    });
    out
}

/// A post's address (`/post/<id>`, the site's own `https://warraft.org/post/<id>`),
/// `#heading` or not: its id and the heading's anchor (decoded).
pub fn post_of(href: &str) -> Option<(String, String)> {
    let path = href.strip_prefix("https://warraft.org").unwrap_or(href);
    let rest = path.strip_prefix("/post/")?;
    let id: String = rest.chars().take(24).collect();
    if id.len() != 24 || !id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    let anchor = match &rest[24..] {
        "" => String::new(),
        r => {
            let a = r.strip_prefix('#')?;
            percent_decode(a).unwrap_or_else(|| a.to_string())
        }
    };
    Some((id, anchor))
}

/// The key a link to another post is named by (`Opts::links`): its id,
/// `id#anchor` with a heading.
pub fn post_key(id: &str, anchor: &str) -> String {
    if anchor.is_empty() { id.to_string() } else { format!("{id}#{anchor}") }
}

/// The links with no text of a text to other posts (`[](/post/<id>#h)`:
/// shown as that post's title › heading): their ids and anchors, each once.
pub fn empty_links(src: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    parse(src).0.each(&mut |n, _| {
        if let Kind::Link { href } = &n.kind
            && n.parts.iter().all(|p| matches!(p, Part::Mark(..)))
            && let Some(l) = post_of(href)
            && !out.contains(&l)
        {
            out.push(l);
        }
    });
    out
}

/// A text parsed: the document's node, and the text as its positions count.
pub fn parse(src: &str) -> (Node, Vec<char>) {
    let s = Src(src.chars().collect());
    let parts = blocks(&s, 0, s.0.len(), true, true);
    (Node { kind: Kind::Doc, from: 0, to: s.0.len(), parts }, s.0)
}

/// The titles a text's wiki links name (each once, as written).
pub fn wikis(src: &str) -> Vec<String> {
    fn walk(n: &Node, out: &mut Vec<String>) {
        if let Kind::Wiki { title, .. } = &n.kind
            && !title.is_empty()
            && !out.contains(title)
        {
            out.push(title.clone());
        }
        for p in &n.parts {
            if let Part::Node(c) = p {
                walk(c, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(&parse(src).0, &mut out);
    out
}


/// The text without its marks (what's read: a list's preview): its text,
/// a wiki link without its own text as its title › heading, the post's
/// elements and code blocks left out.
pub fn plain(src: &str) -> String {
    fn walk(n: &Node, s: &[char], out: &mut String) {
        for p in &n.parts {
            match p {
                Part::Text(a, b) => out.extend(&s[*a..*b]),
                Part::Mark(..) => {}
                Part::Node(c) => match &c.kind {
                    Kind::Wiki { title, heading, label: false, .. } => out.push_str(&[title.as_str(), heading.as_str()].iter().filter(|w| !w.is_empty()).copied().collect::<Vec<_>>().join(" › ")),
                    Kind::Meta { .. } | Kind::Codeblock { .. } => {}
                    // As shown: `#tag`, `@name`.
                    Kind::Hashtag { .. } | Kind::Mention { .. } => out.extend(&s[c.from..c.to]),
                    // A row a line, its cells apart.
                    Kind::Row => {
                        walk(c, s, out);
                        out.push('\n');
                    }
                    Kind::Cell { .. } => {
                        walk(c, s, out);
                        out.push(' ');
                    }
                    _ => walk(c, s, out),
                },
            }
        }
    }
    let (doc, s) = parse(src);
    let mut out = String::new();
    walk(&doc, &s, &mut out);
    out.trim().to_string()
}

#[cfg(test)]
mod tests;
