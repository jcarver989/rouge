use rouge::core::{Div, Mask, Role, Styled, View, div, dynamic, scroll, text, view};
use rouge::reactive::{Signal, effect, signal, sleep, spawn};
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{Slotted, UiStyles, list_group, list_row, scroll_view};
use rouge_stories::{Controls, Stories};
use std::time::Duration;

const WIDTH: f32 = 360.0;
const HEIGHT: f32 = 400.0;
const ROWS: usize = 40;
const REFRESH: Duration = Duration::from_millis(1200);

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Layout/Scroll view", playground)
}

fn playground(controls: Controls) -> impl View {
    let rows = controls.number("rows", ROWS as f32, 1.0..=200.0);
    let wide = controls.bool("wide content", false);
    let refresh = controls.bool("pull to refresh", true);
    let refreshed = controls.action("refresh");
    let refreshing = refreshing();
    effect(move || {
        if refreshing.get() {
            refreshed.call();
        }
    });
    let body = dynamic(move || {
        let count = rows.get().round() as usize;
        let list = scroll()
            .child(messages(count).min_w(if wide.get() { 2.0 * WIDTH } else { 0.0 }))
            .test_id("list");
        let view = scroll_view(list).size_full();
        if refresh.get() {
            view.refresh(refreshing).into_any()
        } else {
            view.into_any()
        }
    });
    framed(body)
}

fn refreshing() -> Signal<bool> {
    let refreshing = signal(false);
    effect(move || {
        if refreshing.get() {
            spawn(async move {
                sleep(REFRESH).await;
                refreshing.set(false);
            });
        }
    });
    refreshing
}

fn framed(content: impl View) -> Div {
    view! {
        <div relative w_full max_w=WIDTH h=HEIGHT>
            <div size_full rounded=Radius::Control overflow_hidden mask=Mask::shape()>{content}</div>
            <div absolute inset=0.0 pass_through rounded=Radius::Control border=1.0 border_color=Role::BorderSubtle/>
        </div>
    }
}

fn messages(count: usize) -> Div {
    let rows = (1..=count).map(|index| {
        view! {
            <list_row detail="Today">
                <text label primary>{format!("Message {index}")}</text>
            </list_row>
        }
    });
    view! { <div flex col p=Space::X3><list_group>{..rows}</list_group></div> }
}
