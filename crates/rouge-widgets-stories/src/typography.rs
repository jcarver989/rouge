use crate::support::{noted, page, spec};
use rouge::core::{Role, Styled, Text, Typography, View, div, dynamic, text, view};
use rouge::widgets::tokens::{Space, UNIT};
use rouge::widgets::typography::{
    BODY, BODY_STRONG, CAPTION, CAPTION_STRONG, CODE, DISPLAY, HEADING, LABEL, READING, SMALL,
    TITLE,
};
use rouge::widgets::{FontRole, TypeScale, UiStyles};
use rouge_stories::{Controls, Stories};

const SAMPLE: f32 = 320.0;
const STYLES: [Style; 11] = [
    Style::Display,
    Style::Heading,
    Style::Reading,
    Style::Title,
    Style::BodyStrong,
    Style::Body,
    Style::Code,
    Style::Label,
    Style::Small,
    Style::CaptionStrong,
    Style::Caption,
];
const INKS: [Role; 4] = [
    Role::Text,
    Role::TextSecondary,
    Role::TextMuted,
    Role::AccentInk,
];

type Preset = fn(&TypeScale) -> Typography;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
    Display,
    Heading,
    Reading,
    Title,
    BodyStrong,
    Body,
    Code,
    Label,
    Small,
    CaptionStrong,
    Caption,
}

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Type/Scale", scale)
        .story("Foundations/Type/Playground", playground)
        .states(["ink"])
}

fn scale(controls: Controls) -> impl View {
    let sample = controls.text("sample", "Soft machinery, side two");
    let rows = STYLES.map(|style| {
        let (name, preset, apply) = style.parts();
        spec(name, measure(preset(&TypeScale::current())))
            .gap(Space::X1)
            .py(Space::X3)
            .test_id(format!("type-{}", name.replace('_', "-")))
            .child(apply(text(sample)).primary())
    });
    let note = "Each style of TypeScale::current(), with its size, line height and weight. Line heights are whole units, so text stays on the 4 px grid however it wraps.";
    page(noted(Space::X4, note).child(div().flex().col().children(rows)))
}

fn playground(controls: Controls) -> impl View {
    let words = controls.text(
        "text",
        "Type sits on a 4 px grid, so a block of text ends on the unit however it wraps.",
    );
    let style = controls.choice("style", STYLES, Style::Body);
    let ink = controls.choice("ink", INKS, Role::Text);
    let factor = controls.number("scale", 1.0, 0.75..=1.5);
    let specimen = dynamic(move || {
        scaled(factor.get()).provide();
        let (_, _, apply) = style.get().parts();
        apply(text(words)).text_color(ink.get()).test_id("specimen")
    });
    let detail = move || {
        let (name, preset, _) = style.get().parts();
        format!("{name}() · {}", measure(preset(&scaled(factor.get()))))
    };
    view! {
        <div flex col gap=Space::X3 w=SAMPLE>
            {specimen}
            <text small muted font=FontRole::Code>{detail}</text>
        </div>
    }
}

fn scaled(factor: f32) -> TypeScale {
    let by = |preset: Typography| {
        let size = (preset.size * factor).round();
        let line = (line_px(preset) * factor / UNIT).round() * UNIT;
        Typography {
            size,
            line_height: line / size,
            ..preset
        }
    };
    TypeScale {
        caption: by(CAPTION),
        caption_strong: by(CAPTION_STRONG),
        small: by(SMALL),
        label: by(LABEL),
        body: by(BODY),
        body_strong: by(BODY_STRONG),
        title: by(TITLE),
        heading: by(HEADING),
        display: by(DISPLAY),
        code: by(CODE),
        reading: by(READING),
    }
}

fn line_px(preset: Typography) -> f32 {
    (preset.size * preset.line_height).round()
}

fn measure(preset: Typography) -> String {
    format!("{} / {} · {}", preset.size, line_px(preset), preset.weight)
}

impl Style {
    fn parts(self) -> (&'static str, Preset, fn(Text) -> Text) {
        match self {
            Style::Display => ("display", |scale| scale.display, Text::display),
            Style::Heading => ("heading", |scale| scale.heading, Text::heading),
            Style::Reading => ("reading", |scale| scale.reading, Text::reading),
            Style::Title => ("title", |scale| scale.title, Text::title),
            Style::BodyStrong => ("body_strong", |scale| scale.body_strong, Text::body_strong),
            Style::Body => ("body", |scale| scale.body, Text::body),
            Style::Code => ("code", |scale| scale.code, Text::code),
            Style::Label => ("label", |scale| scale.label, Text::label),
            Style::Small => ("small", |scale| scale.small, Text::small),
            Style::CaptionStrong => (
                "caption_strong",
                |scale| scale.caption_strong,
                Text::caption_strong,
            ),
            Style::Caption => ("caption", |scale| scale.caption, Text::caption),
        }
    }
}
