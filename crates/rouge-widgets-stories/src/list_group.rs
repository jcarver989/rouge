use rouge::core::{Div, Styled, View, div, dynamic, text};
use rouge::widgets::tokens::{MODAL_WIDTH_COMPACT, Space};
use rouge::widgets::{IconName, Slotted, UiStyles, icon_tile, list_group, list_row, muted_text};
use rouge_stories::{Controls, Stories};

const SETTINGS: [(IconName, &str, &str); 6] = [
    (IconName::Cloud, "Wi-Fi", "Studio 5G"),
    (IconName::Bell, "Notifications", "On"),
    (IconName::Moon, "Focus", "Off"),
    (IconName::Lock, "Passcode", "Required"),
    (IconName::Globe, "Language", "English"),
    (IconName::Download, "Storage", "48 GB free"),
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Collections/List group", playground)
        .states(["icon tiles", "values", "chevrons"])
}

fn playground(controls: Controls) -> impl View {
    let title = controls.text("title", "Device");
    let rows = controls.number("rows", 3.0, 1.0..=6.0);
    let tiles = controls.bool("icon tiles", true);
    let values = controls.bool("values", true);
    let chevrons = controls.bool("chevrons", true);
    let click = controls.action("click");
    let group = dynamic(move || {
        let rows = SETTINGS
            .iter()
            .take(rows.get() as usize)
            .map(|&(icon, label, value)| {
                let row = list_row()
                    .on_click(click)
                    .access_label(label)
                    .child(text(label).body().truncate());
                let row = if tiles.get() {
                    row.leading(icon_tile(icon))
                } else {
                    row
                };
                let row = if values.get() {
                    row.trailing(muted_text(value.to_owned()))
                } else {
                    row
                };
                if chevrons.get() { row.chevron() } else { row }
            })
            .collect::<Vec<_>>();
        let group = list_group().children(rows).test_id("group");
        let title = title.get();
        if title.is_empty() {
            group
        } else {
            group.title(title)
        }
    });
    frame().child(group)
}

fn frame() -> Div {
    div()
        .flex()
        .col()
        .w_full()
        .max_w(MODAL_WIDTH_COMPACT)
        .p(Space::X4)
}
