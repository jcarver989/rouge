use rouge_core::text::{GlyphImage, TextSystem};
use rouge_render::ImageData;
use wasm_bindgen::JsCast;
use web_sys::{OffscreenCanvas, OffscreenCanvasRenderingContext2d};

const SYMBOL_FAMILY: &str = "sans-serif";
const MAX_SIZE: u32 = 128;
const CANVAS_SIDE: u32 = MAX_SIZE * 3;

pub(super) fn install(text: &mut TextSystem, apple_emoji: bool) {
    let Some(context) = context() else {
        return;
    };
    let metrics = context.clone();
    let paint = context.clone();
    text.set_symbol_renderer(
        move |symbol, size| measure(&metrics, symbol, size, SYMBOL_FAMILY),
        move |symbol, size| draw(&paint, symbol, size, None),
    );
    if apple_emoji && draw(&context, "🎉", 24.0, Some(30.0)).is_some() {
        text.set_emoji_renderer(move |sequence, size, advance| {
            draw(&context, sequence, size, Some(advance))
        });
    }
}

fn context() -> Option<OffscreenCanvasRenderingContext2d> {
    OffscreenCanvas::new(CANVAS_SIDE, CANVAS_SIDE)
        .ok()?
        .get_context("2d")
        .ok()??
        .dyn_into()
        .ok()
}

fn measure(
    context: &OffscreenCanvasRenderingContext2d,
    text: &str,
    size: f32,
    family: &str,
) -> Option<f32> {
    if !(1.0..=MAX_SIZE as f32).contains(&size) {
        return None;
    }
    context.set_font(&format!("{size}px {family}"));
    Some(context.measure_text(text).ok()?.width() as f32)
}

