use crate::fixtures::{THREADS, TRACKS};
use crate::support::{phone_screen, with_status};
use rouge::core::access::Role as AccessRole;
use rouge::core::{Apply, FocusPolicy, Role, Styled, View, div, dynamic, text, view};
use rouge::reactive::signal;
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{
    ButtonVariant, ControlSize, Icon, IconButton, IconName, Material, MaterialExt, RowAction,
    Slotted, UiStyles, action_bar, activate, button, checkbox, fab, icon_button, muted_text,
    row_action,
};
use rouge_stories::{Controls, Stories};

const WIDTH: f32 = 320.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Actions/Action bar", action_bar_playground)
        .states(["contents", "destructive delete"])
        .story("Actions/Button", button_playground)
        .states(["variant", "size", "disabled", "loading"])
        .story("Actions/Icon button", icon_button_playground)
        .states(["look", "size", "selected"])
        .story("Actions/Activate", activate_playground)
        .states(["focus"])
        .story("Actions/FAB", fab_playground)
        .states(["icon"])
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Contents {
    Actions,
    Buttons,
    Both,
}

fn action_bar_playground(controls: Controls) -> impl View {
    let contents = controls.choice(
        "contents",
        [Contents::Actions, Contents::Buttons, Contents::Both],
        Contents::Both,
    );
    let destructive = controls.bool("destructive delete", true);
    let archive = controls.action("archive");
    let delete = controls.action("delete");
    let save = controls.action("save");
    let bar = dynamic(move || {
        let remove = row_action("Delete", delete)
            .icon(IconName::Trash)
            .when(destructive.get(), RowAction::destructive);
        action_bar()
            .test_id("bar")
            .when(contents.get() != Contents::Buttons, |bar| {
                bar.action(row_action("Archive", archive).icon(IconName::Archive))
                    .action(remove)
            })
            .when(contents.get() != Contents::Actions, |bar| {
                bar.child(
                    button("Save")
                        .variant(ButtonVariant::Primary)
                        .on_click(save),
                )
            })
    });
    let rows = TRACKS[..4].iter().map(|track| {
        let name = format!("{}.wav", track.title);
        view! {
            <div flex items_center gap=Space::X3 px=Space::X4 py=Space::X3 border_b=1.0 border_color=Role::BorderSubtle>
                {checkbox(signal(true)).access_label(name.clone())}
                <text body primary truncate>{name}</text>
            </div>
        }
    });
    phone_screen(
        "Mixes",
        text("4 files").small().secondary(),
        view! { <div flex col flex_1 min_h=0.0>{..rows}</div> },
        bar,
    )
}

fn button_playground(controls: Controls) -> impl View {
    let label = controls.text("label", "Save");
    let variant = controls.choice("variant", ButtonVariant::ALL, ButtonVariant::Primary);
    let size = controls.choice("size", ControlSize::ALL, ControlSize::Medium);
    let icon = controls.bool("icon", false);
    let disabled = controls.bool("disabled", false);
    let loading = controls.bool("loading", false);
    let selected = controls.bool("selected", false);
    let ripple = controls.bool("ripple", true);
    let click = controls.action("click");
    dynamic(move || {
        button(label)
            .variant(variant.get())
            .control_size(size.get())
            .disabled(disabled)
            .loading(loading)
            .selected(selected)
            .tooltip("Save the mix")
            .test_id("save")
            .on_click(click)
            .when(icon.get(), |button| button.icon(IconName::Download))
            .ripple(ripple.get())
    })
}

const ICONS: [IconName; 6] = [
    IconName::Pin,
    IconName::Copy,
    IconName::Heart,
    IconName::Trash,
    IconName::Settings,
    IconName::Ellipsis,
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Look {
    Plain,
    Primary,
    Secondary,
    Ghost,
    Destructive,
}

impl Look {
    const ALL: [Look; 5] = [
        Look::Plain,
        Look::Primary,
        Look::Secondary,
        Look::Ghost,
        Look::Destructive,
    ];

    fn variant(self) -> Option<ButtonVariant> {
        match self {
            Look::Plain => None,
            Look::Primary => Some(ButtonVariant::Primary),
            Look::Secondary => Some(ButtonVariant::Secondary),
            Look::Ghost => Some(ButtonVariant::Ghost),
            Look::Destructive => Some(ButtonVariant::Destructive),
        }
    }
}

fn icon_button_playground(controls: Controls) -> impl View {
    let icon = controls.choice("icon", ICONS, IconName::Pin);
    let label = controls.text("label", "Pin");
    let look = controls.choice("look", Look::ALL, Look::Plain);
    let size = controls.choice("size", ControlSize::ALL, ControlSize::Small);
    let disabled = controls.bool("disabled", false);
    let selected = controls.bool("selected", false);
    let click = controls.action("click");
    dynamic(move || {
        icon_button(icon.get(), label.get())
            .control_size(size.get())
            .disabled(disabled)
            .selected(selected)
            .shortcut("cmd-p")
            .test_id("icon-button")
            .on_click(click)
            .when_some(look.get().variant(), IconButton::variant)
    })
}

fn activate_playground(controls: Controls) -> impl View {
    let focus = controls.choice("focus", FocusPolicy::ALL, FocusPolicy::Tab);
    let open = controls.action("open");
    let count = signal(0);
    let card = dynamic(move || {
        let card = view! {
            <div flex items_center gap=Space::X3 w=WIDTH p=Space::X4 rounded=Radius::Control
                 material=Material::Foam border=1.0 border_color=Role::Border test_id="card">
                {Icon::new(IconName::AudioLines, Role::AccentInk)}
                <div flex col flex_1 min_w=0.0>
                    <text label primary>"Late night"</text>
                    <muted_text>"12 albums"</muted_text>
                </div>
                {Icon::new(IconName::ChevronRight, Role::TextMuted)}
            </div>
        }
        .hover(|style| style.bg(Role::SurfaceHover))
        .role(AccessRole::Button)
        .access_label("Late night");
        activate(
            card,
            (move || {
                count.update(|count| *count += 1);
                open.call();
            })
            .into(),
            focus.get(),
        )
    });
    with_status(card, "card-status", move || times("Opened", count.get()))
}

const FAB_ICONS: [IconName; 4] = [
    IconName::Pencil,
    IconName::Plus,
    IconName::SquarePen,
    IconName::MessageCircle,
];

fn fab_playground(controls: Controls) -> impl View {
    let icon = controls.choice("icon", FAB_ICONS, IconName::Pencil);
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
    let rows = THREADS.map(|(name, preview)| {
        view! {
            <div flex col gap=Space::X1 px=Space::X4 py=Space::X3 border_b=1.0 border_color=Role::BorderSubtle>
                <text label primary>{name}</text>
                <text small secondary truncate>{preview}</text>
            </div>
        }
    });
    phone_screen(
        "Inbox",
        text(move || times("Composed", count.get()))
            .small()
            .secondary()
            .test_id("composed"),
        Vec::from(rows),
        button,
    )
}

fn times(verb: &str, count: i32) -> String {
    match count {
        1 => format!("{verb} 1 time"),
        count => format!("{verb} {count} times"),
    }
}
