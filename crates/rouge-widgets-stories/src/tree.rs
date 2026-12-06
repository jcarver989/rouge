use crate::fixtures::Length;
use rouge::core::{Div, Styled, View, div, dynamic};
use rouge::widgets::tokens::Space;
use rouge::widgets::{IconName, SelectionState, Slotted, muted_text, tree_row};
use rouge_stories::{Controls, Stories};

const WIDTH: f32 = 320.0;
const SELECTIONS: [SelectionState; 4] = [
    SelectionState::None,
    SelectionState::Selected,
    SelectionState::Focused,
    SelectionState::Disabled,
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Collections/Tree", playground)
        .states(["label", "selection", "expandable"])
}

fn playground(controls: Controls) -> impl View {
    let label = controls.choice("label", Length::ALL, Length::Short);
    let depth = controls.number("depth", 1.0, 0.0..=6.0);
    let expandable = controls.bool("expandable", true);
    let expanded = controls.bool("expanded", true);
    let icon = controls.bool("icon", true);
    let count = controls.bool("count", false);
    let selection = controls.choice("selection", SELECTIONS, SelectionState::Selected);
    let click = controls.action("click");
    let toggle = controls.action("toggle");
    let row = dynamic(move || {
        let row = tree_row(label.get().of("components"))
            .depth(depth.get() as usize)
            .selection(move || selection.get())
            .on_click(click)
            .on_toggle(move || {
                expanded.update(|open| *open = !*open);
                toggle.call();
            })
            .test_id("row");
        let row = if expandable.get() {
            row.expanded(move || expanded.get())
        } else {
            row
        };
        let row = if icon.get() {
            let folder = if expanded.get() && expandable.get() {
                IconName::FolderOpen
            } else {
                IconName::Folder
            };
            row.icon(folder)
        } else {
            row
        };
        if count.get() {
            row.child(muted_text("12".to_owned()))
        } else {
            row
        }
    });
    frame().child(row)
}

fn frame() -> Div {
    div().flex().col().w_full().max_w(WIDTH).p(Space::X4)
}
