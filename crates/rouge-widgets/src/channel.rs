use crate::avatar::Avatar;
use crate::badge::{count_badge, unread_dot};
use crate::components::{activate, list_row};
use crate::icon::{Icon, IconName};
use crate::material::{Material, MaterialExt};
use crate::tokens::{AVATAR_SIZE_SMALL, GROUP_HEIGHT, HEADER_HEIGHT, ICON_SIZE_SMALL, Space};
use crate::typography::UiStyles;
use crate::util::{TestId, focus_ring, prop_or};
use rouge_core::access;
use rouge_core::{
    AnyView, Color, Cursor, Div, Fill, FocusPolicy, Mask, Point, Prop, Role, Styled, View,
    component, div, dynamic, text, view,
};
use rouge_reactive::{Callback, memo};
use rouge_theme::SelectionState;

#[component]
pub fn channel_row(
    #[prop(into)] name: String,
    icon: Option<IconName>,
    avatar: Option<Avatar>,
    #[prop(reactive)] selected: Option<Prop<bool>>,
    #[prop(reactive)] unread: Option<Prop<bool>>,
    #[prop(reactive)] mentions: Option<Prop<usize>>,
    #[prop(default)] muted: bool,
    #[prop(default)] draft: bool,
    #[prop(into, default)] on_click: Callback,
) -> Div {
    let (selected, mentions) = (prop_or(selected, false), prop_or(mentions, 0));
    let unread = prop_or(unread, false);
    let unread = memo(move || unread.get() || mentions.get() > 0);
    let ink = move || {
        if selected.get() {
            Role::Accent
        } else if unread.get() {
            Role::Text
        } else if muted {
            Role::TextMuted
        } else {
            Role::TextSecondary
        }
    };
    let leading = match avatar {
        Some(avatar) => avatar
            .avatar_size(AVATAR_SIZE_SMALL)
            .ring(Role::Chrome)
            .into_any(),
        None => Icon::new(icon.unwrap_or(IconName::Hash), move || Fill::Role(ink())).into_any(),
    };
    let label = view! {
        <div flex_1 min_w=0.0 overflow_hidden>
            <text body no_wrap color=ink weight={move || if unread.get() { 600.0 } else { 400.0 }}>
                {name.clone()}
            </text>
        </div>
    };
    let marker = dynamic(move || match (mentions.get(), unread.get()) {
        (0, false) => None,
        (0, true) => Some(unread_dot()),
        (count, _) => Some(count_badge(count, false)),
    });
    let small = |icon| Icon::new(icon, Role::TextMuted).size(ICON_SIZE_SMALL);
    let trailing = view! {
        <div flex items_center gap=Space::X1>
            {draft.then(|| small(IconName::Pencil))}
            {marker}
            {muted.then(|| small(IconName::BellOff))}
        </div>
    };
    let row = list_row()
        .leading(leading)
        .child(label)
        .trailing(trailing)
        .selection(move || {
            if selected.get() {
                SelectionState::Selected
            } else {
                SelectionState::None
            }
        })
        .access_label(name)
        .role(access::Role::Link)
        .on_click(on_click);
    div()
        .opacity(if muted { MUTED_OPACITY } else { 1.0 })
        .child(row)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FadeEdge {
    Top,
    Bottom,
}

pub fn scroll_edge(edge: FadeEdge, solid: f32, reach: f32) -> Div {
    let (from, to) = match edge {
        FadeEdge::Top => (0.0, 1.0),
        FadeEdge::Bottom => (1.0, 0.0),
    };
    let fade = Mask::linear_gradient(Point::new(0.0, from), Point::new(0.0, to))
        .stops(solid / (solid + reach), 1.0);
    let root = div()
        .absolute()
        .left(0.0)
        .right(0.0)
        .h(solid + reach)
        .pass_through()
        .bg(Role::Canvas)
        .mask(fade);
    match edge {
        FadeEdge::Top => root.top(0.0),
        FadeEdge::Bottom => root.bottom(0.0),
    }
}

#[component]
pub fn channel_header(
    #[prop(into)] title: String,
    icon: Option<IconName>,
    #[prop(into)] topic: Option<String>,
    members: Option<AnyView>,
    #[prop(default)] actions: Vec<AnyView>,
    #[prop(into, default)] on_open: Callback,
    #[prop(into)] test_id: Option<String>,
) -> Div {
    let opens = on_open.is_set();
    let topic = topic.map(|topic| {
        view! {
            <div min_w=0.0 overflow_hidden ml=Space::X1><text small muted no_wrap>{topic}</text></div>
        }
    });
    let heading = view! {
        <div flex items_center gap=Space::X2 min_w=0.0 h=GROUP_HEIGHT px=Space::X3
             material=Material::GlassControl border=1.0 border_color=Color::TRANSPARENT
             when:cursor=(opens, Cursor::Pointer) role=access::Role::Button access_label={title.clone()}
             test_id?={test_id.part("title")}>
            {icon.map(|icon| Icon::new(icon, Role::TextSecondary))}
            <text title primary no_wrap>{title}</text>
            {opens.then(|| Icon::new(IconName::ChevronDown, Role::TextMuted).size(ICON_SIZE_SMALL))}
            {topic}
        </div>
    };
    let heading = activate(focus_ring(heading), on_open, FocusPolicy::Tab);
    let group = |content: Vec<AnyView>, inset: Space, part: &str| {
        (!content.is_empty()).then(|| {
            view! {
                <div flex flex_none items_center h=GROUP_HEIGHT px=inset material=Material::GlassControl
                     test_id?={test_id.part(part)}>
                    {..content}
                </div>
            }
        })
    };
    view! {
        <div absolute top=0.0 left=0.0 right=0.0 h=HEADER_HEIGHT px=Space::X6 flex items_center gap=Space::X3
             pass_through test_id?=test_id.clone()>
            {scroll_edge(FadeEdge::Top, Space::X2.px(), HEADER_HEIGHT)}
            <div relative flex flex_1 min_w=0.0>{heading}</div>
            <div relative flex items_center gap=Space::X3>
                {group(members.into_iter().collect(), Space::X2, "members")}
                {group(actions, Space::X1, "actions")}
            </div>
        </div>
    }
}

const MUTED_OPACITY: f32 = 0.7;
