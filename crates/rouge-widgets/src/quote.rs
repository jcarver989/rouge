use crate::avatar::Avatar;
use crate::components::{IconButton, activate, icon_button};
use crate::icon::IconName;
use crate::tokens::{AVATAR_SIZE_SMALL, HAIRLINE, Radius, Space};
use crate::typography::UiStyles;
use crate::util::{TestId, focus_ring};
use rouge_core::access;
use rouge_core::{
    Apply, Color, Cursor, Div, Fit, FocusPolicy, ImageSource, Prop, Role, Styled, component, div,
    image, text, view,
};
use rouge_reactive::Callback;

#[component]
pub fn quote(
    #[prop(into)] excerpt: String,
    avatar: Option<Avatar>,
    #[prop(into, default)] on_click: Callback,
    #[prop(into, default)] on_dismiss: Callback,
    #[prop(into)] test_id: Option<String>,
) -> Div {
    let dismiss = on_dismiss.is_set().then(|| {
        icon_button(IconName::X, "Remove quote".to_owned())
            .on_click(on_dismiss)
            .when_some(test_id.part("dismiss"), IconButton::test_id)
    });
    let root = view! {
        <div flex items_center gap=Space::X2 min_w=0.0 px=Space::X2 py=Space::X1 rounded=Radius::Inner
             bg=Role::SurfaceHover border=1.0 border_color=Color::TRANSPARENT
             when:cursor=(on_click.is_set(), Cursor::Pointer) role=access::Role::Button
             access_label={format!("Quote: {excerpt}")} test_id?=test_id>
            <div flex_none self_stretch w=2.0 rounded=Radius::Inner bg=Role::Border/>
            {avatar.map(|avatar| avatar.avatar_size(AVATAR_SIZE_SMALL))}
            <div flex_1 min_w=0.0 overflow_hidden>
                <text small secondary no_wrap>{excerpt}</text>
            </div>
            {dismiss}
        </div>
    };
    activate(focus_ring(root), on_click, FocusPolicy::Tab)
}

#[component]
pub fn link_preview(
    #[prop(into)] site: String,
    #[prop(into)] title: String,
    #[prop(into)] summary: Option<String>,
    #[prop(reactive)] picture: Option<Prop<ImageSource>>,
    #[prop(into, default)] on_click: Callback,
    #[prop(into)] test_id: Option<String>,
) -> Div {
    let picture = picture.map(|source| {
        view! {
            <div flex_none size=PREVIEW_IMAGE rounded=Radius::Inner overflow_hidden border=HAIRLINE
                 border_color=Role::Border test_id?={test_id.part("image")}>
                <image source=source fit=Fit::Cover size_full/>
            </div>
        }
    });
    let root = view! {
        <div flex gap=Space::X3 mt=Space::X1 pl=Space::X3 border_l=2.0 border_color=Role::Border
             max_w=PREVIEW_WIDTH when:cursor=(on_click.is_set(), Cursor::Pointer)
             role=access::Role::Link access_label={title.clone()} test_id?=test_id>
            <div flex col flex_1 min_w=0.0>
                <text caption muted no_wrap>{site}</text>
                <div overflow_hidden><text body_strong accent no_wrap>{title}</text></div>
                {summary.map(|summary| view! { <text small secondary>{summary}</text> })}
            </div>
            {picture}
        </div>
    };
    activate(root, on_click, FocusPolicy::Tab)
}

const PREVIEW_WIDTH: f32 = 480.0;
const PREVIEW_IMAGE: f32 = 64.0;
