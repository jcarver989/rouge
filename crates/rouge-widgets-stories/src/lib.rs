#![doc = include_str!("../README.md")]

mod action_bar;
mod alert;
mod attachment;
mod avatar;
mod badge;
#[cfg(feature = "webview")]
mod board;
mod breadcrumb;
mod chip;
mod choice;
mod code_editor;
mod code_input;
mod components;
mod composer;
mod data_table;
mod date_picker;
mod effects;
mod emoji;
mod fab;
mod field;
mod fixtures;
mod fonts;
mod grid;
mod icon;
mod inline_edit;
mod input;
mod kbd;
mod keyboard_bar;
mod link_preview;
mod list_group;
mod markdown;
mod material;
mod menu;
mod menu_bar;
mod nav_bar;
mod nav_stack;
mod number_field;
mod pager;
mod palette;
mod picker;
mod popover;
mod presentation;
mod profile_card;
mod progress;
mod resizable_panel;
mod scroll_view;
mod search_field;
mod sheet;
mod skeleton;
mod slider;
mod sortable;
mod split_view;
mod support;
mod tabs;
mod tag_input;
mod toast;
mod tokens;
mod transcript;
mod transient;
mod tree;
mod typography;
#[cfg(feature = "webview")]
mod web_card;
mod wheel;
mod window_chrome;

use rouge::core::{Rgba, UiPalette};
use rouge_stories::Stories;

const ADDED: [fn(Stories) -> Stories; 59] = [
    palette::stories,
    typography::stories,
    fonts::stories,
    tokens::stories,
    icon::stories,
    material::stories,
    effects::stories,
    grid::stories,
    presentation::stories,
    action_bar::stories,
    alert::stories,
    attachment::stories,
    avatar::stories,
    badge::stories,
    breadcrumb::stories,
    chip::stories,
    choice::stories,
    code_editor::stories,
    code_input::stories,
    components::stories,
    composer::stories,
    data_table::stories,
    date_picker::stories,
    emoji::stories,
    fab::stories,
    field::stories,
    inline_edit::stories,
    input::stories,
    kbd::stories,
    keyboard_bar::stories,
    link_preview::stories,
    list_group::stories,
    markdown::stories,
    menu::stories,
    menu_bar::stories,
    nav_bar::stories,
    nav_stack::stories,
    number_field::stories,
    pager::stories,
    picker::stories,
    popover::stories,
    profile_card::stories,
    progress::stories,
    resizable_panel::stories,
    scroll_view::stories,
    search_field::stories,
    sheet::stories,
    skeleton::stories,
    slider::stories,
    sortable::stories,
    split_view::stories,
    tabs::stories,
    tag_input::stories,
    toast::stories,
    transcript::stories,
    transient::stories,
    tree::stories,
    wheel::stories,
    window_chrome::stories,
];

const GROUPS: [&str; 9] = [
    "Foundations",
    "Actions",
    "Inputs",
    "Feedback",
    "Overlays",
    "Navigation",
    "Layout",
    "Collections",
    "Content",
];

pub fn stories() -> Stories {
    let themed = Stories::new()
        .title("Rouge widgets")
        .theme(
            "Green",
            UiPalette::for_dark(false),
            UiPalette::for_dark(true),
        )
        .theme("Blue", accent(false, 0x0a_6c_ff), accent(true, 0x0a_84_ff))
        .theme("Rose", accent(false, 0xc2_18_5b), accent(true, 0xd6_33_6c));
    let stories = ADDED.iter().fold(themed, |stories, add| add(stories));
    webview(stories).group_order(GROUPS)
}

fn accent(dark: bool, color: u32) -> UiPalette {
    UiPalette {
        accent: Rgba::rgb(color),
        ..UiPalette::for_dark(dark)
    }
}

#[cfg(feature = "webview")]
fn webview(stories: Stories) -> Stories {
    web_card::stories(board::stories(stories))
}

#[cfg(not(feature = "webview"))]
fn webview(stories: Stories) -> Stories {
    stories
}
