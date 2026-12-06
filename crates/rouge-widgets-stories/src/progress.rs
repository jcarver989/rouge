use rouge::core::{Fill, Role, Styled, View, div, dynamic, text, view};
use rouge::widgets::tokens::{ICON_SIZE, ICON_SIZE_LARGE, Space};
use rouge::widgets::{UiStyles, muted_text, progress, progress_ring, rail, separator, spinner};
use rouge_stories::{Controls, Stories};

const WIDTH: f32 = 280.0;
const INKS: [Role; 5] = [
    Role::Accent,
    Role::Info,
    Role::Positive,
    Role::Warning,
    Role::Destructive,
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Feedback/Progress", progress_playground)
        .states(["value"])
        .story("Feedback/Progress ring", ring_playground)
        .states(["value", "color"])
        .story("Feedback/Spinner", spinner_playground)
        .states(["arc"])
        .story("Layout/Separator", separator_playground)
        .states(["vertical"])
        .story("Layout/Rail", rail_playground)
        .states(["color"])
}

fn percent(share: f32) -> String {
    format!("{:.0}%", share * 100.0)
}

fn progress_playground(controls: Controls) -> impl View {
    let value = controls.number("value", 0.6, 0.0..=1.0);
    view! {
        <div flex col gap=Space::X2 w=WIDTH>
            <div flex justify_between>
                <text label primary>"Syncing library"</text>
                <text small secondary>{move || percent(value.get())}</text>
            </div>
            {progress(value).access_label("Syncing library")}
        </div>
    }
}

fn ring_playground(controls: Controls) -> impl View {
    let value = controls.number("value", 0.65, 0.0..=1.0);
    let ink = controls.choice("color", INKS, Role::Accent);
    let size = controls.number("size", ICON_SIZE, ICON_SIZE..=64.0);
    view! {
        <div flex items_center gap=Space::X3>
            {progress_ring(value, move || Fill::Role(ink.get())).size(size)}
            <text small secondary>{move || percent(value.get())}</text>
        </div>
    }
}

fn spinner_playground(controls: Controls) -> impl View {
    let arc = controls.choice("arc", INKS, Role::Accent);
    let track = controls.choice(
        "track",
        [Role::Text, Role::TextMuted, Role::Accent],
        Role::Text,
    );
    let size = controls.number("size", ICON_SIZE_LARGE, ICON_SIZE..=64.0);
    spinner()
        .arc(move || Fill::Role(arc.get()))
        .track(move || Fill::Role(track.get()))
        .size(size)
        .test_id("spinner")
}

fn separator_playground(controls: Controls) -> impl View {
    let vertical = controls.bool("vertical", false);
    dynamic(move || {
        if vertical.get() {
            view! {
                <div flex items_center gap=Space::X3 h=Space::X8>
                    <text body primary>"Left"</text>
                    {separator().vertical()}
                    <text body primary>"Right"</text>
                </div>
            }
        } else {
            view! {
                <div flex col gap=Space::X3 w=WIDTH>
                    <text body primary>"Above"</text>
                    {separator()}
                    <text body primary>"Below"</text>
                </div>
            }
        }
    })
}

fn rail_playground(controls: Controls) -> impl View {
    let ink = controls.choice("color", INKS, Role::Accent);
    view! {
        <div flex gap=Space::X3 w=WIDTH>
            {rail(move || Fill::Role(ink.get()))}
            <div flex col gap=Space::X1 py=Space::X1>
                <text label primary>"Ines Okafor"</text>
                <muted_text>"Slow records about fast cities. The rail stretches to the height of its row."</muted_text>
            </div>
        </div>
    }
}
