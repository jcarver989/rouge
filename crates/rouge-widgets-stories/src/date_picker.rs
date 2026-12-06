use rouge::core::{Div, Styled, View, div, dynamic, text};
use rouge::reactive::{Signal, signal};
use rouge::widgets::tokens::{CARD_WIDTH, Space};
use rouge::widgets::{Date, UiStyles, date_picker};
use rouge_stories::{Controls, Stories};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Inputs/Date picker", playground)
}

fn playground(controls: Controls) -> impl View {
    let first = controls.number("first year", 2016.0, 1950.0..=2026.0);
    let last = controls.number("last year", 2036.0, 2026.0..=2100.0);
    let value = signal(Date::new(2026, 3, 14));
    let picker = dynamic(move || {
        let years = first.get().round() as i32..=last.get().round() as i32;
        date_picker(value).years(years).test_id("date")
    });
    column().child(picker).child(readout("date-value", value))
}

fn column() -> Div {
    div().flex().col().gap(Space::X4).w(CARD_WIDTH)
}

fn readout(id: &'static str, date: Signal<Date>) -> Div {
    let shown = move || {
        let date = date.get();
        let month = MONTHS[usize::from(date.month - 1)];
        format!("{} {month} {}", date.day, date.year)
    };
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(Space::X3)
        .child(text("Date").small().secondary())
        .child(text(shown).body().primary().test_id(id))
}
