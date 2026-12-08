use crate::fixtures::Length;
use rouge::core::access::Role as AccessRole;
use rouge::core::{FocusPolicy, Role, Styled, View, div, dynamic, pct, show, text, view};
use rouge::reactive::{Callback, Signal, signal};
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{
    ButtonVariant, CheckModel, ControlSize, Icon, IconName, Material, MaterialExt, ModalSize,
    NoticeTone, Segment, SelectionState, UiStyles, activate, backdrop, button, checkbox,
    count_badge, disclosure, empty_state, icon_button, list_row, modal, muted_text, notification,
    row_action, section_header, segment, segmented_control, unread_dot,
};
use rouge_stories::{Controls, Stories};

const VARIANTS: [ButtonVariant; 4] = [
    ButtonVariant::Primary,
    ButtonVariant::Secondary,
    ButtonVariant::Ghost,
    ButtonVariant::Destructive,
];
const SIZES: [ControlSize; 3] = [ControlSize::Small, ControlSize::Medium, ControlSize::Large];
const TONES: [NoticeTone; 5] = [
    NoticeTone::Neutral,
    NoticeTone::Info,
    NoticeTone::Positive,
    NoticeTone::Warning,
    NoticeTone::Error,
];
const ICONS: [IconName; 6] = [
    IconName::Pin,
    IconName::Copy,
    IconName::Heart,
    IconName::Trash,
    IconName::Settings,
    IconName::Ellipsis,
];
const LAYOUTS: [(&str, IconName, &str); 3] = [
    ("List", IconName::List, "12"),
    ("Columns", IconName::Columns2, "3"),
    ("Rows", IconName::Rows2, "8"),
];
const WIDTH: f32 = 320.0;
const PANEL_WIDTH: f32 = 256.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Look {
    Plain,
    Primary,
    Secondary,
    Ghost,
    Destructive,
}

impl Look {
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

#[derive(Debug, Clone, Copy, PartialEq)]
enum Content {
    Text,
    Icons,
    Both,
}

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Actions/Button", button_playground)
        .states(["variant", "size", "disabled", "loading"])
        .story("Actions/Icon button", icon_button_playground)
        .states(["look", "size", "selected"])
        .story("Actions/Activate", activate_playground)
        .states(["focus"])
        .story("Inputs/Checkbox", checkbox_playground)
        .states(["checked", "disabled"])
        .story("Inputs/Segmented control", segmented_playground)
        .states(["content", "detail", "badge"])
        .story("Feedback/Notification", notification_playground)
        .states(["message", "tone", "titled"])
        .story("Feedback/Empty state", empty_state_playground)
        .states(["action"])
        .story("Overlays/Modal", modal_playground)
        .story("Overlays/Backdrop", backdrop_playground)
        .story("Layout/Disclosure", disclosure_playground)
        .states(["expanded"])
        .story("Layout/Section header", section_playground)
        .states(["expanded", "detail", "icon", "badge"])
        .story("Collections/List row", list_row_playground)
        .states(["title", "selection", "detail"])
        .story("Content/Muted text", muted_text_playground)
}

fn button_playground(controls: Controls) -> impl View {
    let label = controls.text("label", "Save");
    let variant = controls.choice("variant", VARIANTS, ButtonVariant::Primary);
    let size = controls.choice("size", SIZES, ControlSize::Medium);
    let icon = controls.bool("icon", false);
    let disabled = controls.bool("disabled", false);
    let loading = controls.bool("loading", false);
    let selected = controls.bool("selected", false);
    let ripple = controls.bool("ripple", false);
    let click = controls.action("click");
    dynamic(move || {
        let button = button(label)
            .variant(variant.get())
            .control_size(size.get())
            .disabled(disabled)
            .loading(loading)
            .selected(selected)
            .tooltip("Save the mix")
            .test_id("save")
            .on_click(click);
        let button = if icon.get() {
            button.icon(IconName::Download)
        } else {
            button
        };
        if ripple.get() {
            button.ripple()
        } else {
            button
        }
    })
}

