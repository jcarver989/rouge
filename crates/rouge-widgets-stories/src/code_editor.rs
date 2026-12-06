use rouge::core::editor::{AutoIndent, Document, Editor, ReplicaId, Selection, ViewId};
use rouge::core::{Div, Rgba, Role, Styled, Theme, View, div, dynamic, view};
use rouge::reactive::{Signal, signal};
use rouge::syntax::{FontStyle, SyntaxStyle, SyntaxTheme};
use rouge::widgets::tokens::{HAIRLINE, MODAL_WIDTH, Radius, Space};
use rouge::widgets::{code_editor, document_highlights};
use rouge_stories::{Controls, Stories};

type Binding = (Signal<Editor>, ViewId);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Language {
    Rust,
    Python,
    TypeScript,
    Json,
    Toml,
}

impl Language {
    const ALL: [Language; 5] = [
        Language::Rust,
        Language::Python,
        Language::TypeScript,
        Language::Json,
        Language::Toml,
    ];

    fn name(self) -> &'static str {
        match self {
            Language::Rust => "rust",
            Language::Python => "python",
            Language::TypeScript => "typescript",
            Language::Json => "json",
            Language::Toml => "toml",
        }
    }

    fn sample(self) -> &'static str {
        match self {
            Language::Rust => RUST,
            Language::Python => PYTHON,
            Language::TypeScript => TYPESCRIPT,
            Language::Json => JSON,
            Language::Toml => TOML,
        }
    }
}

const RUST: &str = "use std::time::Duration;\n\n/// A track in the queue.\n#[derive(Debug, Clone)]\nstruct Track {\n    title: String,\n    length: Duration,\n}\n\nfn total(tracks: &[Track]) -> Duration {\n    tracks.iter().map(|track| track.length).sum()\n}\n\nfn main() {\n    let queue = vec![Track { title: \"Glasswork\".into(), length: Duration::from_secs(432) }];\n    println!(\"{} minutes\", total(&queue).as_secs() / 60);\n}";

const PYTHON: &str = "from dataclasses import dataclass\n\n\n@dataclass\nclass Track:\n    title: str\n    seconds: int = 0\n\n\ndef total(tracks: list[Track]) -> int:\n    # Sum the lengths of every track.\n    return sum(track.seconds for track in tracks)\n\n\nprint(total([Track(\"Glasswork\", 432)]) // 60, \"minutes\")";

const TYPESCRIPT: &str = "interface Track {\n  title: string;\n  seconds: number;\n}\n\nexport function total(tracks: Track[]): number {\n  // Sum the lengths of every track.\n  return tracks.reduce((sum, track) => sum + track.seconds, 0);\n}\n\nconst queue: Track[] = [{ title: \"Glasswork\", seconds: 432 }];\nconsole.log(`${Math.floor(total(queue) / 60)} minutes`);";

const JSON: &str = "{\n  \"name\": \"focus\",\n  \"shuffle\": false,\n  \"volume\": 0.4,\n  \"tracks\": [\n    { \"title\": \"Glasswork\", \"seconds\": 432 },\n    { \"title\": \"Harmattan\", \"seconds\": 580 }\n  ]\n}";

const TOML: &str = "[package]\nname = \"player\"\nversion = \"0.3.0\"\nedition = \"2024\"\n\n# Audio output\n[dependencies]\nrodio = { version = \"0.20\", default-features = false }\n\n[profile.release]\nlto = true";

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Content/Code editor", playground)
        .states(["line numbers", "highlighted"])
}

fn playground(controls: Controls) -> impl View {
    let language = controls.choice("language", Language::ALL, Language::Rust);
    let line_numbers = controls.bool("line numbers", true);
    let highlighted = controls.bool("highlighted", true);
    let tab_size = controls.number("tab size", 4.0, 1.0..=8.0);
    let theme = syntax_theme();
    let buffer = dynamic(move || {
        let language = language.get();
        let binding = source(language.sample())?;
        let highlights = document_highlights(binding.0, language.name());
        let editor = dynamic(move || {
            let editor = code_editor(binding)
                .line_numbers(line_numbers.get())
                .tab_size(tab_size.get().round() as u8)
                .syntax(theme)
                .access_label("Source")
                .test_id("code")
                .size_full();
            if highlighted.get() {
                editor.highlights(highlights)
            } else {
                editor
            }
        });
        Some(view! { <div flex col size_full>{editor}</div> })
    });
    column(frame(buffer).flex_1())
}

fn source(text: &str) -> Option<Binding> {
    let document = Document::source(ReplicaId::new(1), text);
    let mut editor = Editor::new(document).with_filter(AutoIndent);
    let view = editor.attach(Selection::caret(0)).ok()?;
    Some((signal(editor), view))
}

fn frame(editor: impl View) -> Div {
    view! {
        <div flex col min_h=0.0 py=Space::X2 overflow_hidden rounded=Radius::Control border=HAIRLINE
             border_color=Role::BorderSubtle bg=Role::Surface>
            {editor}
        </div>
    }
}

fn column(content: impl View) -> impl View {
    view! {
        <div flex col w_full max_w=MODAL_WIDTH h_full p=Space::X4>{content}</div>
    }
}

fn syntax_theme() -> impl Fn() -> SyntaxTheme + Copy + 'static {
    let canvas = Theme::current().color(Role::Canvas);
    move || {
        let [red, green, blue, alpha] = canvas.get().to_rgba8();
        let colors = if Rgba::new(red, green, blue, alpha).is_dark() {
            DARK
        } else {
            LIGHT
        };
        let captures = colors
            .into_iter()
            .map(|(name, rgb)| {
                let style = SyntaxStyle {
                    foreground: Rgba::rgb(rgb),
                    font_style: FontStyle::default(),
                };
                (name.to_owned(), style)
            })
            .collect();
        SyntaxTheme::new(&captures)
    }
}

const LIGHT: [(&str, u32); 9] = [
    ("keyword", 0xcf_22_2e),
    ("function", 0x82_50_df),
    ("type", 0x95_38_00),
    ("string", 0x0a_30_69),
    ("number", 0x05_50_ae),
    ("constant", 0x05_50_ae),
    ("property", 0x05_50_ae),
    ("attribute", 0x11_63_29),
    ("comment", 0x6e_77_81),
];

const DARK: [(&str, u32); 9] = [
    ("keyword", 0xff_7b_72),
    ("function", 0xd2_a8_ff),
    ("type", 0xff_a6_57),
    ("string", 0xa5_d6_ff),
    ("number", 0x79_c0_ff),
    ("constant", 0x79_c0_ff),
    ("property", 0x79_c0_ff),
    ("attribute", 0x7e_e7_87),
    ("comment", 0x8b_94_9e),
];
