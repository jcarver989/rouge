use rouge::core::{Role, Styled, View, div, dynamic, text, view};
use rouge::widgets::tokens::Space;
use rouge::widgets::{
    Icon, IconName, NoticeTone, Slotted, UiStyles, badge, count_badge, list_row, unread_dot,
};
use rouge_stories::{Controls, Stories};

const TONES: [NoticeTone; 5] = [
    NoticeTone::Neutral,
    NoticeTone::Info,
    NoticeTone::Positive,
    NoticeTone::Warning,
    NoticeTone::Error,
];
const ROW_WIDTH: f32 = 280.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Feedback/Badge", playground)
        .states(["tone"])
        .story("Feedback/Count badge", count_playground)
        .states(["count", "quiet"])
        .story("Feedback/Unread dot", unread_playground)
        .states(["unread"])
}

fn playground(controls: Controls) -> impl View {
    let label = controls.text("label", "Beta");
    let tone = controls.choice("tone", TONES, NoticeTone::Info);
    dynamic(move || badge(label.get(), tone.get()))
}

fn count_playground(controls: Controls) -> impl View {
    let count = controls.number("count", 3.0, 0.0..=150.0);
    let quiet = controls.bool("quiet", false);
    let shown = move || count.get().round() as usize;
    dynamic(move || {
        let counter = count_badge(shown).test_id("count");
        let counter = if quiet.get() {
            counter.quiet()
        } else {
            counter
        };
        view! {
            <div flex items_center gap=Space::X2 w=ROW_WIDTH>
                {Icon::new(IconName::Bell, Role::TextSecondary)}
                <text body primary flex_1>"Notifications"</text>
                {counter}
            </div>
        }
    })
}

fn unread_playground(controls: Controls) -> impl View {
    let unread = controls.bool("unread", true);
    let row = |title: &'static str, detail: &'static str, fresh: bool| {
        let dot = move || {
            if fresh && unread.get() {
                Some(unread_dot())
            } else {
                None
            }
        };
        view! {
            <list_row access_label=title>
                <div flex items_center justify_center w=Space::X3>
                    <dynamic>{dot()}</dynamic>
                </div>
                <div flex col flex_1 min_w=0.0 py=Space::X2>
                    <text label primary>{title}</text>
                    <text small secondary no_wrap>{detail}</text>
                </div>
            </list_row>
        }
    };
    view! {
        <div flex col w=ROW_WIDTH>
            {row("Ines Okafor", "New mix is up, have a listen", true)}
            {row("Tomas Reyes", "Paper boats, final master", true)}
            {row("Mira Sato", "Thanks for the notes", false)}
        </div>
    }
}
