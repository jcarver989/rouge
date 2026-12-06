use rouge::core::{Styled, View, div, dynamic, text, view};
use rouge::reactive::signal;
use rouge::widgets::tokens::Space;
use rouge::widgets::{UiStyles, radio, toggle};
use rouge_stories::{Controls, Stories};

const QUALITIES: [&str; 3] = ["Lossless", "High", "Data saver"];
const ROW_WIDTH: f32 = 240.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Inputs/Toggle", toggle_playground)
        .states(["checked", "disabled"])
        .story("Inputs/Radio", radio_playground)
        .states(["selected", "disabled"])
}

fn toggle_playground(controls: Controls) -> impl View {
    let checked = controls.bool("checked", true);
    let disabled = controls.bool("disabled", false);
    let label = controls.text("label", "Notifications");
    let switch = toggle(checked)
        .disabled(disabled)
        .access_label(move || label.get())
        .test_id("toggle");
    view! {
        <div flex items_center justify_between gap=Space::X6 w=ROW_WIDTH>
            <text body primary>{move || label.get()}</text>
            {switch}
        </div>
    }
}

fn radio_playground(controls: Controls) -> impl View {
    let chosen = controls.choice("selected", QUALITIES, "High");
    let disabled = controls.bool("disabled", false);
    dynamic(move || {
        let selected = signal(chosen.get());
        let radios =
            QUALITIES.map(|quality| radio(selected, quality).label(quality).disabled(disabled));
        view! {
            <div flex col gap=Space::X1>
                <text label primary>"Streaming quality"</text>
                {..radios}
            </div>
        }
    })
}
