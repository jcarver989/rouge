#![doc = include_str!("../README.md")]

mod actions;
mod collections;
mod content;
mod effects;
mod elevation;
mod feedback;
mod fixtures;
mod fonts;
mod grid;
mod icon;
mod inputs;
mod layout;
mod material;
mod navigation;
mod overlays;
mod palette;
mod presentation;
mod support;
mod tokens;
mod typography;

use rouge::core::{Appearance, Scheme};
use rouge_stories::Stories;

const ADDED: [fn(Stories) -> Stories; 18] = [
    palette::stories,
    typography::stories,
    fonts::stories,
    tokens::stories,
    icon::stories,
    material::stories,
    effects::stories,
    elevation::stories,
    grid::stories,
    presentation::stories,
    actions::stories,
    inputs::stories,
    feedback::stories,
    overlays::stories,
    navigation::stories,
    layout::stories,
    collections::stories,
    content::stories,
];

pub fn stories() -> Stories {
    let themed = Stories::new()
        .title("Rouge widgets")
        .theme(
            "Nisene",
            Scheme::Nisene.palette(Appearance::Light),
            Scheme::Nisene.palette(Appearance::Dark),
        )
        .theme(
            "Rio",
            Scheme::Rio.palette(Appearance::Light),
            Scheme::Rio.palette(Appearance::Dark),
        );
    ADDED.iter().fold(themed, |stories, add| add(stories))
}
