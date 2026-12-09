use rouge::core::{
    Div, Ground, Ink, IntoProp, Mask, Styled, View, div, dynamic, scroll, text, view,
};
use rouge::reactive::Signal;
use rouge::widgets::tokens::{CARD_WIDTH, MotionScale, Radius, Space};
use rouge::widgets::{
    Button, ButtonVariant, FontRole, Slotted, UiStyles, button, list_group, list_row, scroll_view,
};
use rouge_stories::Controls;

const PAGE: f32 = 560.0;
const SCREEN: f32 = 480.0;

pub(crate) fn frame(width: f32) -> Div {
    div()
        .flex()
        .col()
        .gap(Space::X4)
        .w_full()
        .max_w(width)
        .p(Space::X4)
}

pub(crate) fn page(content: impl View) -> impl View {
    wide_page(PAGE, content)
}

pub(crate) fn wide_page(width: f32, content: impl View) -> impl View {
    view! {
        <scroll_view size_full>
            <scroll>
                <div flex justify_center w_full p=Space::X6 compact:p=Space::X4>
                    <div flex col w_full max_w=width>{content}</div>
                </div>
            </scroll>
        </scroll_view>
    }
}

pub(crate) fn noted<T>(gap: Space, note: impl IntoProp<String, T>) -> Div {
    view! { <div flex col gap=gap><text small secondary>{note}</text></div> }
}

pub(crate) fn section<T>(gap: Space, title: impl IntoProp<String, T>) -> Div {
    view! { <div flex col gap=gap><text title primary>{title}</text></div> }
}

pub(crate) fn spec<T, U>(name: impl IntoProp<String, T>, value: impl IntoProp<String, U>) -> Div {
    view! {
        <div flex col justify_center border_t=1.0 border_color=Ink::BorderSubtle>
            <div flex items_center justify_between gap=Space::X3>
                <text small primary font=FontRole::Code truncate>{name}</text>
                <text small muted font=FontRole::Code no_wrap>{value}</text>
            </div>
        </div>
    }
}

pub(crate) fn reduced_motion<T: View>(
    controls: Controls,
    content: impl Fn() -> T + 'static,
) -> impl View {
    let reduced = controls.bool("reduced motion", false);
    dynamic(move || {
        if reduced.get() {
            MotionScale::None.provide();
        }
        content()
    })
}

pub(crate) fn card_column() -> Div {
    div().flex().col().gap(Space::X4).w(CARD_WIDTH)
}

pub(crate) fn readout<T>(
    label: &'static str,
    id: &'static str,
    value: impl IntoProp<String, T>,
) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(Space::X3)
        .child(text(label).small().secondary())
        .child(text(value).body().primary().truncate().test_id(id))
}

pub(crate) fn with_status<T>(
    content: impl View,
    id: &'static str,
    status: impl IntoProp<String, T>,
) -> Div {
    div()
        .flex()
        .col()
        .items_center()
        .gap(Space::X3)
        .child(content)
        .child(text(status).small().secondary().test_id(id))
}

pub(crate) fn opener(label: &'static str, open: Signal<bool>) -> Button {
    button(label)
        .variant(ButtonVariant::Secondary)
        .test_id("open")
        .on_click(move || open.set(true))
}

pub(crate) fn phone_screen(
    title: &'static str,
    status: impl View,
    content: impl View,
    floating: impl View,
) -> Div {
    view! {
        <div relative flex col size_full max_w=SCREEN bg=Ground::Surface rounded=Radius::Control overflow_hidden>
            <div flex items_center justify_between px=Space::X4 py=Space::X3 border_b=1.0 border_color=Ink::Border>
                <text heading primary>{title}</text>
                {status}
            </div>
            {content}
            {floating}
        </div>
    }
}

pub(crate) fn window_mock(
    width: f32,
    height: f32,
    radius: Radius,
    edge: Ink,
    content: impl View,
) -> Div {
    view! {
        <div relative w_full max_w=width h=height>
            <div size_full rounded=radius overflow_hidden mask=Mask::shape()>{content}</div>
            <div absolute inset=0.0 pass_through rounded=radius border=1.0 border_color=edge/>
        </div>
    }
}

pub(crate) fn message_list(count: usize, detail: &'static str) -> Div {
    let rows = (1..=count).map(|index| {
        view! {
            <list_row detail=detail>
                <text label primary>{format!("Message {index}")}</text>
            </list_row>
        }
    });
    view! { <div flex col p=Space::X3><list_group>{..rows}</list_group></div> }
}
