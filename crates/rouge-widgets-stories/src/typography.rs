use crate::support::page;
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
const INKS: [Ink; 4] = [Ink::Primary, Ink::Secondary, Ink::Muted, Ink::Accent];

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ink {
    Primary,
    Secondary,
    Muted,
    Accent,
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
        let preset = style.preset(&TypeScale::current());
        let name = style.method();
        let measure = format!(
            "{} / {} · {}",
            preset.size,
            line_px(preset),
            preset.weight
        );
        view! {
            <div flex col gap=Space::X1 py=Space::X3 border_t=1.0 border_color=Role::BorderSubtle
                 test_id={format!("type-{}", name.replace('_', "-"))}>
                <div flex items_center justify_between gap=Space::X3>
                    <text small primary font=FontRole::Code test_id={format!("type-{}-name", name.replace('_', "-"))}>{name}</text>
                    <text small muted font=FontRole::Code no_wrap>{measure}</text>
                </div>
                {style.apply(text(sample)).primary()}
            </div>
        }
    });
    page(view! {
        <div flex col gap=Space::X4>
            <text small secondary>
                "Each style of TypeScale::current(), with its size, line height and weight. Line heights are whole units, so text stays on the 4 px grid however it wraps."
            </text>
            <div flex col>{..rows}</div>
        </div>
    })
}

fn playground(controls: Controls) -> impl View {
    let words = controls.text(
        "text",
        "Type sits on a 4 px grid, so a block of text ends on the unit however it wraps.",
    );
    let style = controls.choice("style", STYLES, Style::Body);
    let ink = controls.choice("ink", INKS, Ink::Primary);
    let factor = controls.number("scale", 1.0, 0.75..=1.5);
    let specimen = dynamic(move || {
        scaled(factor.get()).provide();
        ink.get()
            .apply(style.get().apply(text(words)))
            .test_id("specimen")
    });
    let measure = move || {
        let style = style.get();
        let preset = style.preset(&scaled(factor.get()));
        format!(
            "{}() · {} / {} · {}",
            style.method(),
            preset.size,
            line_px(preset),
            preset.weight
        )
    };
    view! {
        <div flex col gap=Space::X3 w=SAMPLE>
            {specimen}
            <text small muted font=FontRole::Code>{measure}</text>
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

impl Style {
    fn preset(self, scale: &TypeScale) -> Typography {
        match self {
            Style::Display => scale.display,
            Style::Heading => scale.heading,
            Style::Reading => scale.reading,
            Style::Title => scale.title,
            Style::BodyStrong => scale.body_strong,
            Style::Body => scale.body,
            Style::Code => scale.code,
            Style::Label => scale.label,
            Style::Small => scale.small,
            Style::CaptionStrong => scale.caption_strong,
            Style::Caption => scale.caption,
        }
    }

    fn method(self) -> &'static str {
        match self {
            Style::Display => "display",
            Style::Heading => "heading",
            Style::Reading => "reading",
            Style::Title => "title",
            Style::BodyStrong => "body_strong",
            Style::Body => "body",
            Style::Code => "code",
            Style::Label => "label",
            Style::Small => "small",
            Style::CaptionStrong => "caption_strong",
            Style::Caption => "caption",
        }
    }

    fn apply(self, text: Text) -> Text {
        match self {
            Style::Display => text.display(),
            Style::Heading => text.heading(),
            Style::Reading => text.reading(),
            Style::Title => text.title(),
            Style::BodyStrong => text.body_strong(),
            Style::Body => text.body(),
            Style::Code => text.code(),
            Style::Label => text.label(),
            Style::Small => text.small(),
            Style::CaptionStrong => text.caption_strong(),
            Style::Caption => text.caption(),
        }
    }
}

impl Ink {
    fn apply(self, text: Text) -> Text {
        match self {
            Ink::Primary => text.primary(),
            Ink::Secondary => text.secondary(),
            Ink::Muted => text.muted(),
            Ink::Accent => text.accent(),
        }
    }
}
