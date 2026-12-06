use rouge::core::{Role, Styled, View, div, dynamic, text, view};
use rouge::reactive::{Signal, signal};
use rouge::widgets::tokens::Space;
use rouge::widgets::{
    ButtonVariant, IconName, PanePlace, SelectionState, Slotted, SplitView, UiStyles, button,
    icon_button, list_row, nav_bar, pane, pane_place, split_view,
};
use rouge_stories::{Controls, Stories};

const CHANNELS: [&str; 4] = ["general", "design", "releases", "random"];
const SIDEBAR: f32 = 272.0;
const THREAD: f32 = 320.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Layout/Split view", playground)
}

fn playground(controls: Controls) -> impl View {
    let width = controls.number("sidebar width", SIDEBAR, 200.0..=360.0);
    let docked = controls.bool("sidebar open", true);
    let thread = controls.bool("thread open", false);
    let min_primary = controls.number("min primary", 360.0, 240.0..=480.0);
    let stack_below = controls.number("stack below", 600.0, 320.0..=900.0);
    dynamic(move || {
        chat(width, docked, thread)
            .min_primary(min_primary.get())
            .stack_below(stack_below.get())
    })
}

fn chat(width: Signal<f32>, docked: Signal<bool>, thread: Signal<bool>) -> SplitView {
    let (channel, presented) = (signal(0usize), signal(false));
    let sidebar = move || {
        let rows = CHANNELS.iter().enumerate().map(|(index, name)| {
            let selection = move || {
                if channel.get() == index {
                    SelectionState::Selected
                } else {
                    SelectionState::None
                }
            };
            view! {
                <list_row selection=selection test_id={format!("channel-{index}")}
                     on_click={move || { channel.set(index); presented.set(false); }}>
                    <text body primary truncate>{format!("# {name}")}</text>
                </list_row>
            }
        });
        view! {
            <div size_full flex col bg=Role::Chrome>
                <nav_bar title="Channels" test_id="channels-bar"/>
                <div flex col flex_1 p=Space::X2>{..rows}</div>
                {place("channels-place")}
            </div>
        }
    };
    let feed = move || {
        let title = move || format!("# {}", CHANNELS[channel.get()]);
        let open = icon_button(IconName::MessageSquareText, "Open thread".to_owned())
            .test_id("open-thread")
            .on_click(move || thread.set(true));
        view! {
            <div size_full flex col>
                <nav_bar title=title trailing=open test_id="feed-bar"/>
                <div flex col flex_1 gap=Space::X3 p=Space::X6 compact:p=Space::X4>
                    <text body primary>"The panes sit beside the page while they fit, slide over it as drawers when they do not, and take turns as pages on a phone."</text>
                    <div flex>
                        <button label="Open thread" variant=ButtonVariant::Secondary on_click={move || thread.set(true)}/>
                    </div>
                </div>
            </div>
        }
    };
    let replies = move || {
        let close = icon_button(IconName::X, "Close thread".to_owned())
            .test_id("close-thread")
            .on_click(move || thread.set(false));
        view! {
            <div size_full flex col bg=Role::Chrome>
                <nav_bar title="Thread" trailing=close test_id="thread-bar"/>
                <div flex col flex_1 gap=Space::X2 p=Space::X4>
                    <text body primary>"Two replies"</text>
                    <text small secondary>"Ada and Bea answered."</text>
                </div>
                {place("thread-place")}
            </div>
        }
    };
    split_view(feed)
        .leading(
            pane(width, sidebar)
                .min_size(200.0)
                .max_size(360.0)
                .open(docked)
                .presented(presented)
                .test_id("channels"),
        )
        .trailing(
            pane(signal(THREAD), replies)
                .min_size(280.0)
                .open(thread)
                .test_id("thread"),
        )
        .test_id("split")
}

fn place(id: &'static str) -> impl View {
    let place = pane_place();
    let shown = move || match place.map(|place| place.get()) {
        Some(PanePlace::Beside) => "Beside",
        Some(PanePlace::Drawer) => "Drawer",
        Some(PanePlace::Page) => "Page",
        None => "Primary",
    };
    view! {
        <div flex items_center gap=Space::X2 px=Space::X4 py=Space::X3 border_t=1.0 border_color=Role::BorderSubtle>
            <text caption muted>"Placed as"</text>
            <text caption_strong secondary test_id=id>{shown}</text>
        </div>
    }
}
