use rouge::core::{ScrollState, Scrollable, Styled, View, div, scroll, text, view, window_handle};
use rouge::reactive::signal;
use rouge::widgets::tokens::Space;
use rouge::widgets::{
    IconName, NavParams, UiStyles, icon_tile, list_group, list_row, nav_bar, nav_stack,
};
use rouge_stories::{Controls, Stories};

const BOXES: [(IconName, &str); 3] = [
    (IconName::MessageCircle, "Inbox"),
    (IconName::Flag, "Flagged"),
    (IconName::Archive, "Archive"),
];
const SUBJECTS: [&str; 4] = [
    "Release notes for 0.4",
    "Design review on Friday",
    "Icons for the new tab bar",
    "Lunch?",
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Navigation/Nav stack", push_and_pop)
}

fn push_and_pop(_: Controls) -> impl View {
    mail()
}

fn mail() -> impl View {
    nav_stack()
        .page("/", |_| boxes())
        .page("/box/:name", |params: NavParams| {
            mailbox(params.get("name").unwrap_or_default().to_owned())
        })
        .page("/box/:name/:id", |params: NavParams| {
            let index = params
                .get("id")
                .and_then(|id| id.parse::<usize>().ok())
                .unwrap_or_default();
            message(index)
        })
        .test_id("mail")
        .size_full()
}

fn boxes() -> impl View {
    let window = window_handle();
    let state = signal(ScrollState::default());
    let rows = BOXES.map(|(icon, name)| {
        view! {
            <list_row chevron leading={icon_tile(icon)} test_id={format!("box-{name}")}
                 on_click={move || window.navigate(format!("/box/{name}"))}>
                <text label primary>{name}</text>
            </list_row>
        }
    });
    view! {
        <div flex col size_full>
            <nav_bar title="Mail" large scroll=state test_id="boxes-bar"/>
            <scroll flex_1 min_h=0.0 scroll_state=state>
                <div flex col p=Space::X3><list_group>{..rows}</list_group></div>
            </scroll>
        </div>
    }
}

fn mailbox(name: String) -> impl View {
    let window = window_handle();
    let rows: Vec<_> = SUBJECTS
        .iter()
        .enumerate()
        .map(|(index, subject)| {
            let path = format!("/box/{name}/{index}");
            view! {
                <list_row chevron detail="Today" test_id={format!("message-{index}")}
                     on_click={move || window.navigate(path.clone())}>
                    <text label primary truncate>{*subject}</text>
                </list_row>
            }
        })
        .collect();
    view! {
        <div flex col size_full>
            <nav_bar title=name test_id="mailbox-bar"/>
            <div flex col p=Space::X3><list_group>{..rows}</list_group></div>
        </div>
    }
}

fn message(index: usize) -> impl View {
    let subject = SUBJECTS.get(index).copied().unwrap_or_default();
    view! {
        <div flex col size_full>
            <nav_bar title="Message" test_id="message-bar"/>
            <div flex col gap=Space::X2 p=Space::X4>
                <text heading primary test_id="subject">{subject}</text>
                <text body secondary>"Swipe from the leading edge, press Escape or use the back button to return."</text>
            </div>
        </div>
    }
}
