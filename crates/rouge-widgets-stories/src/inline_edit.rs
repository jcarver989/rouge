use rouge::core::{Div, Prop, Styled, View, div, dynamic, text};
use rouge::widgets::tokens::{CARD_WIDTH, Space};
use rouge::widgets::{UiStyles, inline_edit};
use rouge_stories::{Controls, Stories};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    Body,
    Title,
    Heading,
}

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Inputs/Inline edit", playground)
        .states(["look"])
}

fn playground(controls: Controls) -> impl View {
    let value = controls.text("value", "Quarterly report");
    let look = controls.choice(
        "look",
        [Look::Body, Look::Title, Look::Heading],
        Look::Title,
    );
    let begun = controls.bool("begin editing", false);
    let commit = controls.action("commit");
    let cancel = controls.action("cancel");
    let edit = dynamic(move || {
        let edit = inline_edit(Prop::Dynamic(Rc::new(move || value.get())))
            .on_commit(move |text: String| {
                value.set(text);
                commit.call();
            })
            .on_cancel(cancel)
            .test_id("edit");
        let edit = if begun.get() {
            edit.begin_editing()
        } else {
            edit
        };
        match look.get() {
            Look::Body => edit,
            Look::Title => edit.title(),
            Look::Heading => edit.heading(),
        }
    });
    column().child(edit).child(hint())
}

fn column() -> Div {
    div().flex().col().gap(Space::X4).w(CARD_WIDTH)
}

fn hint() -> impl View {
    text("Double-click or double-tap to edit. Enter keeps the change and Escape discards it.")
        .small()
        .secondary()
}
