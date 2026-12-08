use rouge::core::{Mask, Role, Styled, View, div, text, view};
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{Elevation, ElevationExt, Slotted, UiStyles, list_row, window_chrome};
use rouge_stories::{Controls, Stories};

const WIDTH: f32 = 640.0;
const HEIGHT: f32 = 360.0;
const NOTES: [&str; 3] = ["Groceries", "Release checklist", "Ideas"];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Layout/Window chrome", playground)
        .desktop_only()
}

fn playground(controls: Controls) -> impl View {
    let title = controls.text("title", "Notes");
    let rows = NOTES.map(|note| {
        view! {
            <list_row><text label primary truncate>{note}</text></list_row>
        }
    });
    let content = view! {
        <div flex size_full bg=Role::Canvas>
            <div flex col w=180.0 p=Space::X2 bg=Role::Chrome border_r=1.0 border_color=Role::BorderSubtle>
                {..rows}
            </div>
            <div flex col flex_1 gap=Space::X2 p=Space::X6>
                <text heading primary test_id="note-title">"Groceries"</text>
                <text body secondary>"Milk, eggs and coffee."</text>
            </div>
        </div>
    };
    view! {
        <div relative w_full max_w=WIDTH h=HEIGHT rounded=Radius::Panel elevation=Elevation::Floating>
            <div size_full rounded=Radius::Panel overflow_hidden mask=Mask::shape()>
                {window_chrome(title, content)}
            </div>
            <div absolute inset=0.0 pass_through rounded=Radius::Panel border=1.0 border_color=Role::Border/>
        </div>
    }
}
