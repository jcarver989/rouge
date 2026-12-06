use rouge::core::{
    Role, Styled, View, container_size, div, input, is_compact, keyboard_inset, safe_area, text,
    view,
};
use rouge::widgets::tokens::{MENU_WIDTH, ROW_HEIGHT, Radius, Space};
use rouge::widgets::{ButtonVariant, FontRole, UiStyles, button};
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
    let facts = [
        (
            "input()",
            Box::new(move || format!("{:?}", input.get())) as Box<dyn Fn() -> String>,
        ),
        ("is_compact()", Box::new(move || compact.get().to_string())),
        (
            "container_size()",
            Box::new(move || {
                let size = size.get();
                format!("{} × {}", size.width.round(), size.height.round())
            }),
        ),
        (
            "safe_area()",
            Box::new(move || {
                let edges = safe.get();
                format!(
                    "{} {} {} {}",
                    edges.top, edges.right, edges.bottom, edges.left
                )
            }),
        ),
        (
            "keyboard_inset()",
            Box::new(move || keyboard.get().to_string()),
        ),
    ]
    .map(|(name, value)| {
        view! {
            <div flex items_center justify_between gap=Space::X4 h=ROW_HEIGHT border_t=1.0
                 border_color=Role::BorderSubtle>
                <text small muted font=FontRole::Code no_wrap>{name}</text>
                <text small primary font=FontRole::Code no_wrap>{value}</text>
            </div>
        }
    });
    view! {
        <div flex col gap=Space::X4 w={MENU_WIDTH + Space::X24.px()} p=Space::X4 rounded=Radius::Floating
             bg=Role::Surface border=1.0 border_color=Role::BorderSubtle>
            <text title primary test_id="presentation">{headline}</text>
            <text small secondary>"Widgets read the input and the width of their container, so a story in a Phone frame with Touch input looks as it does on a phone."</text>
            <div flex col>{..facts}</div>
            <div flex>{button("A control at this input").variant(ButtonVariant::Secondary)}</div>
        </div>
    }
}