fn draw(
    context: &OffscreenCanvasRenderingContext2d,
    text: &str,
    size: f32,
    emoji_advance: Option<f32>,
) -> Option<GlyphImage> {
    let family = if emoji_advance.is_some() {
        "\"Apple Color Emoji\", system-ui"
    } else {
        SYMBOL_FAMILY
    };
    let advance = measure(context, text, size, family)?;
    let center = match emoji_advance {
        Some(slot) if slot > 0.0 && advance <= 1.6 * size => (slot - advance) / 2.0,
        Some(_) => return None,
        None => 0.0,
    };
    let size = f64::from(size);
    let pad = (size / 3.0).ceil().max(4.0);
    let baseline = size.ceil() + pad;
    let width = f64::from(advance.ceil()) + 2.0 * pad;
    let height = baseline + 2.0 * pad;
    if width > f64::from(CANVAS_SIDE) || height > f64::from(CANVAS_SIDE) {
        return None;
    }
    context.clear_rect(0.0, 0.0, width, height);
    context.fill_text(text, pad, baseline).ok()?;
    let pixels = context
        .get_image_data(0.0, 0.0, width, height)
        .ok()?
        .data()
        .0;
    let rgba = pixels.as_chunks::<4>().0;
    let (width, height) = (width as u32, height as u32);
    let image = if emoji_advance.is_some() {
        if !rgba
            .iter()
            .any(|&[r, g, b, a]| a > 64 && r.max(g).max(b) > 32)
        {
            return None;
        }
        ImageData::rgba8(width, height, pixels)
    } else {
        if !rgba.iter().any(|p| p[3] > 0) {
            return None;
        }
        ImageData::alpha8(width, height, rgba.iter().map(|p| p[3]).collect())
    }
    .ok()?;
    Some(GlyphImage {
        left: (f64::from(center) - pad).round() as i32,
        top: baseline as i32,
        image,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rouge_core::text::TextStyle;
    use rouge_render::ImageFormat;
    use rouge_widgets::standalone_fonts;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    fn text_system() -> TextSystem {
        let mut text = TextSystem::with_system_fonts(false);
        for font in standalone_fonts() {
            text.add_font(font);
        }
        text
    }

    #[wasm_bindgen_test]
    fn missing_symbols_use_canvas_metrics_and_distinct_masks() -> Result<(), JsValue> {
        let mut text = text_system();
        install(&mut text, false);
        let style = TextStyle::default();
        let message = "• ☐Define production scope and architecture.";
        let layout = text.layout(message, &style, None);
        let mut positions = Vec::new();
        let mut symbols = Vec::new();
        layout.for_each_glyph(|glyph| {
            positions.push(glyph.x);
            let (key, ..) = glyph.snap((0.0, 0.0), 1.0);
            if let Some(symbol) = key.symbol {
                symbols.push(symbol);
            } else {
                assert_ne!(key.glyph_id, 0);
            }
        });
        assert_eq!(symbols, ['☐']);
        let canvas = context().ok_or("missing canvas")?;
        let width = measure(&canvas, "☐", style.size, SYMBOL_FAMILY).ok_or("missing metrics")?;
        assert!((positions[3] - positions[2] - width).abs() < 0.01);
        assert_eq!(layout.index_at(positions[3] - 0.1, 5.0), Some("• ".len()));
        assert_eq!(layout.index_at(positions[3] + 0.1, 5.0), Some("• ☐".len()));
        let wrapped = text.layout("☐☒", &style, Some(width + 0.5));
        assert_eq!(wrapped.line_count(), 2);
        let mut symbols = Vec::new();
        wrapped.for_each_glyph(|glyph| {
            let (key, ..) = glyph.snap((0.0, 0.0), 2.0);
            if let Some(glyph) = text.rasterize(&glyph, &key) {
                assert_eq!(glyph.image.format(), ImageFormat::Alpha8);
                assert!(glyph.image.pixels().iter().any(|value| *value > 0));
                symbols.push(key.symbol);
            }
        });
        assert_eq!(symbols, [Some('☐'), Some('☒')]);
        Ok(())
    }

    #[wasm_bindgen_test]
    fn fallback_preserves_covered_symbols_and_whole_graphemes() {
        let mut text = text_system();
        let message = "• ☐\u{301} ☐";
        let style = TextStyle::default();
        let original = text.layout(message, &style, None);
        text.set_symbol_renderer(|_, _| None, |_, _| None);
        let declined = text.layout(message, &style, None);
        assert_eq!(original.size(), declined.size());
        text.set_symbol_renderer(|_, _| Some(20.0), |_, _| None);
        let layout = text.layout(message, &style, None);
        let mut symbols = Vec::new();
        layout.for_each_glyph(|glyph| {
            let (key, ..) = glyph.snap((0.0, 0.0), 1.0);
            if let Some(symbol) = key.symbol {
                symbols.push(symbol);
                assert!(text.rasterize(&glyph, &key).is_some());
            }
        });
        assert_eq!(symbols, ['☐']);
    }

    #[wasm_bindgen_test]
    fn padded_readback_keeps_overhang_in_both_formats() -> Result<(), JsValue> {
        let context = context().ok_or("missing canvas")?;
        context.set_shadow_color("orange");
        for offset in [-4.0, 4.0] {
            context.set_shadow_offset_x(offset);
            context.set_shadow_offset_y(offset);
            for advance in [None, Some(16.0)] {
                let glyph = draw(&context, "O", 16.0, advance).ok_or("missing glyph")?;
                context.clear_rect(0.0, 0.0, 64.0, 64.0);
                context.fill_text("O", 24.0, 32.0)?;
                let full = context.get_image_data(0.0, 0.0, 64.0, 64.0)?.data();
                let coverage = |pixels: &[u8], format: ImageFormat| {
                    pixels
                        .chunks_exact(format.bytes_per_pixel() as usize)
                        .map(|pixel| u32::from(pixel[pixel.len() - 1]))
                        .sum::<u32>()
                };
                assert_eq!(
                    coverage(glyph.image.pixels(), glyph.image.format()),
                    coverage(&full.0, ImageFormat::Rgba8),
                );
            }
        }
        Ok(())
    }
}
