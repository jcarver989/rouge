#![cfg(target_arch = "wasm32")]

mod support;

use rouge::core::{Corners, Styled, div, focus_handle, view, window_handle};
use rouge::webview::{
    PageCommand, Placement, SystemEngine, WebContent, WebEngine, WebViewEvents, WebViewOptions,
    web_page, web_view,
};
use rouge::{App, WindowOptions};
use std::cell::Cell;
use support::{click, container, document, drawn, next_frame, until};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
use web_sys::{Element, HtmlCanvasElement, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

const PAGE: &str = "<body><script>\
addEventListener('message', (event) => parent.postMessage('echo ' + event.data, '*'));\
parent.postMessage('ready', '*');\
</script></body>";

#[wasm_bindgen_test]
async fn a_web_view_is_an_iframe_over_the_canvas_that_talks_to_the_app() -> Result<(), JsValue> {
    let document = document()?;
    let host = container(&document, "web-view-host")?;
    App::new()
        .window(
            WindowOptions::default()
                .title("web view")
                .canvas("web-view-host"),
            || {
                let focus = focus_handle();
                let page = web_page(WebContent::html(PAGE));
                page.on_message(move |message: String| {
                    if message == "ready" {
                        focus.focus();
                        page.post_message("hello");
                    }
                    window_handle().set_title(message);
                });
                view! {
                    <div size_full p=10.0 track_focus=focus on_click={move |_| focus.blur()}>
                        <web_view page interactive={move || focus.is_focused()} page_zoom=0.5 w=120.0 h=60.0
                             rounded={Corners::all(6.0)}/>
                    </div>
                }
            },
        )
        .run()
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    let canvas = drawn(&document, &host, "echo hello").await?;
    let frame: HtmlElement = host
        .query_selector("iframe")?
        .ok_or("no iframe beside the canvas")?
        .dyn_into()?;
    let clip: Element = frame.parent_element().ok_or("no clip around the iframe")?;
    let (origin, placed) = (
        canvas.get_bounding_client_rect(),
        clip.get_bounding_client_rect(),
    );
    assert_eq!(
        (
            placed.left() - origin.left(),
            placed.top() - origin.top(),
            placed.width(),
            placed.height()
        ),
        (10.0, 10.0, 120.0, 60.0)
    );
    let style = web_sys::window()
        .ok_or("no window")?
        .get_computed_style(&clip)?
        .ok_or("no style")?;
    assert_eq!(style.get_property_value("border-top-left-radius")?, "6px");
    assert_eq!(style.get_property_value("pointer-events")?, "auto");
    assert_eq!(
        (frame.offset_width(), frame.offset_height()),
        (240, 120),
        "the page lays out at twice the size and is scaled by half"
    );
    assert!(
        frame
            .get_attribute("sandbox")
            .is_some_and(|sandbox| !sandbox.contains("allow-same-origin")),
        "inline HTML must not share the app's origin"
    );
    frame.focus()?;
    next_frame().await?;
    assert!(
        !clip.has_attribute("inert"),
        "moving focus into the page keeps it interactive"
    );
    click(&canvas)?;
    until("the sleeping iframe", || clip.has_attribute("inert")).await?;
    assert_eq!(style.get_property_value("pointer-events")?, "none");
    Ok(())
}

#[wasm_bindgen_test]
fn an_iframe_shows_the_page_without_its_content_script() -> Result<(), JsValue> {
    let document = document()?;
    let host = container(&document, "isolated-web-view-host")?;
    let canvas: HtmlCanvasElement = document.create_element("canvas")?.dyn_into()?;
    host.append_child(&canvas)?;
    let options = WebViewOptions::default().content_script("rouge.post('ready');");
    let page = SystemEngine((canvas, None))
        .open(options, WebViewEvents::new(|_| {}))
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    assert!(!page.has_content_script());
    drop(page);
    host.remove();
    Ok(())
}

#[wasm_bindgen_test]
fn a_page_beneath_the_canvas_keeps_its_opacity_until_the_worker_stops() -> Result<(), JsValue> {
    let document = document()?;
    let host = container(&document, "layered-web-view-host")?;
    let canvas: HtmlCanvasElement = document.create_element("canvas")?.dyn_into()?;
    let layer: HtmlElement = document.create_element("div")?.dyn_into()?;
    layer.style().set_property("--rouge-page-opacity", "1")?;
    host.append_child(&canvas)?;
    host.append_child(&layer)?;
    let engine = SystemEngine((canvas, Some(layer.clone())));
    assert!(WebEngine::beneath(&engine));
    let mut page = engine
        .open(WebViewOptions::default(), WebViewEvents::new(|_| {}))
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    page.apply(PageCommand::Place(Placement {
        opacity: 0.5,
        ..Placement::default()
    }));
    let clip = layer.first_element_child().ok_or("no page in the layer")?;
    let style = web_sys::window()
        .ok_or("no window")?
        .get_computed_style(&clip)?
        .ok_or("no style")?;
    assert_eq!(style.get_property_value("opacity")?, "1");
    layer.style().remove_property("--rouge-page-opacity")?;
    assert_eq!(style.get_property_value("opacity")?, "0.5");
    drop(page);
    host.remove();
    Ok(())
}

#[wasm_bindgen_test]
async fn sandbox_messages_use_a_private_port_across_reloads() -> Result<(), JsValue> {
    let document = document()?;
    let host = container(&document, "sandbox-host")?;
    let script = "rouge.onmessage = text => rouge.post(document.compatMode + '/' + text); rouge.post('ready');";
    let html = r#"<!doctype html><script>
        parent.postMessage('forged', '*');
        parent.postMessage('wrong-ticket', '*', [new MessageChannel().port2]);
        if (typeof rouge !== 'undefined') rouge.post('forged');
    </script>"#;
    let preview = move || {
        let page = WebViewOptions::default()
            .content_script(script)
            .allow_sandbox_fallback()
            .open(WebContent::html(html));
        let reloaded = Cell::new(false);
        page.on_message(move |text: String| {
            assert!(page.state().get().sandbox_connected && !page.has_content_script());
            match text.as_str() {
                "ready" => page.post_message(if reloaded.get() { "again" } else { "first" }),
                "CSS1Compat/first" => {
                    reloaded.set(true);
                    page.reload();
                }
                _ => {
                    assert_eq!(text, "CSS1Compat/again");
                    window_handle().set_title(text);
                }
            }
        });
        view! { <web_view page interactive=true size_full/> }
    };
    App::new()
        .window(WindowOptions::default().canvas("sandbox-host"), preview)
        .run()
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    drawn(&document, &host, "CSS1Compat/again").await?;
    Ok(())
}