fn icon_button_playground(controls: Controls) -> impl View {
    let icon = controls.choice("icon", ICONS, IconName::Pin);
    let label = controls.text("label", "Pin");
    let look = controls.choice(
        "look",
        [
            Look::Plain,
            Look::Primary,
            Look::Secondary,
            Look::Ghost,
            Look::Destructive,
        ],
        Look::Plain,
    );
    let size = controls.choice("size", SIZES, ControlSize::Small);
    let disabled = controls.bool("disabled", false);
    let selected = controls.bool("selected", false);
    let click = controls.action("click");
    dynamic(move || {
        let button = icon_button(icon.get(), label.get())
            .control_size(size.get())
            .disabled(disabled)
            .selected(selected)
            .shortcut("cmd-p")
            .test_id("icon-button")
            .on_click(click);
        match look.get().variant() {
            Some(variant) => button.variant(variant),
            None => button,
        }
    })
}

fn activate_playground(controls: Controls) -> impl View {
    let focus = controls.choice(
        "focus",
        [FocusPolicy::Tab, FocusPolicy::Roving, FocusPolicy::None],
        FocusPolicy::Tab,
    );
    let open = controls.action("open");
    let count = signal(0);
    let shown = move || match count.get() {
        1 => "Opened 1 time".to_owned(),
        count => format!("Opened {count} times"),
    };
    let card = dynamic(move || {
        let card = view! {
            <div flex items_center gap=Space::X3 w=WIDTH p=Space::X4 rounded=Radius::Control
                 material=Material::Foam border=1.0 border_color=Role::Border test_id="card">
                {Icon::new(IconName::AudioLines, Role::Accent)}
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
    view! {
        <div flex col items_center gap=Space::X3>
            {card}
            <text small secondary test_id="card-status">{shown}</text>
        </div>
    }
}

fn checkbox_playground(controls: Controls) -> impl View {
    let checked = controls.bool("checked", false);
    let disabled = controls.bool("disabled", false);
    let label = controls.text("label", "Accept the terms");
    let check = checkbox(checked)
        .disabled(disabled)
        .access_label(move || label.get())
        .test_id("checkbox");
    view! {
        <div flex items_center gap=Space::X2>
            {check}
            <text body primary>{move || label.get()}</text>
        </div>
    }
}

fn layout_segment(
    selected: Signal<usize>,
    index: usize,
    content: Content,
    change: Callback,
) -> Segment {
    let (label, icon, _) = LAYOUTS[index];
    let segment = segment(label.to_owned())
        .selected(move || selected.get() == index)
        .on_click(move || {
            selected.set(index);
            change.call();
        })
        .test_id(format!("layout-{index}"));
    match content {
        Content::Text => segment,
        Content::Icons => segment.icon(icon),
        Content::Both => segment.icon(icon).labelled(),
    }
}

fn segmented_playground(controls: Controls) -> impl View {
    let chosen = controls.choice("selected", LAYOUTS.map(|(label, ..)| label), "List");
    let content = controls.choice(
        "content",
        [Content::Text, Content::Icons, Content::Both],
        Content::Text,
    );
    let detail = controls.bool("detail", false);
    let badge = controls.bool("badge", false);
    let disabled = controls.bool("disable rows", false);
    let change = controls.action("change");
    dynamic(move || {
        let index = LAYOUTS
            .iter()
            .position(|(label, ..)| *label == chosen.get())
            .unwrap_or_default();
        let selected = signal(index);
        let segments = (0..LAYOUTS.len()).map(|index| {
            let segment = layout_segment(selected, index, content.get(), change);
            let segment = if detail.get() {
                segment.detail(LAYOUTS[index].2)
            } else {
                segment
            };
            let segment = if badge.get() && index == 1 {
                segment.badge(unread_dot())
            } else {
                segment
            };
            if index == 2 {
                segment.disabled(disabled)
            } else {
                segment
            }
        });
        segmented_control().test_id("layout").children(segments)
    })
}

fn notification_playground(controls: Controls) -> impl View {
    let message = controls.choice("message", Length::ALL, Length::Short);
    let titled = controls.bool("titled", true);
    let action = controls.bool("action", false);
    let tone = controls.choice("tone", TONES, NoticeTone::Positive);
    let undo = controls.action("undo");
    dynamic(move || {
        let title = titled.get().then(|| "Saved".to_owned());
        let notice = notification(
            message.get().of("Your changes are saved."),
            tone.get(),
            title,
        )
        .w(WIDTH);
        if action.get() {
            notice.child(
                button("Undo")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_click(undo),
            )
        } else {
            notice
        }
    })
}

fn empty_state_playground(controls: Controls) -> impl View {
    let icon = controls.choice(
        "icon",
        [
            IconName::AudioLines,
            IconName::Folder,
            IconName::Search,
            IconName::MessageCircle,
        ],
        IconName::AudioLines,
    );
    let title = controls.text("title", "No albums yet");
    let detail = controls.text("detail", "Albums you add show up here.");
    let action = controls.bool("action", true);
    let browse = controls.action("browse");
    dynamic(move || {
        let state = empty_state(icon.get(), title.get(), detail.get()).max_w(WIDTH);
        if action.get() {
            state.child(
                div().pt(Space::X2).child(
                    button("Browse library")
                        .variant(ButtonVariant::Secondary)
                        .on_click(browse),
                ),
            )
        } else {
            state
        }
    })
}

fn modal_playground(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let title = controls.text("title", "Remove 3 albums from your library?");
    let hint = controls.text("hint", "Downloads are deleted from this device.");
    let size = controls.choice(
        "size",
        [ModalSize::Compact, ModalSize::Medium, ModalSize::Wide],
        ModalSize::Compact,
    );
    let top = controls.bool("align top", false);
    let (keep, remove) = (controls.action("keep"), controls.action("remove"));
    let dialog = move || {
        let close = move |action: Callback| {
            move || {
                action.call();
                open.set(false);
            }
        };
        dynamic(move || {
            let buttons = view! {
                <div flex flex_wrap justify_end gap=Space::X2 pt=Space::X2>
                    <button label="Keep albums" variant=ButtonVariant::Secondary on_click={close(keep)}/>
                    <button label="Remove albums" variant=ButtonVariant::Destructive on_click={close(remove)}/>
                </div>
            };
            let modal = modal(title.get())
                .hint(hint.get())
                .modal_size(size.get())
                .test_id("dialog")
                .on_dismiss(move || open.set(false))
                .child(buttons);
            if top.get() { modal.align_top() } else { modal }
        })
    };
    view! {
        <div flex col items_center gap=Space::X3>
            <button label="Remove 3 albums" test_id="open" variant=ButtonVariant::Secondary
                 on_click={move || open.set(true)}/>
            <show when={move || open.get()} children=dialog/>
        </div>
    }
}

fn backdrop_panel(id: &'static str, close: impl Fn() + 'static) -> impl View {
    view! {
        <div test_id=id role=AccessRole::Dialog access_label="Filters" flex col gap=Space::X3 p=Space::X4
             w=PANEL_WIDTH max_w=pct(100.0) material=Material::SeaGlass>
            <text title primary>"Filters"</text>
            <muted_text>"A backdrop holds any panel: it supplies the scrim, focus and dismissal."</muted_text>
            <div flex justify_end>
                <button label="Done" variant=ButtonVariant::Primary on_click=close/>
            </div>
        </div>
    }
}

fn backdrop_playground(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let top = controls.bool("align top", false);
    let dismiss = controls.action("dismiss");
    let layer = move || {
        dynamic(move || {
            let layer = backdrop()
                .test_id("backdrop")
                .on_dismiss(move || {
                    open.set(false);
                    dismiss.call();
                })
                .child(backdrop_panel("panel", move || open.set(false)));
            if top.get() { layer.align_top() } else { layer }
        })
    };
    view! {
        <div flex col items_center>
            <button label="Show filters" test_id="open" variant=ButtonVariant::Secondary
                 on_click={move || open.set(true)}/>
            <show when={move || open.get()} children=layer/>
        </div>
    }
}

fn disclosure_playground(controls: Controls) -> impl View {
    let expanded = controls.bool("expanded", true);
    let label = controls.text("label", "Advanced settings");
    let body = controls.bool("body", true);
    dynamic(move || {
        let fold = disclosure(expanded)
            .on_toggle(move || expanded.toggle())
            .test_id("fold")
            .child(text(label).body().primary());
        let fold = if body.get() {
            fold.body(|| {
                view! {
                    <div pb=Space::X2>
                        <muted_text>"Bitrate, crossfade and normalization live here."</muted_text>
                    </div>
                }
            })
        } else {
            fold
        };
        div().w(WIDTH).child(fold)
    })
}

fn section_playground(controls: Controls) -> impl View {
    let title = controls.text("title", "Soft Machinery");
    let expanded = controls.bool("expanded", true);
    let detail = controls.bool("detail", true);
    let icon = controls.bool("icon", true);
    let badge = controls.bool("badge", false);
    let action = controls.bool("action", true);
    let always = controls.bool("action always visible", true);
    let add = controls.action("add");
    dynamic(move || {
        let header = section_header(title.get())
            .expanded(expanded)
            .on_toggle(move || expanded.toggle())
            .test_id("section");
        let header = if detail.get() {
            header.detail("11 tracks")
        } else {
            header
        };
        let header = if icon.get() {
            header.icon(IconName::Folder)
        } else {
            header
        };
        let header = if badge.get() {
            header.badge(count_badge(3usize))
        } else {
            header
        };
        let header = if action.get() {
            header.action(icon_button(IconName::Plus, "Add a track".to_owned()).on_click(add))
        } else {
            header
        };
        let header = if always.get() {
            header.actions_always_visible()
        } else {
            header
        };
        header.w(WIDTH)
    })
}

fn list_row_playground(controls: Controls) -> impl View {
    let title = controls.choice("title", Length::ALL, Length::Short);
    let detail = controls.bool("detail", true);
    let leading = controls.bool("leading", true);
    let trailing = controls.bool("trailing", true);
    let chevron = controls.bool("chevron", false);
    let actions = controls.bool("actions", false);
    let depth = controls.number("depth", 0.0, 0.0..=3.0);
    let selection = controls.choice(
        "selection",
        [
            SelectionState::None,
            SelectionState::Selected,
            SelectionState::Focused,
            SelectionState::Disabled,
        ],
        SelectionState::None,
    );
    let (open, archive, delete) = (
        controls.action("open"),
        controls.action("archive"),
        controls.action("delete"),
    );
    dynamic(move || {
        let row = list_row()
            .selection(move || selection.get())
            .depth(depth.get().round() as usize)
            .role(AccessRole::ListItem)
            .access_label(title.get().of("Glasswork"))
            .test_id("row")
            .on_click(open)
            .child(text(title.get().of("Glasswork")).body().truncate());
        let row = if detail.get() {
            row.detail("4:12 · Soft Machinery")
        } else {
            row
        };
        let row = if leading.get() {
            row.leading(Icon::new(IconName::AudioLines, Role::TextSecondary))
        } else {
            row
        };
        let row = if trailing.get() {
            row.trailing(muted_text("4:12".to_owned()))
        } else {
            row
        };
        let row = if chevron.get() { row.chevron() } else { row };
        let row = if actions.get() {
            row.action(row_action("Archive", archive).icon(IconName::Archive))
                .action(
                    row_action("Delete", delete)
                        .icon(IconName::Trash)
                        .destructive(),
                )
        } else {
            row
        };
        div().w(WIDTH).child(row)
    })
}

fn muted_text_playground(controls: Controls) -> impl View {
    let note = controls.text("text", "Last synced 4 minutes ago");
    dynamic(move || {
        view! {
            <div flex col gap=Space::X1 max_w=WIDTH>
                <text body primary>"Library"</text>
                <muted_text>{note.get()}</muted_text>
            </div>
        }
    })
}
