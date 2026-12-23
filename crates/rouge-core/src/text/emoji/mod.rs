use super::TextSystem;
use parley::{FontFamily, RangedBuilder, StyleProperty};
use std::ops::Range;

cfg_select! {
    target_arch = "wasm32" => {
        mod web;
        use web as backend;
        mod presentation;
        pub(super) use presentation::ranges;

        fn enabled(system: &mut TextSystem) -> bool {
            system.canvas_renderer.emoji.is_some()
        }
    }
    target_os = "macos" => {
        mod native;
        use native as backend;
        mod presentation;
        pub(super) use presentation::ranges;

        fn enabled(system: &mut TextSystem) -> bool {
            system.fonts.collection.family_id("Apple Color Emoji").is_some()
        }
    }
    _ => {
        mod native;
        use native as backend;

        pub(super) fn ranges(_: &mut TextSystem, _: &str) -> Vec<(Range<usize>, &'static str)> {
            Vec::new()
        }
    }
}

pub(super) use backend::{Glyph, Ranges, Renderer, Sequence, glyphs, key, rasterize, retain};

pub(super) fn apply(builder: &mut RangedBuilder<'_, u16>, emoji: &[(Range<usize>, &'static str)]) {
    for (range, _) in emoji {
        builder.push(
            StyleProperty::FontFamily(FontFamily::from("Apple Color Emoji, emoji, system-ui")),
            range.clone(),
        );
    }
}
