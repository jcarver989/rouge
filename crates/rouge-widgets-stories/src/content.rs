use crate::support::frame;
use rouge::core::access::Role as AccessRole;
use rouge::core::editor::{AutoIndent, Document, Editor, ReplicaId, Selection, ViewId};
use rouge::core::{Apply, Ground, Ink, Styled, View, div, dynamic, text, view};
use rouge::markdown::{MarkdownDocument, MarkdownStream};
use rouge::reactive::{KeyedList, Signal, effect, keyed_list, signal};
use rouge::widgets::tokens::{HAIRLINE, MODAL_WIDTH, Radius, Space};
use rouge::widgets::{
    Composer, ComposerDraft, ComposerMessage, Earlier, Markdown, Material, Message, RichText,
    UiStyles, code_editor, composer, document_highlights, kbd, key_hints, markdown, muted_text,
    transcript,
};
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    let stories = stories
        .story("Content/Code editor", code_editor_playground)
        .states(["line numbers", "highlighted"])
        .story("Content/Muted text", muted_text_playground)
        .story("Content/Composer", composer_playground)
        .states(["busy", "attached", "read only"])
        .story("Content/Kbd", kbd_playground)
        .story("Content/Key hints", key_hints_playground)
        .states(["hints"])
        .story("Content/Markdown", markdown_playground)
        .states(["compact"])
        .story("Content/Transcript", transcript_playground)
        .states(["earlier"]);
    #[cfg(feature = "webview")]
    let stories = webview::stories(stories);
    stories
}

const LANGUAGES: [(&str, &str); 5] = [
    ("rust", RUST),
    ("python", PYTHON),
    ("typescript", TYPESCRIPT),
    ("json", JSON),
    ("toml", TOML),
];

const RUST: &str = "use std::time::Duration;\n\n/// A track in the queue.\n#[derive(Debug, Clone)]\nstruct Track {\n    title: String,\n    length: Duration,\n}\n\nfn total(tracks: &[Track]) -> Duration {\n    tracks.iter().map(|track| track.length).sum()\n}\n\nfn main() {\n    let queue = vec![Track { title: \"Glasswork\".into(), length: Duration::from_secs(432) }];\n    println!(\"{} minutes\", total(&queue).as_secs() / 60);\n}";

const PYTHON: &str = "from dataclasses import dataclass\n\n\n@dataclass\nclass Track:\n    title: str\n    seconds: int = 0\n\n\ndef total(tracks: list[Track]) -> int:\n    # Sum the lengths of every track.\n    return sum(track.seconds for track in tracks)\n\n\nprint(total([Track(\"Glasswork\", 432)]) // 60, \"minutes\")";

const TYPESCRIPT: &str = "interface Track {\n  title: string;\n  seconds: number;\n}\n\nexport function total(tracks: Track[]): number {\n  // Sum the lengths of every track.\n  return tracks.reduce((sum, track) => sum + track.seconds, 0);\n}\n\nconst queue: Track[] = [{ title: \"Glasswork\", seconds: 432 }];\nconsole.log(`${Math.floor(total(queue) / 60)} minutes`);";

const JSON: &str = "{\n  \"name\": \"focus\",\n  \"shuffle\": false,\n  \"volume\": 0.4,\n  \"tracks\": [\n    { \"title\": \"Glasswork\", \"seconds\": 432 },\n    { \"title\": \"Harmattan\", \"seconds\": 580 }\n  ]\n}";

const TOML: &str = "[package]\nname = \"player\"\nversion = \"0.3.0\"\nedition = \"2024\"\n\n# Audio output\n[dependencies]\nrodio = { version = \"0.20\", default-features = false }\n\n[profile.release]\nlto = true";

