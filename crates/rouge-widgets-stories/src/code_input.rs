use rouge::core::{Styled, View, dynamic};
use rouge::widgets::code_input;
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Inputs/Code input", playground)
        .states(["length"])
}

fn playground(controls: Controls) -> impl View {
    let value = controls.text("value", "");
    let length = controls.choice("length", [4_usize, 6, 8], 6);
    let complete = controls.action("complete");
    dynamic(move || {
        code_input(value, length.get())
            .on_complete(move |_: String| complete.call())
            .access_label("Verification code")
            .test_id("code")
    })
}
