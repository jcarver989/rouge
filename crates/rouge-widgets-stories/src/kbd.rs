use rouge::core::{Styled, View, dynamic};
use rouge::widgets::{kbd, key_hints};
use rouge_stories::{Controls, Stories};

const HINTS: [(&str, &str); 6] = [
    ("↑↓", "Move"),
    ("Enter", "Open"),
    ("⌘K", "Search"),
    ("⌘⇧P", "Commands"),
    ("Tab", "Next field"),
    ("Esc", "Close"),
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Content/Kbd", kbd_playground)
        .story("Content/Key hints", key_hints_playground)
        .states(["hints"])
}

fn kbd_playground(controls: Controls) -> impl View {
    let keys = controls.text("keys", "⌘K");
    dynamic(move || kbd(keys.get()))
}

fn key_hints_playground(controls: Controls) -> impl View {
    let count = controls.number("hints", 4.0, 1.0..=6.0);
    let width = controls.number("width", 320.0, 160.0..=360.0);
    dynamic(move || {
        let shown = HINTS.iter().take(count.get().round() as usize).copied();
        key_hints(shown).w(width.get())
    })
}
