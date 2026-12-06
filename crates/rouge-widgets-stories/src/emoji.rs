use rouge::core::{Styled, View, div, dynamic, text, view};
use rouge::reactive::{Callback, Signal, signal};
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{Material, MaterialExt, UiStyles, emoji_picker};
use rouge_stories::{Controls, Stories};

const FREQUENT: [&str; 6] = ["+1", "joy", "tada", "fire", "eyes", "rocket"];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Overlays/Emoji picker", playground)
        .states(["frequent"])
}

fn picked_line(picked: Signal<String>) -> impl View {
    view! { <text small secondary test_id="picked">{move || picked.get()}</text> }
}

fn panel(on_pick: Callback<(String,)>, frequent: Vec<&'static str>) -> impl View {
    view! {
        <div material=Material::Glass rounded=Radius::Floating>
            <emoji_picker on_pick=on_pick frequent=frequent test_id="emoji"/>
        </div>
    }
}

fn playground(controls: Controls) -> impl View {
    let with_frequent = controls.bool("frequent", true);
    let report = controls.action("pick");
    let picked = signal(String::from("Nothing picked"));
    let on_pick = Callback::from(move |emoji: String| {
        picked.set(format!("Picked {emoji}"));
        report.call();
    });
    let panel_view = dynamic(move || {
        let frequent = if with_frequent.get() {
            FREQUENT.to_vec()
        } else {
            Vec::new()
        };
        panel(on_pick, frequent)
    });
    view! {
        <div flex col items_center gap=Space::X3>
            {panel_view}
            {picked_line(picked)}
        </div>
    }
}
