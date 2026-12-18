use crate::text::{MENTION_SCHEME, openable, shortcodes};
use crate::{
    MarkdownBlock, MarkdownBlockKind, MarkdownCodeBlock, MarkdownDocument, MarkdownMarks,
    MarkdownOptions,
};
use crate::{MarkdownLinkRange, MarkdownText};
use rouge_editor::{
    ATOM_CHAR, Allowed, Atom, AtomKindId, AtomSpec, AttrKind, AttrSpec, Attrs, BlockId, BlockRef,
    Document, EditError, Filter, Fragment, KindId, KindSpec, Mark, MarkId, MarkSpec, Node, Ranged,
    ReplicaId, Schema, Selection, TextModel, Transaction,
};
use rouge_syntax::resolve_language;
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

const HREF: &str = "href";
const ID: &str = "id";
const LABEL: &str = "label";
const LANGUAGE: &str = "language";
const OPENING: &str = "opening";

pub trait MentionSyntax: Debug + Send + Sync {
    fn write(&self, id: &str, label: &str) -> String;

    fn find(&self, _text: &str) -> Option<(Range<usize>, String)> {
        None
    }

    fn label(&self, id: &str) -> String {
        format!("@{id}")
    }
}

#[derive(Debug)]
struct MentionLinks;

impl MentionSyntax for MentionLinks {
    fn write(&self, id: &str, label: &str) -> String {
        format!("[{}]({MENTION_SCHEME}{id})", escape(label, false))
    }
}

type ShortcodeLookup = Rc<dyn Fn(&str) -> bool>;

#[derive(Clone)]
pub struct RichText {
    schema: Arc<Schema>,
    mentions: Arc<dyn MentionSyntax>,
    shortcode_lookup: Option<ShortcodeLookup>,
    word_replacement: Option<fn(&str) -> Option<&'static str>>,
    pub bold: MarkId,
    pub italic: MarkId,
    pub strike: MarkId,
    pub code: MarkId,
    pub link: MarkId,
    pub mention: AtomKindId,
    pub shortcode: AtomKindId,
    pub paragraph: KindId,
    pub headings: [KindId; 6],
    pub table: KindId,
    pub rule: KindId,
    pub bullet: KindId,
    pub ordered: KindId,
    pub quote: KindId,
    pub code_block: KindId,
}

impl Debug for RichText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RichText")
            .field("schema", &self.schema)
            .finish_non_exhaustive()
    }
}

impl Default for RichText {
    fn default() -> Self {
        Self::new()
    }
}

impl RichText {
    pub fn new() -> Self {
        let mut builder = Schema::builder();
        let bold = builder.mark(MarkSpec::new("bold"));
        let italic = builder.mark(MarkSpec::new("italic"));
        let strike = builder.mark(MarkSpec::new("strike"));
        let code = builder.mark(
            MarkSpec::new("code")
                .inclusive(false)
                .excludes(Allowed::only(["bold", "italic", "strike"])),
        );
        let link = builder.mark(
            MarkSpec::new("link")
                .inclusive(false)
                .attr(AttrSpec::new(HREF, AttrKind::Text)),
        );
        let mention = builder.atom(
            AtomSpec::new("mention")
                .attr(AttrSpec::new(ID, AttrKind::Text))
                .attr(AttrSpec::new(LABEL, AttrKind::Text)),
        );
        let shortcode =
            builder.atom(AtomSpec::new("shortcode").attr(AttrSpec::new(LABEL, AttrKind::Text)));
        let paragraph = builder.kind(KindSpec::new("paragraph", TextModel::Text));
        let headings = ["h1", "h2", "h3", "h4", "h5", "h6"]
            .map(|name| builder.kind(KindSpec::new(name, TextModel::Text)));
        let table = builder.kind(KindSpec::new("table", TextModel::Text));
        let rule = builder.kind(KindSpec::new("rule", TextModel::Text));
        let bullet = builder.kind(KindSpec::new("bullet", TextModel::Text));
        let ordered = builder.kind(KindSpec::new("ordered", TextModel::Text));
        let quote = builder.kind(KindSpec::new("quote", TextModel::Text));
        let code_block = builder.kind(
            KindSpec::new("code_block", TextModel::Text)
                .marks(Allowed::None)
                .attr(AttrSpec::new(LANGUAGE, AttrKind::Text))
                .attr(AttrSpec::new(OPENING, AttrKind::Bool)),
        );
        Self {
            schema: builder.build().expect("the rich text schema is valid"),
            mentions: Arc::new(MentionLinks),
            shortcode_lookup: None,
            word_replacement: None,
            bold,
            italic,
            strike,
            code,
            link,
            mention,
            shortcode,
            paragraph,
            headings,
            table,
            rule,
            bullet,
            ordered,
            quote,
            code_block,
        }
    }

