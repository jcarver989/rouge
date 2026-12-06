use rouge::core::{Div, Styled, View, div, dynamic, text};
use rouge::reactive::signal;
use rouge::widgets::tokens::{CARD_WIDTH, Space};
use rouge::widgets::{UiStyles, wheel};
use rouge_stories::{Controls, Stories};

const FLAVORS: [&str; 7] = [
    "Vanilla",
    "Chocolate",
    "Strawberry",
    "Pistachio",
    "Mango",
    "Hazelnut",
    "Lemon",
];
const SIZES: [&str; 3] = ["Small", "Medium", "Large"];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Labels {
    Flavors,
    Sizes,
    Hours,
}

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Inputs/Wheel", playground).states(["labels"])
}

fn playground(controls: Controls) -> impl View {
    let labels = controls.choice(
        "labels",
        [Labels::Flavors, Labels::Sizes, Labels::Hours],
        Labels::Flavors,
    );
    let width = controls.number("width", 160.0, 80.0..=CARD_WIDTH);
    let selected = signal(3_usize);
    let names = move || -> Vec<String> {
        match labels.get() {
            Labels::Flavors => FLAVORS.map(str::to_owned).to_vec(),
            Labels::Sizes => SIZES.map(str::to_owned).to_vec(),
            Labels::Hours => (1..=12).map(|hour| hour.to_string()).collect(),
        }
    };
    let picker = dynamic(move || {
        wheel(selected, names())
            .access_label("Choice")
            .test_id("wheel")
            .w(width.get())
    });
    let shown = move || {
        let names = names();
        let at = selected.get().min(names.len().saturating_sub(1));
        names.get(at).cloned().unwrap_or_default()
    };
    div()
        .flex()
        .col()
        .items_center()
        .gap(Space::X4)
        .w(CARD_WIDTH)
        .child(picker)
        .child(readout("Choice", "wheel-value", shown))
}

fn readout(label: &'static str, id: &'static str, value: impl Fn() -> String + 'static) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(Space::X3)
        .w_full()
        .child(text(label).small().secondary())
        .child(text(value).body().primary().test_id(id))
}
