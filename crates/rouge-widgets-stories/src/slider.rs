use rouge::core::{Styled, View, dynamic};
use rouge::widgets::slider;
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Inputs/Slider", playground).states(["value"])
}

fn playground(controls: Controls) -> impl View {
    let value = controls.number("value", 0.4, 0.0..=1.0);
    let stepped = controls.bool("stepped", false);
    let formatted = controls.bool("formatted", false);
    dynamic(move || {
        let slider = slider(value)
            .access_label("Volume")
            .test_id("slider")
            .w(240.0);
        let slider = if stepped.get() {
            slider.step(0.1)
        } else {
            slider
        };
        if formatted.get() {
            slider.format(|value| format!("{:.0}%", value * 100.0))
        } else {
            slider
        }
    })
}