fn code_editor_playground(controls: Controls) -> impl View {
    let language = controls.choice("language", LANGUAGES.map(|(name, _)| name), "rust");
    let line_numbers = controls.bool("line numbers", true);
    let highlighted = controls.bool("highlighted", true);
    let tab_size = controls.number("tab size", 4.0, 1.0..=8.0);
    let buffer = dynamic(move || {
        let language = language.get();
        let (_, sample) = LANGUAGES.iter().find(|(name, _)| *name == language)?;
        let binding = source(sample)?;
        let highlights = document_highlights(binding.0, language);
        let editor = dynamic(move || {
            code_editor(binding)
                .line_numbers(line_numbers.get())
                .tab_size(tab_size.get().round() as u8)
                .access_label("Source")
                .test_id("code")
                .size_full()
                .when(highlighted.get(), |editor| editor.highlights(highlights))
        });
        Some(view! { <div flex col size_full>{editor}</div> })
    });
    let boxed = view! {
        <div flex col flex_1 min_h=0.0 py=Space::X2 overflow_hidden rounded=Radius::Control border=HAIRLINE
             border_color=Ink::BorderSubtle bg=Ground::Surface>
            {buffer}
        </div>
    };
    frame(MODAL_WIDTH).h_full().child(boxed)
}

fn source(text: &str) -> Option<(Signal<Editor>, ViewId)> {
    let document = Document::source(ReplicaId::new(1), text);
    let mut editor = Editor::new(document).with_filter(AutoIndent);
    let view = editor.attach(Selection::caret(0)).ok()?;
    Some((signal(editor), view))
}

const WIDTH: f32 = 320.0;

fn muted_text_playground(controls: Controls) -> impl View {
    let note = controls.text("text", "Last synced 4 minutes ago");
    dynamic(move || {
        view! {
            <div flex col gap=Space::X1 max_w=WIDTH>
                <text body primary>"Library"</text>
                <muted_text>{note.get()}</muted_text>
            </div>
        }
    })
}

const MATERIALS: [Material; 3] = [Material::SeaGlass, Material::Foam, Material::Mist];

fn composer_playground(controls: Controls) -> impl View {
    let placeholder = controls.text("placeholder", "Message #design-system");
    let busy = controls.bool("busy", false);
    let attached = controls.bool("attached", false);
    let toolbar = controls.bool("toolbar", true);
    let material = controls.choice("material", MATERIALS, Material::SeaGlass);
    let locked = controls.bool("read only", false);
    let reason = controls.text("reason", "Only admins can post in #releases");
    let sent = controls.action("send");
    let stopped = controls.action("stop");
    let escaped = controls.action("escape");
    let draft = ComposerDraft::new(RichText::new());
    let field = dynamic(move || {
        composer(draft)
            .placeholder(placeholder.get())
            .busy(busy)
            .attached(attached)
            .material(material.get())
            .on_send(move |_: ComposerMessage| sent.call())
            .on_stop(stopped)
            .on_escape(escaped)
            .test_id("composer")
            .when(toolbar.get(), Composer::toolbar)
            .when(locked.get(), |field| field.read_only(reason.get()))
    });
    frame(MODAL_WIDTH).child(field)
}

fn kbd_playground(controls: Controls) -> impl View {
    let keys = controls.text("keys", "⌘K");
    dynamic(move || kbd(keys.get()))
}

const HINTS: [(&str, &str); 6] = [
    ("↑↓", "Move"),
    ("Enter", "Open"),
    ("⌘K", "Search"),
    ("⌘⇧P", "Commands"),
    ("Tab", "Next field"),
    ("Esc", "Close"),
];

fn key_hints_playground(controls: Controls) -> impl View {
    let count = controls.number("hints", 4.0, 1.0..=6.0);
    let width = controls.number("width", 320.0, 160.0..=360.0);
    dynamic(move || {
        let shown = HINTS.iter().take(count.get().round() as usize).copied();
        key_hints(shown).w(width.get())
    })
}

const NOTE: &str = "## Release notes\n\nThe **composer** now sends on *Enter*, and `Shift+Enter` adds a line. Read [the guide](https://example.com/guide) for more.\n\n- Faster markdown streaming\n- Mentions for @channel\n\n```rust\nfn main() {\n    println!(\"Hello, Rouge\");\n}\n```";

