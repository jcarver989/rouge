use crate::avatar::{Avatar, avatar, identity_color};
use crate::chip::{Chip, chip};
use crate::components::{ControlSize, IconButton, RowAction, button, icon_button};
use crate::icon::IconName;
use crate::material::{Material, MaterialExt};
use crate::popover::Hint;
use crate::progress::separator;
use crate::tokens::{AVATAR_SIZE_LARGE, ICON_BUTTON_SIZE, ROW_HEIGHT, Radius, Space, TINT_ALPHA};
use crate::typography::UiStyles;
use crate::util::{TestId, focus_ring, is_touch, prop_or};
use rouge_core::access;
use rouge_core::{
    AnyView, Apply, Color, Div, FocusPolicy, ImageSource, Prop, Role, Styled, Text, Theme, View,
    component, div, dynamic, text, view,
};
use rouge_reactive::{Callback, signal};
use rouge_theme::ButtonVariant;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MessageMark {
    #[default]
    None,
    Highlighted,
    Mention,
    Selected,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Delivery {
    #[default]
    Sent,
    Sending,
    Failed(String),
}

#[component]
pub fn message_row(
    #[prop(into)] author: String,
    #[prop(into)] time: String,
    #[prop(into)] identity: Option<String>,
    #[prop(reactive)] image: Option<Prop<ImageSource>>,
    #[prop(default)] grouped: bool,
    #[prop(default)] compact: bool,
    #[prop(default)] edited: bool,
    #[prop(reactive)] mark: Option<Prop<MessageMark>>,
    #[prop(reactive)] delivery: Option<Prop<Delivery>>,
    reactions: Option<AnyView>,
    thread: Option<AnyView>,
    actions: Option<AnyView>,
    #[prop(into, default)] on_retry: Callback,
    #[prop(into, default)] on_dismiss: Callback,
    #[prop(into)] test_id: Option<String>,
    children: impl View,
) -> Div {
    let theme = Theme::current();
    let hovered = signal(false);
    let mark = prop_or(mark, MessageMark::None);
    let delivery = prop_or(delivery, Delivery::Sent);
    let side = if compact {
        ROW_HEIGHT
    } else {
        AVATAR_SIZE_LARGE
    };
    let shown_on_hover = move || if hovered.get() { 1.0 } else { 0.0 };
    let status = dynamic(move || (delivery.get() == Delivery::Sending).then(|| note("Sending…")));
    let edited = edited.then(|| note("(edited)"));
    let (gutter, header, trailer) = if grouped {
        let gutter = view! {
            <div flex_none w=side flex justify_end opacity=shown_on_hover>{note(time.clone())}</div>
        };
        let trailer = view! { <div flex items_center gap=Space::X2>{status}{edited}</div> };
        (gutter, None, Some(trailer))
    } else {
        let ink = match &identity {
            Some(id) => identity_color(id),
            None => theme.color(Role::Text),
        };
        let face = avatar(author.clone())
            .avatar_size(side)
            .when_some(identity, Avatar::identity)
            .when_some(image, Avatar::image);
        let header = view! {
            <div flex items_center gap=Space::X2 min_w=0.0>
                <text body_strong no_wrap color={move || ink.get()}>{author.clone()}</text>
                {note(time.clone())}
                {status}
                {edited}
            </div>
        };
        let gutter = view! { <div flex_none w=side pt=2.0>{face}</div> };
        (gutter, Some(header), None)
    };
    let (retry_id, dismiss_id) = (test_id.part("retry"), test_id.part("dismiss"));
    let failure = dynamic(move || match delivery.get() {
        Delivery::Failed(error) => Some(view! {
            <div flex flex_wrap items_center gap=Space::X2>
                <text caption color=Role::Destructive>{format!("Failed: {error}")}</text>
                <button label="Retry" variant=ButtonVariant::Ghost control_size=ControlSize::Small
                     on_click=on_retry test_id?={retry_id.clone()}/>
                <button label="Dismiss" variant=ButtonVariant::Ghost control_size=ControlSize::Small
                     on_click=on_dismiss test_id?={dismiss_id.clone()}/>
            </div>
        }),
        Delivery::Sent | Delivery::Sending => None,
    });
    let below = |slot: Option<AnyView>| slot.map(|slot| view! { <div pt=Space::X1>{slot}</div> });
    let fill = move || match mark.get() {
        MessageMark::Highlighted | MessageMark::Selected => {
            theme.get().accent.with_alpha(TINT_ALPHA)
        }
        MessageMark::Mention => theme.get().warning.with_alpha(MENTION_ALPHA),
        MessageMark::None if hovered.get() => theme.get().surface_hover,
        MessageMark::None => Color::TRANSPARENT,
    };
    let edge = dynamic(move || {
        let ink = match mark.get() {
            MessageMark::Mention => Role::Warning,
            MessageMark::Selected => Role::Accent,
            MessageMark::None | MessageMark::Highlighted => return None,
        };
        Some(view! {
            <div absolute left=0.0 top=Space::X1 bottom=Space::X1 w=MARK_BAR_WIDTH rounded=Radius::Inner
                 bg=ink pass_through/>
        })
    });
    let actions = actions.filter(|_| !is_touch()).map(|actions| {
        view! { <div absolute top=-ACTIONS_LIFT right=Space::X2 opacity=shown_on_hover>{actions}</div> }
    });
    let gap = if compact { Space::X2 } else { Space::X3 };
    view! {
        <div relative flex items_start gap=gap px=Space::X2 py=Space::X1 rounded=Radius::Control bg=fill
             opacity={move || if delivery.get() == Delivery::Sent { 1.0 } else { PENDING_OPACITY }}
             on_hover={move |inside| { hovered.set_if_changed(inside); }}
             role=access::Role::Group access_label={format!("{author}, {time}")} test_id?=test_id>
            {gutter}
            <div flex col flex_1 min_w=0.0 selectable>
                {header}
                <div text_color=Role::Text>{children}</div>
                {trailer}
                {failure}
                {below(reactions)}
                {below(thread)}
            </div>
            {edge}
            {actions}
        </div>
    }
}

fn note(label: impl Into<String>) -> Text {
    text(label.into()).caption().muted().no_wrap()
}

#[component]
pub fn message_actions(
    actions: impl IntoIterator<Item = RowAction>,
    #[prop(default)] quick: Vec<String>,
    #[prop(into, default)] on_react: Callback<(String,)>,
) -> Div {
    let rule = (!quick.is_empty()).then(|| {
        view! { <div flex items_center h=ICON_BUTTON_SIZE px=Space::X1>{separator().vertical().h(16.0)}</div> }
    });
    let quick = quick.into_iter().map(|emoji| {
        let picked = emoji.clone();
        let cell = view! {
            <div flex flex_none items_center justify_center size=ICON_BUTTON_SIZE rounded=Radius::Inner
                 border=1.0 border_color=Color::TRANSPARENT role=access::Role::Button
                 access_label={format!("React with {emoji}")}>
                <text title no_wrap>{emoji}</text>
            </div>
        }
        .hover(|style| style.bg(Role::SurfaceHover));
        focus_ring(cell)
            .on_activate(move || on_react.call(picked.clone()))
            .focus_policy(FocusPolicy::Tab)
    });
    let buttons = actions.into_iter().map(|action| {
        let ink = if action.destructive {
            Role::Destructive
        } else {
            Role::TextSecondary
        };
        icon_button(action.icon.unwrap_or(IconName::Ellipsis), action.label)
            .control_size(ControlSize::Small)
            .color(ink)
            .on_click(action.on_select)
            .when_some(action.test_id, IconButton::test_id)
    });
    view! {
        <div flex items_center p=Space::X1 material=Material::GlassControl>
            {..quick}
            {rule}
            {..buttons}
        </div>
    }
}

#[component]
pub fn reactions(
    chips: impl IntoIterator<Item = Chip>,
    #[prop(into, default)] on_add: Callback,
    #[prop(into)] test_id: Option<String>,
) -> Div {
    let add = on_add.is_set().then(|| {
        chip(String::new())
            .icon(IconName::SmilePlus)
            .control_size(ControlSize::Small)
            .on_click(on_add)
            .when_some(test_id.part("add"), Chip::test_id)
            .tooltip("Add reaction")
    });
    let chips = chips
        .into_iter()
        .map(|chip| chip.control_size(ControlSize::Small));
    view! {
        <div flex flex_wrap items_center gap=Space::X1 test_id?=test_id>
            {..chips}
            {add}
        </div>
    }
}

const MENTION_ALPHA: f32 = 0.1;
const MARK_BAR_WIDTH: f32 = 2.0;
const PENDING_OPACITY: f32 = 0.7;
const ACTIONS_LIFT: f32 = 14.0;
