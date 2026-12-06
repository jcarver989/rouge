use rouge::core::{Role, Styled, View, div, dynamic, text, view};
use rouge::reactive::signal;
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{IconName, UiStyles, fab};
use rouge_stories::{Controls, Stories};

const ICONS: [IconName; 4] = [
    IconName::Pencil,
    IconName::Plus,
    IconName::SquarePen,
    IconName::MessageCircle,
];
const THREADS: [(&str, &str); 4] = [
    ("Ines Okafor", "The mixes are ready for review."),
    ("Release team", "Friday still works for everyone."),
    ("Theo", "Sent the artwork over."),
    ("Mara Lind", "Can we move the call?"),
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Actions/FAB", playground).states(["icon"])
}

fn playground(controls: Controls) -> impl View {
    let icon = controls.choice("icon", ICONS, IconName::Pencil);
    let label = controls.text("label", "Compose");
    let click = controls.action("click");
    let count = signal(0);
    let button = dynamic(move || {
        fab(icon.get(), label.get())
            .test_id("compose")
            .on_click(move || {
                count.update(|count| *count += 1);
                click.call();
            })
    });
    let shown = move || match count.get() {
        1 => "Composed 1 time".to_owned(),
        count => format!("Composed {count} times"),
    };
    screen(
        view! { <text small secondary test_id="composed">{shown}</text> },
        button,
    )
}

fn screen(status: impl View, button: impl View) -> impl View {
    let rows = THREADS.map(|(name, preview)| {
        view! {
            <div flex col gap=Space::X1 px=Space::X4 py=Space::X3 border_b=1.0 border_color=Role::BorderSubtle>
                <text label primary>{name}</text>
                <text small secondary truncate>{preview}</text>
            </div>
        }
    });
    view! {
        <div relative flex col size_full max_w=480.0 bg=Role::Surface rounded=Radius::Control overflow_hidden>
            <div flex items_center justify_between px=Space::X4 py=Space::X3 border_b=1.0 border_color=Role::Border>
                <text heading primary>"Inbox"</text>
                {status}
            </div>
            {..rows}
            {button}
        </div>
    }
}