fn markdown_playground(controls: Controls) -> impl View {
    let source = controls.text("source", NOTE);
    let compact = controls.bool("compact", false);
    let link = controls.action("link");
    let document = dynamic(move || {
        markdown(MarkdownDocument::parse(source.get()))
            .on_link(move |_: String| link.call())
            .when(compact.get(), Markdown::compact)
    });
    frame(MODAL_WIDTH).child(view! {
        <div selectable role=AccessRole::Document access_label="Release notes" test_id="markdown">
            {document}
        </div>
    })
}

const CONVERSATION: [(bool, &str); 8] = [
    (true, "Can you find something quiet to work to?"),
    (
        false,
        "Try **Soft Machinery** by Ines Okafor. It runs *43 minutes*.",
    ),
    (true, "Anything with less piano?"),
    (
        false,
        "Then *Harmattan* is the one:\n\n- Mostly strings\n- No vocals",
    ),
    (true, "Queue it after this track."),
    (false, "Done. It starts in `2:14`."),
    (true, "And turn the volume down a little."),
    (false, "Lowered it to **40%**."),
];

fn transcript_playground(controls: Controls) -> impl View {
    let empty = controls.bool("empty", false);
    let following = controls.bool("following", true);
    let earlier = controls.choice("earlier", Earlier::ALL, Earlier::None);
    let unread = controls.number("unread", 0.0, 0.0..=9.0);
    let load = controls.action("load earlier");
    let read = controls.action("read");
    let thread: KeyedList<usize, (usize, Message)> = keyed_list(|(id, _): &(usize, Message)| *id);
    effect(move || {
        thread.retain(|_| false);
        if !empty.get() {
            thread.extend(CONVERSATION.iter().map(said).enumerate());
        }
    });
    let feed = view! {
        <transcript messages=thread message={|(_, message): &(usize, Message)| message.clone()}
             following=following earlier=earlier unread={move || unread.get().round() as usize}
             on_load_earlier=load on_read=read empty=quiet test_id="thread" flex_1/>
    };
    frame(MODAL_WIDTH).h_full().child(feed)
}

fn quiet() -> impl View {
    view! {
        <div flex col items_center gap=Space::X1 p=Space::X4>
            <text body primary>"No messages yet"</text>
            <text small muted>"Ask for something to play."</text>
        </div>
    }
}

fn said((user, words): &(bool, &str)) -> Message {
    if *user {
        return Message::user(*words);
    }
    let stream = signal(MarkdownStream::new());
    stream.update(|stream| {
        stream.push(words);
        stream.finish();
    });
    Message::assistant(stream)
}

#[cfg(feature = "webview")]
mod webview {
    use crate::support::frame;
    use rouge::core::{Apply, Ground, Styled, View, div, dynamic, text, view};
    use rouge::reactive::memo;
    use rouge::webview::{WebContent, WebPage, web_page};
    use rouge::widgets::tokens::{MODAL_WIDTH, Space};
    use rouge::widgets::{Artboard, Chromed, IconName, board, icon_button, web_card};
    use rouge_stories::{Controls, Stories};

    pub(super) fn stories(stories: Stories) -> Stories {
        stories
            .story("Content/Board", board_playground)
            .states(["footer"])
            .story("Content/Web card", web_card_playground)
            .states(["awake", "footer"])
    }

    const SCREENS: [(&str, &str, &str); 6] = [
        ("monthly", "Pricing · Monthly", "$24 a month"),
        ("yearly", "Pricing · Yearly", "$19 a month, billed yearly"),
        ("checkout", "Checkout", "Card details"),
        ("receipt", "Receipt", "Thanks for your order"),
        ("empty", "Empty cart", "Nothing here yet"),
        ("error", "Payment failed", "Try another card"),
    ];

