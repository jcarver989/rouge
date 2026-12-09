use crate::menu::{MenuFocus, menu_trigger};
use rouge_core::Placement;
use rouge_core::component;
use rouge_core::{Div, Menu, Styled, div};
use rouge_core::{Ground, Ink};

#[component]
pub fn menu_bar(menus: Vec<Menu>) -> Div {
    div()
        .test_id("application-menu")
        .preserve_focus()
        .flex()
        .flex_none()
        .h(28.0)
        .bg(Ground::Elevated)
        .text_color(Ink::Text)
        .children(
            menus
                .into_iter()
                .map(|menu| menu_trigger(menu, Placement::Below, MenuFocus::Preserve)),
        )
}