    pub fn mentions(mut self, mentions: impl MentionSyntax + 'static) -> Self {
        self.mentions = Arc::new(mentions);
        self
    }

    pub fn shortcodes(mut self, known: impl Fn(&str) -> bool + 'static) -> Self {
        self.shortcode_lookup = Some(Rc::new(known));
        self
    }

    pub fn word_replacement(mut self, lookup: fn(&str) -> Option<&'static str>) -> Self {
        self.word_replacement = Some(lookup);
        self
    }

    pub fn schema(&self) -> &Arc<Schema> {
        &self.schema
    }

    pub fn link_mark(&self, href: &str) -> Mark {
        Mark::new(self.link).with_attrs(Attrs::new().with(HREF, href))
    }

    pub fn mention_atom(&self, id: &str, label: &str) -> Atom {
        Atom::new(self.mention).with_attrs(Attrs::new().with(ID, id).with(LABEL, label))
    }

    pub fn allows_shortcode(&self, doc: &Document, range: Range<usize>, prefix: &str) -> bool {
        prefix.matches('`').count().is_multiple_of(2)
            && !doc
                .marks(range)
                .iter()
                .any(|mark| [self.code, self.link].contains(&mark.value.kind))
    }

    pub fn shortcode_atom(&self, value: &str) -> Option<Atom> {
        let name = value.strip_prefix(':')?.strip_suffix(':')?;
        self.shortcode_lookup.as_ref()?(name)
            .then(|| Atom::new(self.shortcode).with_attrs(Attrs::new().with(LABEL, value)))
    }

