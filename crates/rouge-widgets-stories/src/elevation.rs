use crate::support::page;
use rouge::core::{Ground, Styled, View, div, text, view};
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{Elevation, ElevationExt, UiStyles};
use rouge_stories::{Controls, Stories};

const TILE: (f32, f32) = (144.0, 96.0);

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Foundations/Elevation", steps)
}

fn steps(_: Controls) -> impl View {
    let tiles = Elevation::ALL.map(|elevation| {
        let id = format!("elevation-{elevation:?}").to_lowercase();
        view! {
            <div flex col justify_end gap=Space::X1 w=TILE.0 h=TILE.1 p=Space::X3 rounded=Radius::Panel
                 bg=Ground::Elevated elevation=elevation test_id=id>
                <text label primary>{format!("{elevation:?}")}</text>
                <text small muted>{used_by(elevation)}</text>
            </div>
        }
    });
    page(view! {
        <div flex col gap=Space::X6>
            <text small secondary>
                "Four steps, each two shadows mixed from Ground::Deep, the darkest water of the theme. Dark mode keeps the same four and raises their strength."
            </text>
            <div flex flex_wrap gap=Space::X8 p=Space::X8 rounded=Radius::Panel bg=Ground::Canvas>{..tiles}</div>
        </div>
    })
}

fn used_by(elevation: Elevation) -> &'static str {
    match elevation {
        Elevation::Rest => "Cards, wells",
        Elevation::Raised => "Hover, thumbs",
        Elevation::Floating => "Menus, toasts",
        Elevation::Overlay => "Dialogs, sheets",
    }
}
