use rouge::core::{Role, Styled, View, div, dynamic, show, text, view};
use rouge::reactive::{Signal, signal};
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{
    ButtonVariant, IconName, Slotted, UiStyles, action_bar, button, checkbox, row_action,
};
use rouge_stories::{Controls, Stories};

const FILES: [&str; 4] = [
    "Glasswork.wav",
    "Harmattan.wav",
    "Low Tide.wav",
    "Soft Machinery.wav",
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Contents {
    Actions,
    Buttons,
    Both,
}

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Actions/Action bar", playground)
        .states(["contents", "destructive delete"])
}

fn playground(controls: Controls) -> impl View {
    let contents = controls.choice(
        "contents",
        [Contents::Actions, Contents::Buttons, Contents::Both],
        Contents::Both,
    );
    let destructive = controls.bool("destructive delete", true);
    let (archive, delete, save) = (
        controls.action("archive"),
        controls.action("delete"),
        controls.action("save"),
    );
    let bar = dynamic(move || {
        let bar = action_bar().test_id("bar");
        let bar = if contents.get() == Contents::Buttons {
            bar
        } else {
            let remove = row_action("Delete", delete).icon(IconName::Trash);
            let remove = if destructive.get() {
                remove.destructive()
            } else {
                remove
            };
            bar.action(row_action("Archive", archive).icon(IconName::Archive))
                .action(remove)
        };
        if contents.get() == Contents::Actions {
            bar
        } else {
            bar.child(
                button("Save")
                    .variant(ButtonVariant::Primary)
                    .on_click(save),
            )
        }
    });
    screen(text("4 files").small().secondary(), bar, signal(true))
}

fn screen(header: impl View, bar: impl View, selecting: Signal<bool>) -> impl View {
    let rows = FILES.map(|name| {
        view! {
            <div flex items_center gap=Space::X3 px=Space::X4 py=Space::X3 border_b=1.0 border_color=Role::BorderSubtle>
                <show when={move || selecting.get()} children={move || checkbox(signal(true)).access_label(name)}/>
                <text body primary truncate>{name}</text>
            </div>
        }
    });
    view! {
        <div relative flex col size_full max_w=480.0 bg=Role::Surface rounded=Radius::Control overflow_hidden>
            <div flex items_center justify_between px=Space::X4 py=Space::X3 border_b=1.0 border_color=Role::Border>
                <text heading primary>"Mixes"</text>
                {header}
            </div>
            <div flex col flex_1 min_h=0.0>{..rows}</div>
            {bar}
        </div>
    }
}
