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
    let width = f64::from(bounds.size.width);
    let height = f64::from(bounds.size.height);
    context.clear_rect(0.0, 0.0, width, height);
    context
        .fill_text(
            sequence,
            -f64::from(bounds.origin.x),
            -f64::from(bounds.origin.y),
        )
        .ok()?;
    let pixels = context
        .get_image_data(0.0, 0.0, width, height)
        .ok()?
        .data()
        .0;
    if !pixels
        .as_chunks::<4>()
        .0
        .iter()
        .any(|&[r, g, b, a]| a > 64 && r.max(g).max(b) > 32)
    {
        return None;
    }
    ImageData::rgba8(width as u32, height as u32, pixels).ok()
}
