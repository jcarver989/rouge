use crate::avatar::{Avatar, avatar_group};
use crate::badge::unread_dot;
use crate::components::activate;
use crate::icon::{Icon, IconName};
use crate::material::{Material, MaterialExt};
use crate::tokens::{
    AVATAR_SIZE_SMALL, ICON_BUTTON_SIZE, ICON_SIZE_SMALL, MotionScale, ROW_HEIGHT, Radius, Space,
};
use crate::typography::UiStyles;
use crate::util::{focus_ring, prop_or};
use rouge_core::access;
use rouge_core::{
    Color, Div, Ease, FocusPolicy, IntoProp, Keyframes, PaintRegion, Prop, Role, Styled, component,
    div, dynamic, text, view, window_focused,
};
use rouge_reactive::{Callback, Signal, memo, signal, use_context};

#[component]
pub fn thread_summary(
    people: impl IntoIterator<Item = Avatar>,
    replies: usize,
    #[prop(into)] last: String,
    #[prop(reactive)] unread: Option<Prop<bool>>,
    #[prop(into, default)] on_click: Callback,
) -> Div {
    let hovered = signal(false);
    let unread = prop_or(unread, false);
    let people = people
        .into_iter()
        .map(|person| person.avatar_size(AVATAR_SIZE_SMALL));
    let count = match replies {
        1 => "1 reply".to_owned(),
        replies => format!("{replies} replies"),
    };
    let dot = dynamic(move || unread.get().then(unread_dot));
    let label = format!("{count}, last reply {last}");
    let root = view! {
        <div flex items_center gap=Space::X2 h=ROW_HEIGHT pl=Space::X1 pr=Space::X2 ml=-Space::X1.px()
             max_w=THREAD_SUMMARY_WIDTH rounded=Radius::Inner border=1.0 border_color=Color::TRANSPARENT
             on_hover={move |inside| { hovered.set_if_changed(inside); }}
             role=access::Role::Button access_label=label>
            {avatar_group(people).max(3).ring(Role::Canvas)}
            <text label accent no_wrap>{count}</text>
            {dot}
            <div flex_1 min_w=0.0 overflow_hidden>
                <text caption muted no_wrap>{format!("Last reply {last}")}</text>
            </div>
            <div flex_none opacity={move || if hovered.get() { 1.0 } else { 0.0 }}>
                {Icon::new(IconName::ChevronRight, Role::TextMuted).size(ICON_SIZE_SMALL)}
            </div>
        </div>
    }
    .hover(|style| style.bg(Role::Elevated).border_color(Role::BorderSubtle));
    activate(focus_ring(root), on_click, FocusPolicy::Tab)
}

#[component]
pub fn date_divider(#[prop(into)] label: String) -> Div {
    view! {
        <div flex items_center gap=Space::X2 p=Space::X2 role=access::Role::Splitter access_label={label.clone()}>
            {rule(Role::BorderSubtle).flex_1()}
            <div flex flex_none items_center h=ICON_BUTTON_SIZE px=Space::X3 material=Material::GlassControl>
                <text label secondary no_wrap>{label}</text>
            </div>
            {rule(Role::BorderSubtle).flex_1()}
        </div>
    }
}

#[component]
pub fn unread_divider() -> Div {
    view! {
        <div flex items_center gap=Space::X2 p=Space::X2 role=access::Role::Splitter access_label="New messages">
            {rule(Role::Accent).flex_1()}
            <text caption accent no_wrap weight=500.0>"New"</text>
            {rule(Role::Accent).w(Space::X2)}
        </div>
    }
}

fn rule(ink: Role) -> Div {
    div().flex_none().h(1.0).bg(ink)
}

#[component]
pub fn typing_indicator<T>(people: impl IntoProp<Vec<String>, T>) -> Div {
    let people = people.into_prop();
    let line = memo(move || typing_line(&people.get()));
    let region = signal(PaintRegion::default());
    let (focused, motion) = (window_focused(), use_context::<Signal<MotionScale>>());
    let moving = memo(move || {
        line.with(Option::is_some)
            && focused.get()
            && motion.is_none_or(|motion| motion.get() == MotionScale::Full)
            && region.with(|region| !region.bounds.is_empty())
    });
    let dots = dynamic(move || {
        let moving = moving.get();
        let dots = (0..3).map(move |index| {
            let dot = div()
                .flex_none()
                .size(DOT)
                .rounded(Radius::Full)
                .bg(Role::TextMuted);
            if moving {
                dot.opacity(DOT_REST).animate(pulse(index))
            } else {
                dot.opacity(DOT_STILL)
            }
        });
        view! { <div flex items_center gap=DOT_GAP>{..dots}</div> }
    });
    let shown = move || line.with(Option::is_some);
    view! {
        <div flex items_center gap=Space::X2 h=TYPING_HEIGHT track_paint_region=region
             role=access::Role::Status access_label={move || line.get().unwrap_or_default()}>
            <div flex items_center gap=Space::X2 opacity={move || if shown() { 1.0 } else { 0.0 }}>
                {dots}
                <text caption muted no_wrap>{move || line.get().unwrap_or_default()}</text>
            </div>
        </div>
    }
}

fn typing_line(people: &[String]) -> Option<String> {
    match people {
        [] => None,
        [one] => Some(format!("{one} is typing…")),
        [first, second] => Some(format!("{first} and {second} are typing…")),
        _ => Some("Several people are typing…".to_owned()),
    }
}

fn pulse(index: usize) -> Keyframes {
    let peak = PULSE_PEAK + index as f32 * PULSE_STAGGER;
    Keyframes::new()
        .at(0.0, |pose| pose.opacity(DOT_REST))
        .at(peak - PULSE_RISE, |pose| pose.opacity(DOT_REST))
        .at(peak, |pose| pose.opacity(1.0))
        .at(peak + PULSE_RISE, |pose| pose.opacity(DOT_REST))
        .at(1.0, |pose| pose.opacity(DOT_REST))
        .duration(PULSE_SECONDS)
        .ease(Ease::InOut)
        .repeat()
}

const THREAD_SUMMARY_WIDTH: f32 = 420.0;
const TYPING_HEIGHT: f32 = 20.0;
const DOT: f32 = 4.0;
const DOT_GAP: f32 = 3.0;
const DOT_REST: f32 = 0.25;
const DOT_STILL: f32 = 0.6;
const PULSE_SECONDS: f32 = 1.2;
const PULSE_PEAK: f32 = 0.3;
const PULSE_STAGGER: f32 = 0.125;
const PULSE_RISE: f32 = 0.2;
