use crate::avatar::{Avatar, Presence, avatar};
use crate::tokens::{AVATAR_SIZE_PROFILE, Space};
use crate::typography::UiStyles;
use rouge_core::{
    AnyView, Apply, Div, ImageSource, Prop, Role, Styled, component, div, text, view,
};

#[component]
pub fn profile_card(
    #[prop(into)] name: String,
    #[prop(into)] identity: Option<String>,
    #[prop(reactive)] image: Option<Prop<ImageSource>>,
    #[prop(reactive)] presence: Option<Prop<Presence>>,
    #[prop(into)] role: Option<String>,
    #[prop(into)] detail: Option<String>,
    #[prop(default)] actions: Vec<AnyView>,
) -> Div {
    let face = avatar(name.clone())
        .avatar_size(AVATAR_SIZE_PROFILE)
        .ring(Role::Elevated)
        .when_some(identity, Avatar::identity)
        .when_some(image, Avatar::image)
        .when_some(presence, Avatar::presence);
    let actions = (!actions.is_empty()).then(|| {
        let cells = actions
            .into_iter()
            .map(|action| view! { <div flex col flex_1 min_w=0.0>{action}</div> });
        view! { <div flex gap=Space::X2>{..cells}</div> }
    });
    view! {
        <div flex col gap=Space::X3 w=PROFILE_WIDTH p=Space::X4>
            <div flex items_center gap=Space::X3>
                {face}
                <div flex col flex_1 min_w=0.0>
                    <text title primary>{name}</text>
                    {role.map(|role| view! { <text small muted>{role}</text> })}
                    {detail.map(|detail| view! { <text caption muted>{detail}</text> })}
                </div>
            </div>
            {actions}
        </div>
    }
}

const PROFILE_WIDTH: f32 = 280.0;
