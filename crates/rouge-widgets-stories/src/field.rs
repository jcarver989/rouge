use crate::fixtures::Length;
use rouge::core::{Styled, View, dynamic};
use rouge::reactive::memo;
use rouge::widgets::tokens::CARD_WIDTH;
use rouge::widgets::{field, text_input};
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Inputs/Field", playground)
        .states(["label", "hint", "error"])
}

fn playground(controls: Controls) -> impl View {
    let label = controls.choice("label", Length::ALL, Length::Short);
    let hint = controls.bool("hint", true);
    let error = controls.bool("error", false);
    let value = controls.text("value", "Late night");
    let error = memo(move || error.get().then(|| "Choose a shorter name".to_owned()));
    dynamic(move || {
        let control = text_input(value).placeholder("Name your playlist");
        let field = field(label.get().of("Playlist name"), control)
            .error(error)
            .test_id("field");
        let field = if hint.get() {
            field.hint("Shown on your profile")
        } else {
            field
        };
        field.w(CARD_WIDTH)
    })
}
