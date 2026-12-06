use rouge::core::{Role, Styled, View, div, dynamic, text, view};
use rouge::reactive::{Callback, Signal, signal};
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{IconName, MenuFocus, MenuItem, UiStyles, context_menu, muted_text, select};
use rouge_stories::{Controls, Stories};

const FIELD_WIDTH: f32 = 200.0;
const AREA_WIDTH: f32 = 280.0;
const AREA_HEIGHT: f32 = 160.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Overlays/Context menu", context_menu_playground)
        .story("Overlays/Select", select_playground)
}

fn items(chosen: Signal<String>, report: Callback) -> Vec<MenuItem> {
    let pick = move |label: &'static str| {
        move || {
            chosen.set(label.to_owned());
            report.call();
        }
    };
    vec![
        MenuItem::label("Queue"),
        MenuItem::callback("Play next", pick("Play next"))
            .icon(IconName::Play)
            .shortcut("secondary-enter")
            .id("play"),
        MenuItem::callback("Add to playlist", pick("Add to playlist"))
            .icon(IconName::Plus)
            .id("add"),
        MenuItem::label("Share"),
        MenuItem::callback("Copy link", pick("Copy link"))
            .icon(IconName::Copy)
            .shortcut("secondary-c")
            .id("copy"),
        MenuItem::Separator,
        MenuItem::callback("Remove from library", pick("Remove from library"))
            .icon(IconName::Trash)
            .destructive()
            .id("remove"),
    ]
}

fn with_status(menu: impl View, chosen: Signal<String>) -> impl View {
    view! {
        <div flex col items_center gap=Space::X3>
            {menu}
            <text small secondary test_id="chosen">{move || chosen.get()}</text>
        </div>
    }
}

fn context_menu_playground(controls: Controls) -> impl View {
    let focus = controls.choice(
        "focus policy",
        [MenuFocus::Take, MenuFocus::Preserve],
        MenuFocus::Take,
    );
    let report = controls.action("choose");
    let chosen = signal(String::from("Nothing chosen"));
    let menu = dynamic(move || {
        let area = view! {
            <div test_id="area" flex col items_center justify_center gap=Space::X1 w=AREA_WIDTH h=AREA_HEIGHT
                 rounded=Radius::Floating border=1.0 border_color=Role::Border bg=Role::Elevated>
                <text label primary>"Soft Machinery"</text>
                <muted_text>"Right-click, or press and hold"</muted_text>
            </div>
        };
        context_menu(area, items(chosen, report))
            .focus_policy(focus.get())
            .access_label("Album")
    });
    with_status(menu, chosen)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Quality {
    Low,
    Normal,
    High,
    Lossless,
}

fn quality_options() -> [(Quality, String); 4] {
    [
        Quality::Low,
        Quality::Normal,
        Quality::High,
        Quality::Lossless,
    ]
    .map(|quality| (quality, format!("{quality:?}")))
}

fn select_playground(controls: Controls) -> impl View {
    let label = controls.text("label", "Streaming quality");
    let value = signal(Quality::Normal);
    let shown = move || format!("{:?}", value.get());
    let field = dynamic(move || {
        select(value, quality_options())
            .access_label(label.get())
            .w(FIELD_WIDTH)
    });
    view! {
        <div flex col gap=Space::X2 w=FIELD_WIDTH>
            <text label primary>{move || label.get()}</text>
            <div test_id="quality">{field}</div>
            <text small secondary test_id="quality-value">{shown}</text>
        </div>
    }
}
