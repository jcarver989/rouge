use rouge::core::{Div, Styled, View, div, scroll, view};
use rouge::widgets::scroll_view;
use rouge::widgets::tokens::Space;

const PAGE: f32 = 560.0;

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