    fn board_playground(controls: Controls) -> impl View {
        let count = controls.number("artboards", 3.0, 1.0..=6.0);
        let selected = controls.number("selected", 1.0, 0.0..=6.0);
        let name = controls.text("name", "checkout");
        let tag = controls.text("tag", "v3");
        let icon = controls.choice("icon", ICONS, IconName::Globe);
        let footer = controls.bool("footer", false);
        let share = controls.action("share");
        let pages: Vec<WebPage> = SCREENS
            .iter()
            .map(|(_, name, line)| web_page(WebContent::html(screen(name, line))))
            .collect();
        let artboards = memo(move || {
            let count = count.get().round() as usize;
            let selected = selected.get().round() as usize;
            artboards(&pages[..count], selected)
        });
        let board = dynamic(move || {
            board(move || artboards.get(), name.get())
                .icon(icon.get())
                .tag(tag)
                .action(move || {
                    view! { <icon_button icon=IconName::Forward label="Share" on_click=share test_id="board-share"/> }
                })
                .test_id("board")
                .size_full()
                .when(footer.get(), |board| {
                    board.footer(|| text("Drag to pan, pinch or scroll with Ctrl to zoom, click a page to use it."))
                })
        });
        view! {
            <div flex col size_full p=Space::X4 bg=Ground::Canvas access_hidden=true>
                {board}
            </div>
        }
    }

    fn artboards(pages: &[WebPage], selected: usize) -> Vec<Artboard> {
        SCREENS
            .iter()
            .zip(pages)
            .enumerate()
            .map(|(index, ((key, name, _), page))| {
                Artboard::new(*key, *name, *page).selected(index + 1 == selected)
            })
            .collect()
    }

    fn screen(name: &str, line: &str) -> String {
        format!(
            "<!doctype html><html><head><meta charset=\"utf-8\"><style>:root {{ color-scheme: light dark; }} body {{ margin: 0; padding: 96px; font: 20px/1.5 system-ui, sans-serif; }} h1 {{ font-size: 64px; margin: 0 0 16px; }}</style></head><body><h1>{name}</h1><p>{line}</p></body></html>"
        )
    }

    const PRICING: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
  :root { color-scheme: light dark; --ink: #1c1b18; --soft: #6b675e; --line: #e4e0d6; --page: #faf8f3; --accent: #0f7b54; }
  @media (prefers-color-scheme: dark) { :root { --ink: #f1eee6; --soft: #a39e92; --line: #34312b; --page: #171613; --accent: #54c79a; } }
  body { margin: 0; padding: 48px 56px; background: var(--page); color: var(--ink); font: 16px/1.5 system-ui, sans-serif; }
  h1 { margin: 0 0 4px; font-size: 34px; }
  p { margin: 0 0 28px; color: var(--soft); }
  .plans { display: grid; grid-template-columns: repeat(3, 1fr); gap: 20px; }
  .plan { padding: 24px; border: 1px solid var(--line); border-radius: 14px; }
  .plan.featured { border-color: var(--accent); }
  .price { margin: 8px 0 0; font-size: 40px; font-weight: 650; }
</style>
</head>
<body>
  <h1>Pricing</h1>
  <p>Simple plans that grow with your team.</p>
  <div class="plans">
    <div class="plan"><h2>Starter</h2><div class="price">$0</div></div>
    <div class="plan featured"><h2>Team</h2><div class="price">$24</div></div>
    <div class="plan"><h2>Scale</h2><div class="price">$96</div></div>
  </div>
  <button onclick="window.parent.postMessage('Chose Team', '*')">Choose Team</button>
</body>
</html>"#;

    const ICONS: [IconName; 4] = [
        IconName::Globe,
        IconName::FileText,
        IconName::Code,
        IconName::Image,
    ];

    fn web_card_playground(controls: Controls) -> impl View {
        let name = controls.text("name", "pricing.html");
        let tag = controls.text("tag", "v3");
        let icon = controls.choice("icon", ICONS, IconName::FileText);
        let awake = controls.bool("awake", false);
        let footer = controls.bool("footer", false);
        let expands = controls.bool("expands elsewhere", false);
        let opens = controls.bool("opens elsewhere", true);
        let (open, expand) = (controls.action("open"), controls.action("expand"));
        let page = web_page(WebContent::html(PRICING));
        let card = dynamic(move || {
            web_card(page, name.get())
                .icon(icon.get())
                .tag(tag)
                .awake(awake)
                .test_id("card")
                .when(footer.get(), |card| {
                    card.footer(|| text("Updated 2 minutes ago"))
                })
                .when(opens.get(), |card| card.on_open(open))
                .when(expands.get(), |card| card.on_expand(expand))
        });
        frame(MODAL_WIDTH).child(card)
    }
}
