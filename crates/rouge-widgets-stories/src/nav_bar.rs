use rouge::core::{Div, ScrollState, Scrollable, Styled, View, div, dynamic, scroll, text, view};
use rouge::reactive::{Callback, Signal, signal};
use rouge::widgets::tokens::Space;
use rouge::widgets::{
    ButtonVariant, IconName, NavBar, UiStyles, button, icon_button, list_group, list_row, nav_bar,
};
use rouge_stories::{Controls, Stories};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Leading {
    None,
    Menu,
    Cancel,
}

const LEADING: [Leading; 3] = [Leading::None, Leading::Menu, Leading::Cancel];
const ACTIONS: [usize; 3] = [0, 1, 2];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Navigation/Nav bar", playground)
}

fn playground(controls: Controls) -> impl View {
    let title = controls.text("title", "Inbox");
    let large = controls.bool("large", false);
    let leading = controls.choice("leading", LEADING, Leading::Menu);
    let actions = controls.choice("actions", ACTIONS, 2);
    let pressed = controls.action("press");
    let state = signal(ScrollState::default());
    let bar = dynamic(move || {
        let bar = nav_bar(title).scroll(state).test_id("bar");
        let bar = if large.get() { bar.large() } else { bar };
        let bar = match leading.get() {
            Leading::None => bar,
            Leading::Menu => {
                bar.leading(icon_button(IconName::PanelLeft, "Menu".to_owned()).on_click(pressed))
            }
            Leading::Cancel => bar.leading(
                button("Cancel")
                    .variant(ButtonVariant::Ghost)
                    .on_click(pressed),
            ),
        };
        trailing(bar, actions.get(), pressed)
    });
    view! {
        <div flex col size_full>
            {bar}
            {messages(state).test_id("messages")}
        </div>
    }
}

fn trailing(bar: NavBar, count: usize, pressed: Callback) -> NavBar {
    let actions: [(IconName, &str); 2] = [
        (IconName::Search, "Search"),
        (IconName::SquarePen, "Compose"),
    ];
    actions
        .into_iter()
        .take(count)
        .fold(bar, |bar, (icon, name)| {
            bar.trailing(icon_button(icon, name.to_owned()).on_click(pressed))
        })
}

fn messages(state: Signal<ScrollState>) -> Div {
    let rows = (1..=24).map(|index| {
        view! {
            <list_row detail="Yesterday">
                <text label primary>{format!("Message {index}")}</text>
            </list_row>
        }
    });
    view! {
        <scroll flex_1 min_h=0.0 scroll_state=state>
            <div flex col p=Space::X3>
                <list_group>{..rows}</list_group>
            </div>
        </scroll>
    }
}
