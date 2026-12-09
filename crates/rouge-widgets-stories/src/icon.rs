use crate::support::wide_page;
use rouge::core::{Role, Styled, View, div, dynamic, text, view};
use rouge::widgets::tokens::{ICON_SIZE_LARGE, ICON_SIZE_SMALL, Radius, Space};
use rouge::widgets::{FontRole, Icon, IconName, UiStyles};
use rouge_stories::{Controls, Stories};

const PAGE: f32 = 6.0 * TILE + 5.0 * Space::X2.px();
const TILE: f32 = 80.0;
const INKS: [Role; 6] = [
    Role::Text,
    Role::TextSecondary,
    Role::TextMuted,
    Role::AccentInk,
    Role::Positive,
    Role::Destructive,
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Icons/All", all)
        .story("Foundations/Icons/Playground", playground)
        .states(["size", "color"])
}

fn all(controls: Controls) -> impl View {
    let search = controls.text("search", "");
    let found = move || {
        let wanted = search.get().trim().to_lowercase();
        IconName::ALL
            .iter()
            .copied()
            .filter(|name| format!("{name:?}").to_lowercase().contains(&wanted))
            .collect::<Vec<_>>()
    };
    let count = move || {
        let total = IconName::ALL.len();
        match found().len() {
            shown if shown == total => format!("{total} icons"),
            shown => format!("{shown} of {total} icons"),
        }
    };
    let tiles = dynamic(move || {
        let tiles: Vec<_> = found().into_iter().map(tile).collect();
        view! { <div flex flex_wrap gap=Space::X2>{..tiles}</div> }
    });
    wide_page(
        PAGE,
        view! {
            <div flex col gap=Space::X4>
                <div flex items_baseline justify_between gap=Space::X3>
                    <text title primary>"IconName::ALL"</text>
                    <text small muted test_id="icon-count">{count}</text>
                </div>
                {tiles}
            </div>
        },
    )
}

fn tile(name: IconName) -> impl View {
    let label = format!("{name:?}");
    view! {
        <div flex col items_center gap=Space::X2 w=TILE py=Space::X3 px=Space::X1 rounded=Radius::Control
             bg=Role::Surface border=1.0 border_color=Role::BorderSubtle
             test_id={format!("icon-{}", label.to_lowercase())}>
            {Icon::new(name, Role::Text).size(ICON_SIZE_LARGE)}
            <text caption secondary truncate>{label}</text>
        </div>
    }
}

fn playground(controls: Controls) -> impl View {
    let name = controls.choice("icon", IconName::ALL.iter().copied(), IconName::Heart);
    let size = controls.number("size", Space::X8.px(), ICON_SIZE_SMALL..=64.0);
    let ink = controls.choice("color", INKS, Role::AccentInk);
    let shown = dynamic(move || Icon::new(name.get(), move || ink.get()).size(size.get().round()));
    let caption = move || format!("{:?} · {} px", name.get(), size.get().round());
    view! {
        <div flex col items_center gap=Space::X4 test_id="icon">
            <div flex items_center justify_center size=Space::X24 rounded=Radius::Panel
                 bg=Role::Surface border=1.0 border_color=Role::BorderSubtle>
                {shown}
            </div>
            <text small muted font=FontRole::Code>{caption}</text>
        </div>
    }
}
