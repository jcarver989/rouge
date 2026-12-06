use rouge::core::{Div, Role, Styled, View, div, dynamic, text, view};
use rouge::reactive::{KeyedList, keyed_list, watch};
use rouge::widgets::tokens::{CARD_WIDTH, ICON_SIZE_SMALL, Radius, Space};
use rouge::widgets::{Icon, IconName, UiStyles, sortable};
use rouge_stories::{Controls, Stories};

const TASKS: [&str; 8] = [
    "Write the brief",
    "Sketch the layout",
    "Pick the palette",
    "Build the prototype",
    "Test with five people",
    "Fix what they found",
    "Write the release notes",
    "Ship it",
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Collections/Sortable", playground)
}

fn playground(controls: Controls) -> impl View {
    let count = controls.number("items", 5.0, 1.0..=8.0);
    let reorder = controls.action("reorder");
    dynamic(move || {
        let list = tasks(count.get() as usize);
        watch(
            move || list.keys().get(),
            move |_, before| {
                if before.is_some() {
                    reorder.call();
                }
            },
        );
        frame().child(card(list))
    })
}

fn tasks(count: usize) -> KeyedList<&'static str, &'static str> {
    let list = keyed_list(|task: &&'static str| *task);
    list.extend(TASKS.iter().take(count).copied());
    list
}

fn card(list: KeyedList<&'static str, &'static str>) -> Div {
    let rows = sortable(list, |task: &&'static str, _| {
        let index = TASKS.iter().position(|other| other == task);
        row((*task).to_owned(), index)
    })
    .test_id("tasks");
    surface().child(rows)
}

fn row(task: String, index: Option<usize>) -> Div {
    view! {
        <div flex items_center gap=Space::X3 h=40.0 px=Space::X3 test_id?={index.map(|index| format!("task-{index}"))}
             access_label={task.clone()}>
            {Icon::new(IconName::ChevronsUpDown, Role::TextMuted).size(ICON_SIZE_SMALL)}
            <text body primary truncate>{task}</text>
        </div>
    }
}

fn surface() -> Div {
    div()
        .flex()
        .col()
        .p(Space::X1)
        .rounded(Radius::Control)
        .bg(Role::Elevated)
        .border(1.0)
        .border_color(Role::BorderSubtle)
}

fn frame() -> Div {
    div()
        .flex()
        .col()
        .w_full()
        .max_w(CARD_WIDTH + 2.0 * Space::X4.px())
        .p(Space::X4)
}
