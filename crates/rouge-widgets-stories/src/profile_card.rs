use crate::fixtures::portrait;
use rouge::core::{AnyView, Div, Styled, View, dynamic, view};
use rouge::reactive::Callback;
use rouge::widgets::{ButtonVariant, Material, MaterialExt, Presence, button, profile_card};
use rouge_stories::{Controls, Stories};

const PRESENCES: [Presence; 4] = [
    Presence::Offline,
    Presence::Active,
    Presence::Away,
    Presence::DoNotDisturb,
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Collections/Profile card", playground)
        .states(["status", "image"])
}

fn playground(controls: Controls) -> impl View {
    let name = controls.text("name", "Priya Nair");
    let role = controls.text("role", "Design engineer");
    let detail = controls.text("detail", "14:20 local time");
    let shows_presence = controls.bool("presence", true);
    let presence = controls.choice("status", PRESENCES, Presence::Active);
    let image = controls.bool("image", false);
    let actions = controls.bool("actions", true);
    let message = controls.action("message");
    let call = controls.action("huddle");
    dynamic(move || {
        let (name, role, detail) = (name.get(), role.get(), detail.get());
        let identity = Some(name.to_lowercase());
        let role = Some(role).filter(|role| !role.is_empty());
        let detail = Some(detail).filter(|detail| !detail.is_empty());
        let picture = portrait(0).filter(|_| image.get());
        let status = shows_presence.get().then(|| presence.get());
        let actions = if actions.get() {
            buttons(message, call)
        } else {
            Vec::new()
        };
        surface(view! {
            <profile_card name identity?=identity image?=picture presence?=status role?=role detail?=detail
                 actions test_id="card"/>
        })
    })
}

fn buttons(message: Callback, call: Callback) -> Vec<AnyView> {
    vec![
        button("Message")
            .variant(ButtonVariant::Primary)
            .on_click(message)
            .into_any(),
        button("Huddle")
            .variant(ButtonVariant::Secondary)
            .on_click(call)
            .into_any(),
    ]
}

fn surface(card: Div) -> Div {
    card.material(Material::Surface)
}
