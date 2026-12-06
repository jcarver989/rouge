use rouge::core::{Styled, View, dynamic};
use rouge::reactive::signal;
use rouge::widgets::search_field;
use rouge::widgets::tokens::CARD_WIDTH;
use rouge_stories::{Controls, Stories};

const SCOPES: [&str; 3] = ["All", "Unread", "Flagged"];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Inputs/Search field", playground)
        .states(["scopes"])
}

fn playground(controls: Controls) -> impl View {
    let value = controls.text("value", "");
    let placeholder = controls.text("placeholder", "Search the library");
    let scoped = controls.bool("scopes", false);
    let submit = controls.action("submit");
    let scope = signal(0_usize);
    dynamic(move || {
        let field = search_field(value)
            .on_submit(move |_: String| submit.call())
            .access_label("Search")
            .test_id("search")
            .w(CARD_WIDTH);
        let placeholder = placeholder.get();
        let field = if placeholder.is_empty() {
            field
        } else {
            field.placeholder(placeholder)
        };
        if scoped.get() {
            field.scopes(scope, SCOPES)
        } else {
            field
        }
    })
}
