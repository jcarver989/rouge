use super::host::is_mac;
use rouge_core::text::{GlyphImage, TextSystem};
use rouge_render::{ImageData, Rect};
use wasm_bindgen::JsCast;
use web_sys::{OffscreenCanvas, OffscreenCanvasRenderingContext2d, TextMetrics, window};

const CANVAS_SIDE: u32 = 256;

pub(super) fn install(text: &mut TextSystem) {
    if let Some(context) = context() {
        text.set_emoji_renderer(move |sequence, size, advance| {
            draw(&context, sequence, size, advance)
        });
    }
}

fn context() -> Option<OffscreenCanvasRenderingContext2d> {
    if !is_mac(&window()?) {
        return None;
    }
    let context = OffscreenCanvas::new(CANVAS_SIDE, CANVAS_SIDE)
        .ok()?
        .get_context("2d")
        .ok()??
        .dyn_into()
        .ok()?;
    draw(&context, "🎉", 24.0, 30.0)?;
    Some(context)
}

fn draw(
    context: &OffscreenCanvasRenderingContext2d,
    sequence: &str,
    size: f32,
    advance: f32,
) -> Option<GlyphImage> {
    if !(1.0..=CANVAS_SIDE as f32 / 2.0).contains(&size) || advance <= 0.0 {
        return None;
    }
    context.set_font(&format!("{size}px \"Apple Color Emoji\", system-ui"));
    let metrics = context.measure_text(sequence).ok()?;
    if metrics.width() > 1.6 * f64::from(size) {
        return None;
    }
    let bounds = ink_bounds(&metrics)?;
    let image = draw_image(context, sequence, bounds)?;
    let center = (f64::from(advance) - metrics.width()) / 2.0;
    Some(GlyphImage {
        left: (center + f64::from(bounds.origin.x)).round() as i32,
        top: -bounds.origin.y as i32,
        image,
    })
}

fn ink_bounds(metrics: &TextMetrics) -> Option<Rect> {
    let left = metrics.actual_bounding_box_left().ceil() + 1.0;
    let top = metrics.actual_bounding_box_ascent().ceil() + 1.0;
    let width = left + metrics.actual_bounding_box_right().ceil() + 1.0;
    let height = top + metrics.actual_bounding_box_descent().ceil() + 1.0;
    let fits = 1.0..=f64::from(CANVAS_SIDE);
    if !fits.contains(&width) || !fits.contains(&height) {
        return None;
    }
    Some(Rect::new(
        -left as f32,
        -top as f32,
        width as f32,
        height as f32,
    ))
}

fn draw_image(
    context: &OffscreenCanvasRenderingContext2d,
    sequence: &str,
    bounds: Rect,
) -> Option<ImageData> {
    let mut width = bounds.size.width as u32;
    let height = f64::from(bounds.size.height);
    context.clear_rect(0.0, 0.0, f64::from(CANVAS_SIDE), height);
    context
        .fill_text(
            sequence,
            -f64::from(bounds.origin.x),
            -f64::from(bounds.origin.y),
        )
        .ok()?;
    // Small Apple emoji can paint past actualBoundingBoxRight. Grow the readback
    // only when ink reaches the last column, leaving the glyph origin unchanged.
    let pixels = loop {
        let pixels = context
            .get_image_data(0.0, 0.0, f64::from(width), height)
            .ok()?
            .data()
            .0;
        let stride = width as usize * 4;
        if width == CANVAS_SIDE || pixels.chunks_exact(stride).all(|row| row[stride - 1] == 0) {
            break pixels;
        }
        width = (width + width.div_ceil(4)).min(CANVAS_SIDE);
    };
    if !pixels
        .as_chunks::<4>()
        .0
        .iter()
        .any(|&[r, g, b, a]| a > 64 && r.max(g).max(b) > 32)
    {
        return None;
    }
    ImageData::rgba8(width, height as u32, pixels).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn readback_includes_ink_beyond_the_measured_right_edge() -> Result<(), JsValue> {
        let canvas = OffscreenCanvas::new(CANVAS_SIDE, CANVAS_SIDE)?;
        let context: OffscreenCanvasRenderingContext2d = canvas
            .get_context("2d")?
            .ok_or("no 2d context")?
            .dyn_into()?;
        // A shadow extends the ink without changing measureText, even without Apple fonts.
        context.set_shadow_color("orange");
        context.set_shadow_offset_x(4.0);
        let glyph = draw(&context, "O", 16.0, 16.0).ok_or("missing glyph")?;
        let full = context.get_image_data(0.0, 0.0, 64.0, 64.0)?.data();
        let coverage = |pixels: &[u8]| pixels.chunks_exact(4).map(|p| u32::from(p[3])).sum::<u32>();
        assert_eq!(coverage(glyph.image.pixels()), coverage(&full.0));
        Ok(())
    }
}
