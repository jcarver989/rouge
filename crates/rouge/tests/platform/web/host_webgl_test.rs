#![cfg(target_arch = "wasm32")]

mod support;

use js_sys::Function;
use rouge::core::{Styled, div, window_handle};
use rouge::reactive::signal;
use rouge::{App, WindowOptions};
use support::{click, container, document, drawn, until};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
use web_sys::{
    CanvasRenderingContext2d, HtmlCanvasElement, WebGl2RenderingContext, WebglLoseContext,
};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
async fn a_page_asking_for_the_gl_backend_draws_and_recovers_after_context_loss()
-> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let history = window.history()?;
    history.replace_state_with_url(&JsValue::NULL, "", Some("?rouge_backend=gl"))?;
    let document = document()?;
    let container = container(&document, "webgl-host")?;
    preserve_drawing_buffers()?;
    App::new()
        .window(
            WindowOptions::default().title("webgl").canvas("webgl-host"),
            || {
                let clicks = signal(0u32);
                div()
                    .size_full()
                    .bg(move || match clicks.get() {
                        0 => 0xff0000u32,
                        1 => 0x0000ffu32,
                        _ => 0x00ff00u32,
                    })
                    .on_click(move |_| {
                        clicks.update(|count| *count += 1);
                        window_handle().set_title(format!("clicked {}", clicks.get()));
                    })
            },
        )
        .run()
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    let canvas = drawn(&document, &container, "webgl").await?;
    let gl: WebGl2RenderingContext = canvas
        .get_context("webgl2")?
        .ok_or("no webgl2 context")?
        .dyn_into()?;
    until("the first frame", || shows(&canvas, [255, 0, 0, 255])).await?;
    click(&canvas)?;
    until("the click", || document.title() == "clicked 1").await?;
    until("the clicked frame", || shows(&canvas, [0, 0, 255, 255])).await?;
    let lose: WebglLoseContext = gl
        .get_extension("WEBGL_lose_context")?
        .ok_or("no lose extension")?
        .unchecked_into();
    lose.lose_context();
    until("the context loss", || gl.is_context_lost()).await?;
    click(&canvas)?;
    until("the click while lost", || document.title() == "clicked 2").await?;
    lose.restore_context();
    until("the restored frame", || {
        !gl.is_context_lost() && shows(&canvas, [0, 255, 0, 255])
    })
    .await
}

fn preserve_drawing_buffers() -> Result<(), JsValue> {
    Function::new_no_args(
        "const prototype = HTMLCanvasElement.prototype;
        if (prototype.getContextUnpreserved) return;
        prototype.getContextUnpreserved = prototype.getContext;
        prototype.getContext = function (kind, options) {
            const preserved = kind === 'webgl2' ? { ...options, preserveDrawingBuffer: true } : options;
            return this.getContextUnpreserved(kind, preserved);
        };",
    )
    .call0(&JsValue::NULL)?;
    Ok(())
}

fn shows(canvas: &HtmlCanvasElement, color: [u8; 4]) -> bool {
    pixel(canvas).is_ok_and(|pixel| pixel == color)
}

fn pixel(canvas: &HtmlCanvasElement) -> Result<[u8; 4], JsValue> {
    let copy: HtmlCanvasElement = document()?.create_element("canvas")?.dyn_into()?;
    copy.set_width(1);
    copy.set_height(1);
    let context: CanvasRenderingContext2d = copy.get_context("2d")?.ok_or("no 2d")?.dyn_into()?;
    let (x, y) = (
        f64::from(canvas.width() / 2),
        f64::from(canvas.height() / 2),
    );
    context.draw_image_with_html_canvas_element(canvas, -x, -y)?;
    let data = context.get_image_data(0.0, 0.0, 1.0, 1.0)?.data();
    Ok([data[0], data[1], data[2], data[3]])
}
