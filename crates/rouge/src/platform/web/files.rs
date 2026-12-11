use js_sys::{Array, Promise, Uint8Array};
use rouge_core::{ImageLoadError, IncomingFile, decode_image_within};
use rouge_render::ImageData;
use std::future::Future;
use std::sync::Arc;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Blob, DataTransfer, File, FileList, HtmlInputElement, ImageBitmap, OffscreenCanvas,
    OffscreenCanvasRenderingContext2d, window,
};

const MAX_READ_BYTES: f64 = 64.0 * 1024.0 * 1024.0;

pub(super) fn has_files(transfer: &DataTransfer) -> bool {
    transfer.types().iter().any(|kind| kind == "Files")
}

pub(super) fn listed(files: Option<FileList>) -> Vec<File> {
    let files = files
        .iter()
        .flat_map(|files| (0..files.length()).map(|index| files.get(index)));
    files.flatten().collect()
}

pub(super) async fn read(files: Vec<File>) -> Vec<IncomingFile> {
    let mut read = Vec::with_capacity(files.len());
    for file in files {
        let content_type = Some(file.type_()).filter(|kind| !kind.is_empty());
        if file.size() > MAX_READ_BYTES {
            read.push(IncomingFile::unread(
                file.name(),
                content_type,
                file.size() as u64,
            ));
        } else if let Ok(buffer) = JsFuture::from(file.array_buffer()).await {
            let bytes = Uint8Array::new(&buffer).to_vec();
            read.push(IncomingFile::from_bytes(file.name(), content_type, bytes));
        }
    }
    read
}

pub(crate) fn pick() -> impl Future<Output = Vec<IncomingFile>> + 'static {
    let input = open();
    async move {
        let Ok((input, chosen)) = input else {
            return Vec::new();
        };
        let _ = JsFuture::from(chosen).await;
        input.remove();
        read(listed(input.files())).await
    }
}

fn open() -> Result<(HtmlInputElement, Promise), JsValue> {
    let document = window()
        .and_then(|window| window.document())
        .ok_or(JsValue::NULL)?;
    let input: HtmlInputElement = document.create_element("input")?.dyn_into()?;
    input.set_type("file");
    input.set_multiple(true);
    input
        .style()
        .set_css_text("position:fixed;left:0;top:0;opacity:0;pointer-events:none;");
    document.body().ok_or(JsValue::NULL)?.append_child(&input)?;
    let chosen = Promise::new(&mut |resolve, _| {
        for event in ["change", "cancel"] {
            let _ = input.add_event_listener_with_callback(event, &resolve);
        }
    });
    input.click();
    Ok((input, chosen))
}

pub(crate) async fn decode_within(
    bytes: Arc<[u8]>,
    max_side: u32,
) -> Result<ImageData, ImageLoadError> {
    match draw_within(&bytes, max_side).await {
        Ok(data) => Ok(data),
        Err(_) => decode_image_within(&bytes, max_side),
    }
}

async fn draw_within(bytes: &[u8], max_side: u32) -> Result<ImageData, JsValue> {
    let window = window().ok_or(JsValue::NULL)?;
    let parts = Array::of1(&Uint8Array::from(bytes));
    let blob = Blob::new_with_u8_array_sequence(&parts)?;
    let bitmap: ImageBitmap = JsFuture::from(window.create_image_bitmap_with_blob(&blob)?)
        .await?
        .dyn_into()?;
    let longest = bitmap.width().max(bitmap.height()).max(1);
    let scale = (f64::from(max_side) / f64::from(longest)).min(1.0);
    let fit = |side: u32| ((f64::from(side) * scale).round() as u32).max(1);
    let (width, height) = (fit(bitmap.width()), fit(bitmap.height()));
    let canvas = OffscreenCanvas::new(width, height)?;
    let context: OffscreenCanvasRenderingContext2d =
        canvas.get_context("2d")?.ok_or(JsValue::NULL)?.dyn_into()?;
    context.draw_image_with_image_bitmap_and_dw_and_dh(
        &bitmap,
        0.0,
        0.0,
        f64::from(width),
        f64::from(height),
    )?;
    bitmap.close();
    let drawn = context.get_image_data(0.0, 0.0, f64::from(width), f64::from(height))?;
    ImageData::rgba8(width, height, drawn.data().0)
        .map_err(|error| JsValue::from_str(&error.to_string()))
}