    pub fn label<'a>(&self, mention: &'a Attrs) -> &'a str {
        text_attr(mention, LABEL)
    }

    pub fn rules(&self) -> MarkdownRules {
        MarkdownRules { rich: self.clone() }
    }

    pub fn document(&self, replica: ReplicaId, markdown: &str) -> Result<Document, EditError> {
        let mut nodes = self.fragment(markdown).nodes().to_vec();
        if nodes.is_empty() {
            nodes.push(Node::new(self.paragraph));
        }
        Document::new(replica, self.schema.clone(), nodes)
    }

    pub fn fragment(&self, markdown: &str) -> Fragment {
        let options = MarkdownOptions {
            hard_breaks: true,
            ..MarkdownOptions::default()
        };
        let mut nodes = Vec::new();
        let mut prose = false;
        for block in MarkdownDocument::parse_with(markdown, options).blocks() {
            let next = matches!(
                block.kind,
                MarkdownBlockKind::Paragraph { .. }
                    | MarkdownBlockKind::Heading { .. }
                    | MarkdownBlockKind::Rule
            );
            if prose && next {
                nodes.push(Node::new(self.paragraph));
            }
            prose = next;
            self.read(block, markdown, self.paragraph, 0, &mut nodes);
        }
        Fragment::from_nodes(nodes)
    }

    pub fn markdown(&self, doc: &Document) -> String {
        let blocks: Vec<BlockRef<'_>> = doc.blocks().collect();
        let groups = blocks.chunk_by(|a, b| self.group(a) == self.group(b));
        let written: Vec<String> = groups.map(|group| self.write_group(doc, group)).collect();
        written.join("\n\n")
    }

    pub fn code_blocks(&self, doc: &Document) -> BTreeMap<usize, MarkdownCodeBlock> {
        let blocks: Vec<_> = doc.blocks().collect();
        blocks
            .chunk_by(|a, b| self.group(a) == self.group(b))
            .filter_map(|group| {
                let first = group.first()?;
                let Group::Code(language) = self.group(first) else {
                    return None;
                };
                let range = first.range().start..group.last()?.range().end;
                let source: String = doc.text_for_range(range).collect();
                let label = (!language.is_empty()).then_some(language.as_str());
                Some((first.index(), MarkdownCodeBlock::new(label, &source)))
            })
            .collect()
    }

    pub fn set_code_language(
        &self,
        tx: &mut Transaction,
        first: BlockId,
        language: &str,
    ) -> Result<(), EditError> {
        let block = tx.doc().block(first)?;
        let group = self.group(&block);
        if !matches!(group, Group::Code(_)) {
            return Ok(());
        }
        let ids: Vec<_> = tx
            .doc()
            .blocks()
            .skip(block.index())
            .take_while(|line| self.group(line) == group)
            .map(|line| line.id())
            .collect();
        for id in ids {
            tx.retype(id, self.code_block, code_attrs(language))?;
        }
        Ok(())
    }

    pub fn fence_opener(&self, block: &BlockRef<'_>) -> Option<String> {
        if block.kind() != self.code_block || block.attrs().get(OPENING).is_none() {
            return None;
        }
        let hint = block.text().to_string();
        if !hint.is_empty() {
            if !hint
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '#'))
            {
                return None;
            }
            resolve_language(&hint, "")?;
        }
        Some(hint)
    }

    pub fn heading_level(&self, kind: KindId) -> Option<usize> {
        self.headings
            .iter()
            .position(|heading| *heading == kind)
            .map(|index| index + 1)
    }

    pub fn ordinal(&self, doc: &Document, block: &BlockRef<'_>) -> usize {
        let mut number = 1;
        for index in (0..block.index()).rev() {
            let Some(before) = doc.block_at(index) else {
                break;
            };
            if before.depth() > block.depth() {
                continue;
            }
            if before.depth() < block.depth() || before.kind() != block.kind() {
                break;
            }
            number += 1;
        }
        number
    }

    fn read(
        &self,
        block: &MarkdownBlock,
        source: &str,
        kind: KindId,
        depth: usize,
        nodes: &mut Vec<Node>,
    ) {
        match &block.kind {
            MarkdownBlockKind::Heading { level, content } => {
                self.lines(
                    content,
                    self.headings[usize::from(*level) - 1],
                    depth,
                    nodes,
                );
            }
            MarkdownBlockKind::Paragraph { content }
            | MarkdownBlockKind::HtmlFallback { content } => {
                self.lines(content, kind, depth, nodes);
            }
            MarkdownBlockKind::Rule => nodes.push(Node::new(self.rule).text("---").at_depth(depth)),
            MarkdownBlockKind::BlockQuote { blocks } => {
                for block in blocks {
                    self.read(block, source, self.quote, 0, nodes);
                }
            }
            MarkdownBlockKind::List { ordered, items, .. } => {
                let kind = if *ordered { self.ordered } else { self.bullet };
                for item in items {
                    self.lines(&item.content, kind, item.depth, nodes);
                    for block in &item.blocks {
                        self.read(block, source, kind, item.depth, nodes);
                    }
                }
            }
            MarkdownBlockKind::CodeBlock(code) => {
                let mut lines: Vec<&str> = code.lines().iter().map(|l| code.line_text(l)).collect();
                if lines.is_empty() {
                    lines.push("");
                }
                for line in lines {
                    let node = Node::new(self.code_block).text(line);
                    nodes.push(match code.language() {
                        Some(language) => node.attr(LANGUAGE, language),
                        None => node,
                    });
                }
            }
            MarkdownBlockKind::Table(_) => {
                nodes.extend(
                    source[block.source.bytes.clone()]
                        .lines()
                        .map(|line| Node::new(self.table).text(line)),
                );
            }
        }
    }

    fn lines(&self, content: &MarkdownText, kind: KindId, depth: usize, nodes: &mut Vec<Node>) {
        let mut start = 0;
        for line in content.text().split('\n') {
            let end = start + line.len();
            nodes.push(self.line(content, start..end, Node::new(kind).at_depth(depth)));
            start = end + 1;
        }
    }

    fn line(&self, content: &MarkdownText, bounds: Range<usize>, node: Node) -> Node {
        let source = content.text();
        let mut cuts: Vec<usize> = content
            .marks()
            .iter()
            .map(|run| &run.range)
            .chain(content.links().iter().map(|link| &link.range))
            .flat_map(|range| [range.start, range.end])
            .filter(|at| bounds.contains(at))
            .chain([bounds.start, bounds.end])
            .collect();
        cuts.sort_unstable();
        cuts.dedup();
        let (mut text, mut atoms, mut marks) = (String::new(), Vec::new(), Vec::new());
        for piece in cuts.windows(2).map(|pair| pair[0]..pair[1]) {
            let link = content.link_at(piece.start);
            if let Some((link, id)) = link.and_then(|link| Some((link, link.mention()?))) {
                if piece.start == link.range.start.max(bounds.start) {
                    let label = &source[piece.start..link.range.end.min(bounds.end)];
                    atoms.push((text.len(), self.mention_atom(id, label)));
                    text.push(ATOM_CHAR);
                }
                continue;
            }
            let flags = content
                .marks()
                .iter()
                .find(|run| run.range.start <= piece.start && piece.end <= run.range.end)
                .map_or(MarkdownMarks::NONE, |run| run.marks);
            let start = text.len();
            let piece = source[piece].replace(ATOM_CHAR, "");
            if flags.contains(MarkdownMarks::CODE) {
                text.push_str(&piece);
            } else {
                self.find_mentions(&piece, &mut text, &mut atoms);
            }
            let range = start..text.len();
            for mark in self.marks_of(flags, link).filter(|_| !range.is_empty()) {
                marks.push(Ranged::new(range.clone(), mark));
            }
        }
        let mut node = node.text(text.replace(ATOM_CHAR, ""));
        for (at, atom) in atoms {
            node = node.atom(at, atom);
        }
        for ranged in marks {
            node = node.mark(ranged.range, ranged.value);
        }
        node
    }

    fn marks_of(
        &self,
        flags: MarkdownMarks,
        link: Option<&MarkdownLinkRange>,
    ) -> impl Iterator<Item = Mark> {
        let styles = [
            (MarkdownMarks::STRONG, self.bold),
            (MarkdownMarks::EMPHASIS, self.italic),
            (MarkdownMarks::STRIKETHROUGH, self.strike),
            (MarkdownMarks::CODE, self.code),
        ];
        let link = link.filter(|_| flags.contains(MarkdownMarks::LINK));
        styles
            .into_iter()
            .filter(move |(flag, _)| flags.contains(*flag))
            .map(|(_, kind)| Mark::new(kind))
            .chain(link.map(|link| self.link_mark(&link.destination)))
    }

    fn find_mentions(&self, mut rest: &str, text: &mut String, atoms: &mut Vec<(usize, Atom)>) {
        while let Some((range, id)) = self
            .mentions
            .find(rest)
            .filter(|(range, _)| !range.is_empty() && rest.get(range.clone()).is_some())
        {
            self.find_shortcodes(&rest[..range.start], text, atoms);
            atoms.push((
                text.len(),
                self.mention_atom(&id, &self.mentions.label(&id)),
            ));
            text.push(ATOM_CHAR);
            rest = &rest[range.end..];
        }
        self.find_shortcodes(rest, text, atoms);
    }

    fn find_shortcodes(&self, piece: &str, text: &mut String, atoms: &mut Vec<(usize, Atom)>) {
        if self.shortcode_lookup.is_none() {
            text.push_str(piece);
            return;
        }
        let mut plain = 0;
        for range in shortcodes(piece) {
            let Some(atom) = self.shortcode_atom(&piece[range.clone()]) else {
                continue;
            };
            text.push_str(&piece[plain..range.start]);
            atoms.push((text.len(), atom));
            text.push(ATOM_CHAR);
            plain = range.end;
        }
        text.push_str(&piece[plain..]);
    }

    fn group(&self, block: &BlockRef<'_>) -> Group {
        match block.kind() {
            kind if kind == self.bullet || kind == self.ordered => Group::List,
            kind if kind == self.quote => Group::Quote,
            kind if kind == self.table => Group::Table,
            kind if kind == self.code_block => {
                Group::Code(text_attr(&block.attrs(), LANGUAGE).to_owned())
            }
            _ => Group::Paragraph,
        }
    }

    fn write_group(&self, doc: &Document, blocks: &[BlockRef<'_>]) -> String {
        if let Group::Code(language) = self.group(&blocks[0]) {
            let lines: Vec<String> = blocks
                .iter()
                .map(|block| block.text().to_string())
                .collect();
            let longest = lines.iter().map(|line| longest_run(line, '`')).max();
            let fence = "`".repeat(longest.unwrap_or(0).max(2) + 1);
            return format!("{fence}{language}\n{}\n{fence}", lines.join("\n"));
        }
        let mut indents: Vec<usize> = Vec::new();
        let lines: Vec<String> = blocks
            .iter()
            .map(|block| {
                if block.kind() == self.table
                    || (block.kind() == self.rule && block.text() == "---")
                {
                    return block.text().to_string();
                }
                let line = self.inline(block);
                if let Some(level) = self.heading_level(block.kind()) {
                    return format!("{} {line}", "#".repeat(level));
                }
                match self.group(block) {
                    Group::Quote if line.is_empty() => ">".to_owned(),
                    Group::Quote => format!("> {line}"),
                    Group::List => {
                        let depth = block.depth().min(indents.len());
                        indents.truncate(depth);
                        let indent = indents.last().copied().unwrap_or(0);
                        let marker = if block.kind() == self.ordered {
                            format!("{}. ", self.ordinal(doc, block))
                        } else {
                            "- ".to_owned()
                        };
                        indents.push(indent + marker.len());
                        let line = if let Some(task) = line.strip_prefix('☑') {
                            format!("[x] {}", task.trim_start())
                        } else if let Some(task) = line.strip_prefix('☐') {
                            format!("[ ] {}", task.trim_start())
                        } else {
                            line
                        };
                        format!("{}{marker}{line}", " ".repeat(indent))
                    }
                    _ => line,
                }
            })
            .collect();
        lines.join("\n")
    }

    fn inline(&self, block: &BlockRef<'_>) -> String {
        let text = block.text().to_string();
        let atoms = block.atoms();
        let spans = self.spans(&text, block.marks());
        let mut cuts: Vec<usize> = spans
            .iter()
            .flat_map(|(range, _)| [range.start, range.end])
            .chain(
                atoms
                    .iter()
                    .flat_map(|(at, _)| [*at, at + ATOM_CHAR.len_utf8()]),
            )
            .chain([0, text.len()])
            .collect();
        cuts.sort_unstable();
        cuts.dedup();
        let order = [self.link, self.bold, self.italic, self.strike, self.code];
        let segments: Vec<(Range<usize>, Vec<Mark>)> = cuts
            .windows(2)
            .map(|pair| pair[0]..pair[1])
            .map(|range| {
                let mut marks: Vec<Mark> = spans
                    .iter()
                    .filter(|(span, _)| span.start <= range.start && span.end >= range.end)
                    .map(|(_, mark)| mark.clone())
                    .collect();
                marks.sort_by_key(|mark| order.iter().position(|kind| *kind == mark.kind));
                (range, marks)
            })
            .collect();
        let mut out = String::new();
        let mut stack: Vec<Open> = Vec::new();
        for (index, (range, wanted)) in segments.iter().enumerate() {
            let mut keep = stack
                .iter()
                .take_while(|open| wanted.contains(&open.mark))
                .count();
            let opening = wanted
                .iter()
                .filter(|mark| !stack[..keep].iter().any(|open| open.mark == **mark))
                .count();
            if opening > 0
                && let Some(code) = stack[..keep]
                    .iter()
                    .position(|open| open.mark.kind == self.code)
            {
                keep = code;
            }
            while stack.len() > keep {
                if let Some(open) = stack.pop() {
                    out.push_str(&open.after);
                }
            }
            for mark in wanted {
                if stack.iter().any(|open| open.mark == *mark) {
                    continue;
                }
                let run = run_of(&segments, index, mark);
                let open = self.open(mark, &text, run, &segments[index..]);
                out.push_str(&open.before);
                stack.push(open);
            }
            if stack.iter().any(|open| open.whole) {
                continue;
            }
            let code = stack.iter().any(|open| open.mark.kind == self.code);
            match atoms.iter().find(|(at, _)| *at == range.start) {
                Some((_, atom)) if code || atom.kind == self.shortcode => {
                    out.push_str(text_attr(&atom.attrs, LABEL));
                }
                Some((_, atom)) => out.push_str(
                    &self
                        .mentions
                        .write(text_attr(&atom.attrs, ID), text_attr(&atom.attrs, LABEL)),
                ),
                None if code => out.push_str(&text[range.clone()]),
                None => out.push_str(&escape(&text[range.clone()], range.start == 0)),
            }
        }
        while let Some(open) = stack.pop() {
            out.push_str(&open.after);
        }
        out
    }

    fn spans(&self, text: &str, marks: Vec<Ranged<Mark>>) -> Vec<(Range<usize>, Mark)> {
        marks
            .into_iter()
            .filter_map(|ranged| {
                let range = ranged.range.start..ranged.range.end.min(text.len());
                let piece = text.get(range.clone())?;
                let range = if ranged.value.kind == self.code {
                    range
                } else {
                    let start = range.start + piece.len() - piece.trim_start().len();
                    start..(range.end - (piece.len() - piece.trim_end().len())).max(start)
                };
                (!range.is_empty()).then_some((range, ranged.value))
            })
            .collect()
    }

    fn open(
        &self,
        mark: &Mark,
        text: &str,
        run: Range<usize>,
        ahead: &[(Range<usize>, Vec<Mark>)],
    ) -> Open {
        let delimited = |before: &str, after: &str| Open {
            mark: mark.clone(),
            before: before.to_owned(),
            after: after.to_owned(),
            whole: false,
        };
        match mark.kind {
            kind if kind == self.link => {
                let href = text_attr(&mark.attrs, HREF);
                let alone = ahead
                    .iter()
                    .take_while(|(range, _)| range.start < run.end)
                    .all(|(_, marks)| marks.len() == 1);
                if alone && text[run.clone()] == *href && is_url(href) {
                    return Open {
                        before: format!("<{href}>"),
                        whole: true,
                        ..delimited("", "")
                    };
                }
                delimited("[", &format!("]({})", destination(href)))
            }
            kind if kind == self.bold => delimited("**", "**"),
            kind if kind == self.strike => delimited("~~", "~~"),
            kind if kind == self.italic => {
                let before = text[..run.start].chars().next_back();
                let after = text[run.end..].chars().next();
                let inside = [before, after]
                    .into_iter()
                    .flatten()
                    .any(char::is_alphanumeric);
                let star = if inside { "*" } else { "_" };
                delimited(star, star)
            }
            _ => {
                let content = &text[run];
                let fence = "`".repeat(longest_run(content, '`') + 1);
                let trimmed = content.trim_matches(' ');
                let pad = content.starts_with('`')
                    || content.ends_with('`')
                    || (!trimmed.is_empty() && content.starts_with(' ') && content.ends_with(' '));
                let pad = if pad { " " } else { "" };
                delimited(&format!("{fence}{pad}"), &format!("{pad}{fence}"))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Group {
    Paragraph,
    List,
    Quote,
    Code(String),
    Table,
}

struct Open {
    mark: Mark,
    before: String,
    after: String,
    whole: bool,
}

fn code_attrs(language: &str) -> Attrs {
    if language.is_empty() {
        Attrs::new()
    } else {
        Attrs::new().with(LANGUAGE, language)
    }
}

fn text_attr<'a>(attrs: &'a Attrs, name: &str) -> &'a str {
    attrs
        .get(name)
        .and_then(|value| value.as_text())
        .unwrap_or_default()
}

fn run_of(segments: &[(Range<usize>, Vec<Mark>)], index: usize, mark: &Mark) -> Range<usize> {
    let start = segments[index].0.start;
    let end = segments[index..]
        .iter()
        .take_while(|(_, marks)| marks.contains(mark))
        .last()
        .map_or(start, |(range, _)| range.end);
    start..end
}

fn longest_run(text: &str, needle: char) -> usize {
    let (mut longest, mut current) = (0, 0);
    for c in text.chars() {
        current = if c == needle { current + 1 } else { 0 };
        longest = longest.max(current);
    }
    longest
}

fn is_url(href: &str) -> bool {
    openable(href) && !href.contains(|c: char| c.is_whitespace() || c == '<' || c == '>')
}

fn destination(href: &str) -> String {
    let mut out = String::with_capacity(href.len());
    for c in href.chars() {
        match c {
            ' ' => out.push_str("%20"),
            '(' => out.push_str("%28"),
            ')' => out.push_str("%29"),
            '<' => out.push_str("%3C"),
            '>' => out.push_str("%3E"),
            _ => out.push(c),
        }
    }
    out
}

fn escape(text: &str, line_start: bool) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut index = 0;
    if line_start {
        while let Some((_, c)) = chars.get(index).filter(|(_, c)| matches!(c, ' ' | '\t')) {
            out.push_str(if *c == ' ' { "&#32;" } else { "&#9;" });
            index += 1;
        }
        if let Some((_, c)) = chars.get(index)
            && matches!(c, '#' | '>' | '-' | '+' | '=' | '|')
        {
            out.push('\\');
            out.push(*c);
            index += 1;
        } else {
            let digits = chars[index..]
                .iter()
                .take_while(|(_, c)| c.is_ascii_digit())
                .count();
            if digits > 0
                && let Some((_, c)) = chars.get(index + digits)
                && matches!(c, '.' | ')')
            {
                for (_, digit) in &chars[index..index + digits] {
                    out.push(*digit);
                }
                out.push('\\');
                out.push(*c);
                index += digits + 1;
            }
        }
    }
    for position in index..chars.len() {
        let (_, c) = chars[position];
        let before = position.checked_sub(1).map(|at| chars[at].1);
        let after = chars.get(position + 1).map(|(_, c)| *c);
        match c {
            ATOM_CHAR => {}
            '_' if before.is_some_and(char::is_alphanumeric)
                && after.is_some_and(char::is_alphanumeric) =>
            {
                out.push('_');
            }
            '\\' | '*' | '_' | '~' | '`' | '[' | ']' | '<' => {
                out.push('\\');
                out.push(c);
            }
            '&' if after.is_some_and(|next| next.is_alphanumeric() || next == '#') => {
                out.push_str("\\&");
            }
            _ => out.push(c),
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct MarkdownRules {
    rich: RichText,
}

impl Filter for MarkdownRules {
    fn filter(&self, tx: &mut Transaction) -> Result<(), EditError> {
        let [typed] = tx.inserted_ranges() else {
            return Ok(());
        };
        let typed = typed.clone();
        let selection = tx.selection()?;
        let caret = selection.primary();
        if selection.ranges().len() != 1 || !caret.is_caret() || caret.head != typed.end {
            return Ok(());
        }
        let text: String = tx.doc().text_for_range(typed.clone()).collect();
        let mut chars = text.chars();
        let (Some(typed_char), None) = (chars.next(), chars.next()) else {
            return Ok(());
        };
        match typed_char {
            '\n' => self.leave_block(tx, typed.start),
            ' ' | '`' if self.start_block(tx, &typed)? => Ok(()),
            ':' if self.rich.shortcode_lookup.is_some() => {
                self.close_inline(tx, &typed, typed_char)
            }
            '*' | '_' | '~' | '`' | ')' => self.close_inline(tx, &typed, typed_char),
            _ if !typed_char.is_whitespace() => self.replace_word(tx, typed.end),
            _ => Ok(()),
        }
    }
}

impl MarkdownRules {
    fn replace_word(&self, tx: &mut Transaction, end: usize) -> Result<(), EditError> {
        const MAX_WORD_BYTES: usize = 8;
        let Some(lookup) = self.rich.word_replacement else {
            return Ok(());
        };
        let doc = tx.doc();
        let start = end.saturating_sub(MAX_WORD_BYTES + 1);
        let prefix: String = doc.text_for_range(start..end).collect();
        let Some(word) = prefix.split_whitespace().next_back() else {
            return Ok(());
        };
        let Some(replacement) = lookup(word) else {
            return Ok(());
        };
        let start = end - word.len();
        let protected = [self.rich.code, self.rich.link];
        let after = doc.text_for_range(end..end + 1).next().unwrap_or_default();
        if word.len() > MAX_WORD_BYTES
            || !after.trim().is_empty()
            || doc.block_containing(start)?.kind() == self.rich.code_block
            || doc
                .marks(start..end)
                .iter()
                .any(|mark| protected.contains(&mark.value.kind))
        {
            return Ok(());
        }
        tx.checkpoint();
        tx.replace(start..end, replacement)?;
        tx.select(Selection::caret(start + replacement.len()));
        Ok(())
    }

    fn start_block(&self, tx: &mut Transaction, typed: &Range<usize>) -> Result<bool, EditError> {
        let block = tx.doc().block_containing(typed.start)?;
        let (id, kind, start) = (block.id(), block.kind(), block.range().start);
        let prefix: String = tx.doc().text_for_range(start..typed.end).collect();
        let numbered = prefix
            .strip_suffix(". ")
            .is_some_and(|digits| !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()));
        let kind = match prefix.as_str() {
            _ if kind != self.rich.paragraph => return Ok(false),
            "- " | "* " | "+ " => self.rich.bullet,
            "# " | "## " | "### " | "#### " | "##### " | "###### " => {
                self.rich.headings[prefix.len() - 2]
            }
            "> " => self.rich.quote,
            "```" => self.rich.code_block,
            _ if numbered => self.rich.ordered,
            _ => return Ok(false),
        };
        tx.checkpoint();
        tx.replace(start..typed.end, "")?;
        let attrs = if kind == self.rich.code_block {
            Attrs::new().with(OPENING, true)
        } else {
            Attrs::new()
        };
        tx.retype(id, kind, attrs)?;
        tx.select(Selection::caret(start));
        Ok(true)
    }

    fn leave_block(&self, tx: &mut Transaction, newline: usize) -> Result<(), EditError> {
        let doc = tx.doc();
        let upper = doc.block_containing(newline)?;
        if upper.attrs().get(OPENING).is_some() {
            let id = upper.id();
            if let Some(language) = self.rich.fence_opener(&upper) {
                let start = upper.range().start;
                tx.replace(start..newline + 1, "")?;
                tx.retype(id, self.rich.code_block, code_attrs(&language))?;
                tx.select(Selection::caret(start));
            } else {
                let next = doc.block_containing(newline + 1)?.id();
                tx.set_attr(id, OPENING, None)?;
                tx.set_attr(next, OPENING, None)?;
            }
            return Ok(());
        }
        if self.rich.headings.contains(&upper.kind()) || upper.kind() == self.rich.rule {
            let next = doc.block_containing(newline + 1)?.id();
            return tx.retype(next, self.rich.paragraph, Attrs::new());
        }
        if !upper.range().is_empty() {
            return Ok(());
        }
        let (kind, depth) = (upper.kind(), upper.depth());
        let listed = kind == self.rich.bullet || kind == self.rich.ordered;
        let previous = upper
            .index()
            .checked_sub(1)
            .and_then(|index| doc.block_at(index))
            .filter(|previous| previous.kind() == kind && previous.range().is_empty());
        let (cut, keep, at) = match previous {
            _ if listed || kind == self.rich.quote => {
                (newline..newline + 1, upper.id(), upper.range().start)
            }
            Some(previous) if kind == self.rich.code_block => (
                previous.range().end..newline + 1,
                previous.id(),
                previous.range().start,
            ),
            _ => return Ok(()),
        };
        tx.replace(cut, "")?;
        if listed && depth > 0 {
            tx.set_depth(keep, depth - 1)?;
        } else {
            tx.retype(keep, self.rich.paragraph, Attrs::new())?;
        }
        tx.select(Selection::caret(at));
        Ok(())
    }

    fn close_inline(
        &self,
        tx: &mut Transaction,
        typed: &Range<usize>,
        typed_char: char,
    ) -> Result<(), EditError> {
        let doc = tx.doc();
        let block = doc.block_containing(typed.start)?;
        if block.kind() == self.rich.code_block || block.kind() == self.rich.table {
            return Ok(());
        }
        let start = block.range().start;
        if start < typed.start
            && doc
                .marks(typed.start - 1..typed.start)
                .iter()
                .any(|ranged| ranged.value.kind == self.rich.code)
        {
            return Ok(());
        }
        let line: String = doc.text_for_range(start..typed.end).collect();
        let before = &line[..line.len() - typed_char.len_utf8()];
        if typed_char == ':' {
            let Some((prefix, name)) = before.rsplit_once(':') else {
                return Ok(());
            };
            let at = start + prefix.len();
            if name.is_empty()
                || name.contains(char::is_whitespace)
                || !self.rich.allows_shortcode(doc, at..typed.end, prefix)
            {
                return Ok(());
            }
            let value = &line[prefix.len()..];
            if let Some(atom) = self.rich.shortcode_atom(value) {
                tx.checkpoint();
                tx.replace(at..typed.end, "")?;
                tx.insert_atom(at, atom)?;
                tx.select(Selection::caret(at + ATOM_CHAR.len_utf8()));
            } else if let Some(glyph) = self.rich.word_replacement.and_then(|lookup| lookup(value))
            {
                tx.checkpoint();
                tx.replace(at..typed.end, glyph)?;
                tx.select(Selection::caret(at + glyph.len()));
            }
            return Ok(());
        }
        if typed_char == ')'
            && let Some((prefix, href)) = before.rsplit_once("](")
            && let Some((left, label)) = prefix.rsplit_once('[')
            && !label.is_empty()
            && !left.ends_with('!')
            && is_url(href)
            && !href.contains(['(', ')'])
        {
            let at = start + left.len();
            tx.checkpoint();
            tx.replace(start + prefix.len()..typed.end, "")?;
            tx.replace(at..at + 1, "")?;
            tx.add_mark(at..at + label.len(), self.rich.link_mark(href))?;
            tx.select(Selection::caret(at + label.len()));
            return Ok(());
        }
        let (delimiter, kind) = match typed_char {
            ')' => return self.replace_word(tx, typed.end),
            '~' if before.ends_with('~') => ("~~", self.rich.strike),
            '*' if before.ends_with('*') => ("**", self.rich.bold),
            '_' if before.ends_with('_') => ("__", self.rich.bold),
            '*' => ("*", self.rich.italic),
            '_' => ("_", self.rich.italic),
            '`' => ("`", self.rich.code),
            _ => return Ok(()),
        };
        let close = line.len() - delimiter.len();
        let Some(open) = line[..close].rfind(delimiter) else {
            return Ok(());
        };
        let content = &line[open + delimiter.len()..close];
        let code = typed_char == '`';
        let opener_before = line[..open].chars().next_back();
        if content.is_empty()
            || (!code
                && (content.starts_with(char::is_whitespace)
                    || content.ends_with(char::is_whitespace)))
            || content.ends_with(typed_char)
            || content.starts_with(typed_char)
            || (matches!(typed_char, '*' | '_') && opener_before == Some(typed_char))
            || opener_before.is_some_and(char::is_alphanumeric)
        {
            return Ok(());
        }
        let (open_at, close_at, length) = (start + open, start + close, content.len());
        tx.checkpoint();
        tx.replace(close_at..typed.end, "")?;
        tx.replace(open_at..open_at + delimiter.len(), "")?;
        tx.add_mark(open_at..open_at + length, Mark::new(kind))?;
        let caret = open_at + length;
        tx.select(Selection::caret(caret));
        let stored = tx
            .doc()
            .marks_at(caret)
            .into_iter()
            .filter(|mark| mark.kind != kind);
        tx.set_stored_marks(stored.collect());
        Ok(())
    }
}
