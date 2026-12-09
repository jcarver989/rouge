use crate::support::page;
use rouge::core::{Apply, Ground, Ink, Styled, Text, View, div, dynamic, text, view};
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{
    CODE_FONT, DISPLAY_FONT, FontRole, Fonts, UI_FONT, UiStyle, UiStyles, bundled_fonts,
    standalone_fonts,
};
use rouge_stories::{Controls, Stories};

const NAME: f32 = Space::X24.px();
const SAMPLE: f32 = 320.0;
const UI_SPECIMEN: &str = "Hamburgefonstiv 0123456789";
const CODE_SPECIMEN: &str = "fn main() -> Result<(), Error> { 0O 1lI != => }";
const DISPLAY_SPECIMEN: &str = "Five Finger Falls, after rain";
const EMOJI_SPECIMEN: &str = "😀 🎉 🦀 🔥 👍🏽 🌈 🇯🇵 🧑‍💻";
const FACES: [Face; 2] = [Face::Inter, Face::Lilex];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Face {
    Inter,
    Lilex,
}

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Type/Fonts", fonts)
        .story("Foundations/Type/Font roles", roles)
}

fn fonts(_: Controls) -> impl View {
    let weights = [
        ("Regular", 400.0, false),
        ("Medium", 500.0, false),
        ("SemiBold", 600.0, false),
        ("Bold", 700.0, false),
    ];
    let styles = [
        ("Regular", 400.0, false),
        ("Bold", 700.0, false),
        ("Italic", 400.0, true),
        ("Bold Italic", 700.0, true),
    ];
    let titles = [("SemiBold", 600.0, false)];
    let counts = format!(
        "bundled_fonts() holds {} faces; standalone_fonts() adds the emoji face for {}.",
        bundled_fonts().count(),
        standalone_fonts().count()
    );
    page(view! {
        <div flex col gap=Space::X8>
            <text small secondary>{counts}</text>
            {family("UI", "ui", FontRole::Ui, UI_FONT, faces(UI_SPECIMEN, Text::body, weights))}
            {family("Code", "code", FontRole::Code, CODE_FONT, faces(CODE_SPECIMEN, Text::code, styles))}
            {family("Display", "display", FontRole::Display, DISPLAY_FONT, faces(DISPLAY_SPECIMEN, Text::display, titles))}
            {family("Emoji", "emoji", FontRole::Ui, "Twemoji", faces(EMOJI_SPECIMEN, Text::heading, [("Color", 600.0, false)]))}
        </div>
    })
}

fn family<const N: usize>(
    title: &'static str,
    slug: &'static str,
    role: FontRole,
    constant: &'static str,
    rows: [impl View; N],
) -> impl View {
    let detail = match slug {
        "emoji" => "emoji_font(), drawn in colour without system fonts".to_owned(),
        _ => format!("FontRole::{role:?} · {}_FONT", slug.to_uppercase()),
    };
    view! {
        <div flex col gap=Space::X3>
            <div flex items_end justify_between gap=Space::X3 flex_wrap>
                <div flex items_end gap=Space::X2>
                    <text title primary>{title}</text>
                    <text title accent test_id={format!("font-{slug}-family")}>{constant}</text>
                </div>
                <text small muted font=FontRole::Code>{detail}</text>
            </div>
            <div flex col gap=Space::X1 p=Space::X4 rounded=Radius::Control bg=Ground::Surface
                 border=1.0 border_color=Ink::BorderSubtle>
                {..rows}
            </div>
        </div>
    }
}

fn faces<const N: usize>(
    specimen: &'static str,
    style: fn(Text) -> Text,
    faces: [(&'static str, f32, bool); N],
) -> [impl View; N] {
    faces.map(|(name, weight, italic)| {
        let sample = style(text(specimen)).weight(weight).primary();
        view! {
            <div flex items_baseline gap=Space::X4 py=Space::X1 flex_wrap>
                <div w=NAME flex_none><text small muted>{name}</text></div>
                <div flex_1 min_w=0.0>{sample.when(italic, Text::italic)}</div>
            </div>
        }
    })
}

fn roles(controls: Controls) -> impl View {
    let ui = controls.choice("ui", FACES, Face::Inter);
    let code = controls.choice("code", FACES, Face::Lilex);
    dynamic(move || {
        UiStyle {
            fonts: Fonts {
                ui: ui.get().family().into(),
                code: code.get().family().into(),
                ..Fonts::default()
            },
            ..UiStyle::current()
        }
        .provide();
        let line = |role: FontRole, sample: &'static str| {
            let shown = text(sample)
                .primary()
                .test_id(format!("role-{role:?}").to_lowercase());
            let shown = match role {
                FontRole::Ui => shown.body(),
                FontRole::Code => shown.code(),
                FontRole::Display => shown.display(),
            };
            view! {
                <div flex col gap=Space::X1>
                    <text small muted font=FontRole::Code>{format!("FontRole::{role:?} → {}", role.name())}</text>
                    {shown}
                </div>
            }
        };
        view! {
            <div flex col gap=Space::X6 w=SAMPLE>
                {line(FontRole::Ui, "Every widget draws its text with the UI role.")}
                {line(FontRole::Code, "let code = FontRole::Code.name();")}
                {line(FontRole::Display, "Five Finger Falls, after rain")}
            </div>
        }
    })
}

impl Face {
    fn family(self) -> &'static str {
        match self {
            Face::Inter => UI_FONT,
            Face::Lilex => CODE_FONT,
        }
    }
}
