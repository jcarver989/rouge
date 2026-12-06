use rouge::core::{Div, Styled, View, div, dynamic, text};
use rouge::reactive::signal;
use rouge::widgets::tokens::{CARD_WIDTH, Space};
use rouge::widgets::{UiStyles, number_field};
use rouge_stories::{Controls, Stories};

const STEPS: [f64; 4] = [0.1, 0.5, 1.0, 5.0];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Inputs/Number field", playground)
}

fn playground(controls: Controls) -> impl View {
    let label = controls.text("label", "Gain");
    let suffix = controls.text("suffix", "dB");
    let min = controls.number("min", -12.0, -100.0..=0.0);
    let max = controls.number("max", 12.0, 0.0..=100.0);
    let step = controls.choice("step", STEPS, 0.5);
    let value = signal(2.5_f64);
    let field = dynamic(move || {
        let field = number_field(value)
            .range((f64::from(min.get()), f64::from(max.get())))
            .step(step.get())
            .test_id("number");
        let label = label.get();
        let field = if label.is_empty() {
            field.access_label("Number")
        } else {
            field.label(label)
        };
        let suffix = suffix.get();
        if suffix.is_empty() {
            field
        } else {
            field.suffix(suffix)
        }
    });
    column()
        .child(field)
        .child(readout("number-value", move || value.get().to_string()))
}

fn column() -> Div {
    div().flex().col().gap(Space::X4).w(CARD_WIDTH)
}

fn readout(id: &'static str, value: impl Fn() -> String + 'static) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(Space::X3)
        .child(text("Value").small().secondary())
        .child(text(value).body().primary().test_id(id))
}
