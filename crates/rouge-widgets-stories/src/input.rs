use rouge::core::{ContentType, InputHints, Styled, View, dynamic};
use rouge::widgets::text_input;
use rouge::widgets::tokens::CARD_WIDTH;
use rouge_stories::{Controls, Stories};

const CONTENT: [ContentType; 6] = [
    ContentType::Text,
    ContentType::Email,
    ContentType::Url,
    ContentType::Number,
    ContentType::Phone,
    ContentType::Search,
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Inputs/Text input", playground)
        .states(["multiline"])
}

fn playground(controls: Controls) -> impl View {
    let value = controls.text("value", "");
    let placeholder = controls.text("placeholder", "Search the docs");
    let multiline = controls.bool("multiline", false);
    let rows = controls.number("rows", 3.0, 1.0..=8.0);
    let submit_on_enter = controls.bool("submit on enter", true);
    let content = controls.choice("content", CONTENT, ContentType::Text);
    let submit = controls.action("submit");
    dynamic(move || {
        let input = text_input(value)
            .placeholder(placeholder.get())
            .input_hints(InputHints {
                content: content.get(),
                ..InputHints::default()
            })
            .on_submit(move |_: String| submit.call())
            .access_label("Search")
            .test_id("input")
            .w(CARD_WIDTH);
        let input = if submit_on_enter.get() {
            input.submit_on_enter()
        } else {
            input
        };
        if multiline.get() {
            let rows = rows.get().round() as usize;
            input.multiline().min_rows(rows).max_rows(rows)
        } else {
            input
        }
    })
}
