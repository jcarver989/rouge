#[cfg(feature = "emoji-font")]
use rouge_core::rich_text;
use rouge_core::testing::{TestResult, TestUiBuilder};
use rouge_core::text::{SpanStyle, TextLayout, TextStyle, TextSystem};
use rouge_core::{Styled, div, text};
use rouge_theme::UiPalette;
#[cfg(feature = "emoji-font")]
use rouge_widgets::testing::component_test;
use rouge_widgets::{CODE_FONT, UI_FONT, bundled_fonts};
use std::fs::read;

fn text_system(system_fonts: bool) -> TextSystem {
    let mut system = TextSystem::with_system_fonts(system_fonts);
    for font in bundled_fonts() {
        system.add_font(font);
    }
    system
}

#[test]
fn bundled_fonts_make_lato_the_default_family() {
    let mut system = text_system(false);
    let lato = system.layout("Rouge", &family("Lato"), None);
    assert!(glyphs(&lato).iter().all(|(id, _)| *id != 0));
    for style in [TextStyle::default(), family(UI_FONT)] {
        assert_eq!(glyphs(&system.layout("Rouge", &style, None)), glyphs(&lato));
        let shortcuts = glyphs(&system.layout("⌘⌥⇧⌃", &style, None));
        assert_eq!(shortcuts.len(), 4);
        assert!(shortcuts.iter().all(|(id, _)| *id != 0));
    }
}

#[test]
fn code_arrowheads_render_with_and_without_system_fonts() {
    for system_fonts in [false, true] {
        let mut system = text_system(system_fonts);
        let arrows = glyphs(&system.layout("▲▶▼◀", &family(CODE_FONT), None));
        assert_eq!(arrows.len(), 4);
        assert!(arrows.iter().all(|(id, _)| *id != 0));
    }
}

#[test]
fn spans_use_the_lato_face_for_their_weight_and_style() -> TestResult {
    let mut system = text_system(false);
    for (weight, face) in [
        (400.0, "Regular"),
        (500.0, "Medium"),
        (600.0, "SemiBold"),
        (700.0, "Bold"),
        (400.0, "Italic"),
        (500.0, "MediumItalic"),
        (600.0, "SemiBoldItalic"),
        (700.0, "BoldItalic"),
    ] {
        let bytes = read(format!(
            "{}/assets/fonts/lato/Lato-{face}.ttf",
            env!("CARGO_MANIFEST_DIR")
        ))?;
        let style = TextStyle {
            spans: vec![(
                0..5,
                SpanStyle {
                    weight: Some(weight),
                    italic: Some(face.ends_with("Italic")),
                    ..SpanStyle::default()
                },
            )],
            ..family(UI_FONT)
        };
        let layout = system.layout("Rouge", &style, None);
        let mut fonts = Vec::new();
        layout.for_each_glyph(|glyph| fonts.push(glyph.font.data.as_ref() == bytes));
        assert_eq!(fonts, [true; 5], "{face}");
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[rouge_core::test]
fn emoji_presentation_prefers_apple_colour_over_a_text_glyph() -> TestResult {
    let mut ui = TestUiBuilder::default()
        .system_fonts(true)
        .fonts(bundled_fonts())
        .palette(UiPalette::default())
        .build(|| {
            div()
                .child(text("☀").text_size(32.0).test_id("symbol"))
                .child(text("☀️").text_size(32.0).test_id("emoji"))
        });
    assert!(!colourful(&ui.render_of("symbol")?.pixels));
    assert!(colourful(&ui.render_of("emoji")?.pixels));
    Ok(())
}

#[cfg(feature = "emoji-font")]
#[rouge_core::test]
fn emoji_draw_in_colour_without_system_fonts() -> TestResult {
    let mut ui =
        component_test().build(|| div().child(text("🎉").text_size(32.0).test_id("party")));
    assert!(colourful(&ui.render_of("party")?.pixels));
    Ok(())
}

#[cfg(feature = "emoji-font")]
#[rouge_core::test]
fn emoji_draw_inside_a_span_with_its_own_family() -> TestResult {
    let code = SpanStyle {
        family: Some(CODE_FONT.into()),
        ..SpanStyle::default()
    };
    let mut ui = component_test().build(move || {
        div().child(
            rich_text("let 🎉", vec![(0..8, code)])
                .text_size(32.0)
                .test_id("code"),
        )
    });
    assert!(colourful(&ui.render_of("code")?.pixels));
    Ok(())
}

#[rouge_core::test]
fn without_an_emoji_font_emoji_draw_no_colour() -> TestResult {
    let mut ui = TestUiBuilder::default()
        .system_fonts(false)
        .fonts(bundled_fonts())
        .palette(UiPalette::default())
        .build(|| div().child(text("🎉").text_size(32.0).test_id("party")));
    assert!(!colourful(&ui.render_of("party")?.pixels));
    Ok(())
}

fn colourful(pixels: &[u8]) -> bool {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .any(|&[r, g, b, a]| a > 128 && r.max(g).max(b) - r.min(g).min(b) > 96)
}

fn family(name: &'static str) -> TextStyle {
    TextStyle {
        family: name.into(),
        ..TextStyle::default()
    }
}

fn glyphs(layout: &TextLayout) -> Vec<(u32, f32)> {
    let mut glyphs = Vec::new();
    layout.for_each_glyph(|glyph| glyphs.push((glyph.glyph_id, glyph.x)));
    glyphs
}
