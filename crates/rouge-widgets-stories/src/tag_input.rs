use rouge::core::{Div, Styled, View, div, dynamic, text};
use rouge::reactive::{KeyedList, keyed_list};
use rouge::widgets::tokens::{CARD_WIDTH, Space};
use rouge::widgets::{UiStyles, tag_input};
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Inputs/Tag input", playground)
}

fn playground(controls: Controls) -> impl View {
    let placeholder = controls.text("placeholder", "Add a mood");
    let tags = tags(&["ambient", "vinyl"]);
    let field = dynamic(move || {
        let field = tag_input(tags).access_label("Moods").test_id("tags");
        let placeholder = placeholder.get();
        if placeholder.is_empty() {
            field
        } else {
            field.placeholder(placeholder)
        }
    });
    column().child(field).child(readout("tags-value", tags))
}

fn tags(names: &[&str]) -> KeyedList<String, String> {
    let tags = keyed_list(String::clone);
    tags.extend(names.iter().map(|name| (*name).to_owned()));
    tags
}

fn column() -> Div {
    div().flex().col().gap(Space::X4).w(CARD_WIDTH)
}

fn readout(id: &'static str, tags: KeyedList<String, String>) -> Div {
    let shown = move || {
        let names = tags.keys().get();
        if names.is_empty() {
            "None".to_owned()
        } else {
            names.join(", ")
        }
    };
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(Space::X3)
        .child(text("Tags").small().secondary())
        .child(text(shown).body().primary().truncate().test_id(id))
}
