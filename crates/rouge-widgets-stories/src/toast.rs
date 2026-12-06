use rouge::core::{Styled, View, div, view};
use rouge::widgets::{ButtonVariant, NoticeTone, Toasts, button, toast};
use rouge_stories::{Controls, Stories};
use std::time::Duration;

const TONES: [NoticeTone; 5] = [
    NoticeTone::Neutral,
    NoticeTone::Info,
    NoticeTone::Positive,
    NoticeTone::Warning,
    NoticeTone::Error,
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Feedback/Toast", playground)
}

fn playground(controls: Controls) -> impl View {
    let message = controls.text("message", "Added to Late night");
    let detail = controls.text("detail", "12 tracks, 48 minutes");
    let tone = controls.choice("tone", TONES, NoticeTone::Positive);
    let action = controls.bool("action", true);
    let as_banner = controls.bool("banner", false);
    let seconds = controls.number("duration", 4.0, 1.0..=10.0);
    let undo = controls.action("undo");
    let toasts = Toasts::install();
    let show = move || {
        let mut shown = toast(message.get_untracked())
            .tone(tone.get_untracked())
            .duration(Duration::from_secs_f32(seconds.get_untracked()));
        let detail = detail.get_untracked();
        if !detail.is_empty() {
            shown = shown.detail(detail);
        }
        if action.get_untracked() {
            shown = shown.action("Undo", undo);
        }
        if as_banner.get_untracked() {
            shown = shown.banner();
        }
        toasts.show(shown);
    };
    show();
    view! {
        <div>
            <button label="Show toast" test_id="show" variant=ButtonVariant::Secondary on_click=show/>
            {toasts}
        </div>
    }
}
