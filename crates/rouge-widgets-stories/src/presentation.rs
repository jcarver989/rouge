use crate::support::spec;
use rouge::core::{
    Div, Ground, Ink, Styled, View, container_size, div, input, is_compact, keyboard_inset,
    safe_area, text, view,
};
use rouge::widgets::tokens::{MENU_WIDTH, ROW_HEIGHT, Radius, Space};
use rouge::widgets::{ButtonVariant, UiStyles, button};
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Foundations/Presentation/Input and width", presentation)
}

fn presentation(_: Controls) -> impl View {
    let (input, compact) = (input(), is_compact());
    let (size, safe, keyboard) = (container_size(), safe_area(), keyboard_inset());
    let headline = move || {
        let width = if compact.get() { "Compact" } else { "Regular" };
        format!("{:?}, {}", input.get(), width)
    };
    let size = move || {
        let size = size.get();
        format!("{} × {}", size.width.round(), size.height.round())
    };
    let safe = move || {
        let edges = safe.get();
        format!(
            "{} {} {} {}",
            edges.top, edges.right, edges.bottom, edges.left
        )
    };
    view! {
        <div flex col gap=Space::X4 w={MENU_WIDTH + Space::X24.px()} p=Space::X4 rounded=Radius::Panel
             bg=Ground::Surface border=1.0 border_color=Ink::BorderSubtle>
            <text title primary test_id="presentation">{headline}</text>
            <text small secondary>"Widgets read the input and the width of their container, so a story in a Phone frame with Touch input looks as it does on a phone."</text>
            <div flex col>
                {fact("input()", move || format!("{:?}", input.get()))}
                {fact("is_compact()", move || compact.get().to_string())}
                {fact("container_size()", size)}
                {fact("safe_area()", safe)}
                {fact("keyboard_inset()", move || keyboard.get().to_string())}
            </div>
            <div flex>{button("A control at this input").variant(ButtonVariant::Secondary)}</div>
        </div>
    }
}

fn fact(name: &'static str, value: impl Fn() -> String + 'static) -> Div {
    spec(name, value).h(ROW_HEIGHT)
}
