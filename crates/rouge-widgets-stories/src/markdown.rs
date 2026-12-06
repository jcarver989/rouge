use rouge::core::{Rgba, Role, Styled, Theme, View, access, div, dynamic, view};
use rouge::markdown::MarkdownDocument;
use rouge::syntax::{FontStyle, SyntaxStyle, SyntaxTheme};
use rouge::widgets::markdown;
use rouge::widgets::tokens::{MODAL_WIDTH, Space};
use rouge_stories::{Controls, Stories};

const NOTE: &str = "## Release notes\n\nThe **composer** now sends on *Enter*, and `Shift+Enter` adds a line. Read [the guide](https://example.com/guide) for more.\n\n- Faster markdown streaming\n- Mentions for @channel\n\n```rust\nfn main() {\n    println!(\"Hello, Rouge\");\n}\n```";

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Content/Markdown", playground)
        .states(["compact", "highlighted"])
}

fn playground(controls: Controls) -> impl View {
    let source = controls.text("source", NOTE);
    let compact = controls.bool("compact", false);
    let highlighted = controls.bool("highlighted", true);
    let link = controls.action("link");
    let theme = syntax_theme();
    let document = dynamic(move || {
        let view =
            markdown(MarkdownDocument::parse(source.get())).on_link(move |_: String| link.call());
        let view = if highlighted.get() {
            view.syntax(theme)
        } else {
            view
        };
        if compact.get() { view.compact() } else { view }
    });
    page(view! {
        <div selectable role=access::Role::Document access_label="Release notes" test_id="markdown">
            {document}
        </div>
    })
}

fn page(content: impl View) -> impl View {
    view! {
        <div w_full max_w=MODAL_WIDTH p=Space::X4>{content}</div>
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

const LIGHT: [(&str, u32); 8] = [
    ("keyword", 0xcf_22_2e),
    ("function", 0x82_50_df),
    ("type", 0x95_38_00),
    ("string", 0x0a_30_69),
    ("number", 0x05_50_ae),
    ("constant", 0x05_50_ae),
    ("attribute", 0x11_63_29),
    ("comment", 0x6e_77_81),
];

const DARK: [(&str, u32); 8] = [
    ("keyword", 0xff_7b_72),
    ("function", 0xd2_a8_ff),
    ("type", 0xff_a6_57),
    ("string", 0xa5_d6_ff),
    ("number", 0x79_c0_ff),
    ("constant", 0x79_c0_ff),
    ("attribute", 0x7e_e7_87),
    ("comment", 0x8b_94_9e),
];
