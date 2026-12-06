use rouge::core::{Div, Role, Styled, View, div, dynamic, pct, scroll, text, view};
use rouge::reactive::signal;
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{
    IconName, Material, MaterialExt, Slotted, UiStyles, icon_tile, page_dots, pager,
};
use rouge_stories::{Controls, Stories};

const CARDS: [(IconName, &str, &str); 5] = [
    (
        IconName::MessageCircle,
        "3 reviews waiting",
        "Two are yours",
    ),
    (IconName::Plane, "Release on Friday", "Version 0.4"),
    (IconName::Bell, "12 unread", "Since this morning"),
    (IconName::Trophy, "Goal reached", "200 issues closed"),
    (IconName::Coffee, "Take a break", "You have been busy"),
];
const PEEKS: [Space; 4] = [Space::X2, Space::X4, Space::X6, Space::X8];
const COUNTS: [usize; 3] = [2, 3, 5];
const WIDTH: f32 = 390.0;
const CARD_HEIGHT: f32 = 160.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Navigation/Pager", playground)
        .states(["peek"])
        .story("Navigation/Page dots", dots_playground)
        .states(["count"])
}

fn playground(controls: Controls) -> impl View {
    let peek = controls.choice("peek", PEEKS, Space::X4);
    let count = controls.choice("pages", COUNTS, 3);
    let label = controls.text("label", "Highlights");
    let page = signal(0);
    let body = dynamic(move || {
        let count = count.get();
        page.set_if_changed(page.get_untracked().min(count - 1));
        let pager = pager(page)
            .peek(peek.get())
            .children(CARDS[..count].iter().map(|card| self::card(*card)))
            .access_label(label)
            .test_id("cards");
        view! {
            <div flex col gap=Space::X3 w_full>
                {pager}
                {page_dots(page, count)}
            </div>
        }
    });
    stage(view! { <div flex col w_full max_w=WIDTH>{body}</div> })
}

fn dots_playground(controls: Controls) -> impl View {
    let count = controls.number("count", 4.0, 1.0..=8.0);
    let page = signal(0usize);
    let dots = dynamic(move || {
        let count = count.get().round() as usize;
        page.set_if_changed(page.get_untracked().min(count.saturating_sub(1)));
        page_dots(page, count)
    });
    view! {
        <div flex col items_center gap=Space::X2>
            {dots}
            <text small secondary test_id="where">{move || format!("Page {}", page.get() + 1)}</text>
        </div>
    }
}

fn stage(content: Div) -> impl View {
    view! {
        <scroll size_full>
            <div flex col items_center justify_center min_h=pct(100.0) py=Space::X4>{content}</div>
        </scroll>
    }
}

fn card((icon, title, detail): (IconName, &'static str, &'static str)) -> impl View {
    view! {
        <div flex col justify_between h=CARD_HEIGHT p=Space::X4 rounded=Radius::Control material=Material::Surface
             border=1.0 border_color=Role::BorderSubtle>
            {icon_tile(icon)}
            <div flex col gap=Space::X1>
                <text heading primary>{title}</text>
                <text small secondary>{detail}</text>
            </div>
        </div>
    }
}
