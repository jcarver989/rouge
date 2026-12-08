use rouge::core::{Anchor, Placement, Role, Styled, View, anchor, div, dynamic, text, view};
use rouge::reactive::{Signal, signal};
use rouge::widgets::tokens::{CARD_WIDTH, Space};
use rouge::widgets::{
    AvatarSize, ButtonVariant, IconName, Material, UiStyles, avatar, button, hover_card,
    icon_button, muted_text, popover, tooltip,
};
use rouge_stories::{Controls, Stories};
use std::time::Duration;

const PLACEMENTS: [Placement; 4] = [
    Placement::Below,
    Placement::Above,
    Placement::Right,
    Placement::Left,
];
const MATERIALS: [Material; 3] = [Material::SeaGlass, Material::Foam, Material::Dew];
const PANEL_WIDTH: f32 = 240.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Overlays/Popover", popover_playground)
        .story("Overlays/Tooltip", tooltip_playground)
        .story("Overlays/Hover card", hover_card_playground)
}

fn popover_playground(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let placement = controls.choice("placement", PLACEMENTS, Placement::Below);
    let material = controls.choice("material", MATERIALS, Material::SeaGlass);
    dynamic(move || {
        let trigger = button("Details")
            .variant(ButtonVariant::Secondary)
            .test_id("open");
        popover(open, trigger, || {
            view! {
                <div flex col gap=Space::X1 p=Space::X3 w=PANEL_WIDTH>
                    <text label primary>"Soft Machinery"</text>
                    <div test_id="popover-body"><muted_text>"Ines Okafor. 11 tracks, 43 minutes."</muted_text></div>
                </div>
            }
        })
        .placement(placement.get())
        .material(material.get())
        .access_label("Album details")
    })
}

fn tooltip_playground(controls: Controls) -> impl View {
    let label = controls.text("label", "Copy link");
    let shortcut = controls.bool("shortcut", true);
    let delay = controls.number("delay", 0.5, 0.0..=2.0);
    dynamic(move || {
        let trigger = icon_button(IconName::Copy, "Copy link".to_owned()).test_id("hinted");
        let hint = tooltip(trigger, move || label.get())
            .delay(Duration::from_secs_f32(delay.get()))
            .content(move || {
                view! {
                    <div test_id="tooltip-body"><text small primary no_wrap>{move || label.get()}</text></div>
                }
            });
        if shortcut.get() {
            hint.shortcut("secondary-c")
        } else {
            hint
        }
    })
}

fn profile() -> impl View {
    view! {
        <div flex col gap=Space::X3 p=Space::X4 w=CARD_WIDTH test_id="profile-card">
            <div flex items_center gap=Space::X3>
                {avatar("Ines Okafor".to_owned()).avatar_size(AvatarSize::Large)}
                <div flex col>
                    <text label primary>"Ines Okafor"</text>
                    <text small secondary>"@ines"</text>
                </div>
            </div>
            <muted_text>"Producer in Lagos. Makes slow records about fast cities."</muted_text>
        </div>
    }
}

fn mention(spot: Anchor, hovered: Signal<bool>) -> impl View {
    view! {
        <div flex items_center gap=Space::X1>
            <text body primary>"Produced by"</text>
            <div test_id="mention" anchor=spot on_hover={move |inside| hovered.set(inside)}>
                <text body color=Role::Accent>"@ines"</text>
            </div>
        </div>
    }
}

fn hover_card_playground(controls: Controls) -> impl View {
    let pinned = controls.bool("open", true);
    let placement = controls.choice("placement", PLACEMENTS, Placement::Below);
    let material = controls.choice("material", MATERIALS, Material::SeaGlass);
    let (spot, hovered) = (anchor(), signal(false));
    let card = dynamic(move || {
        hover_card(
            move || pinned.get() || hovered.get(),
            move || spot.bounds(),
            profile,
        )
        .placement(placement.get())
        .material(material.get())
    });
    div().child(mention(spot, hovered)).child(card)
}
