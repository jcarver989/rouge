# rouge-markdown

Renderer-neutral Markdown documents, incremental append streams, and rich-text editing rules for [Rouge](https://docs.rs/rouge).

`rouge-markdown` requires no GPU or windowing backend and can be used standalone in CLIs, servers, or terminal UIs. Most Rouge apps use it through `rouge` with the `markdown` feature enabled.

## Quick start

```rust
use rouge_markdown::{MarkdownDocument, MarkdownStream};

let doc = MarkdownDocument::parse("# Hello\n\nA **bold** paragraph.");
assert_eq!(doc.blocks().len(), 2);

let mut stream = MarkdownStream::new();
let update = stream.push("## Streaming\n- first\n");
assert!(!update.changed_blocks.is_empty());
stream.finish();
assert!(stream.is_finished());
```

## Core API

| Type | Role |
|---|---|
| `MarkdownDocument` | Parsed document of `MarkdownBlock` nodes (headings, paragraphs, lists, quotes, code blocks, tables, rules) with source ranges and link targets. |
| `MarkdownStream` | Incremental append parser (`push`, `replace`, `finish`, `changes_since`) designed for live AI/chat streaming without reparsing settled blocks. |
| `MarkdownText`, `MarkdownMarks` | Flat text with byte-ranged inline marks (`STRONG`, `EMPHASIS`, `STRIKETHROUGH`, `CODE`, `LINK`, `IMAGE`, `MENTION`) and link destinations. |
| `MarkdownCodeBlock` | Lazily syntax-highlighted fenced code block powered by `rouge-syntax`. |
| `RichText`, `MarkdownRules`, `MentionSyntax` | *(Feature `editor`)* `rouge-editor` schema, live Markdown input-rule `Filter`, and round-trip Markdown serialization. |

## Feature flags

| Feature | Default | Enables |
|---|---|---|
| `all-languages` | Yes | All bundled Tree-sitter grammars in `rouge-syntax` for fenced code blocks. |
| `editor` | No | `RichText`, `MarkdownRules`, and `MentionSyntax` integration with `rouge-editor`. |

For rendering Markdown and streaming transcripts in a Rouge UI, see the [Rouge App capabilities guide](https://docs.rs/rouge/latest/rouge/guide/capabilities/).
