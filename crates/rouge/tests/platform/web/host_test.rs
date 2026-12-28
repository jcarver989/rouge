#![cfg(target_arch = "wasm32")]

mod support;

use gloo_timers::future::TimeoutFuture;
use rouge::core::{Styled, div, editable, input, route, window_handle};
use rouge::reactive::{effect, signal, sleep, spawn};
use rouge::{App, WindowOptions};
use std::time::Duration;
use support::{click, container, document, drawn, next_frame, tap, until};
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
use web_sys::{
    ClipboardEvent, ClipboardEventInit, DataTransfer, Event, HtmlElement, HtmlTextAreaElement,
};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
async fn path_routing_restores_the_initial_location_on_back() -> Result<(), JsValue> {
    let document = document()?;
    let container = container(&document, "route-host")?;
    let browser = web_sys::window().ok_or("no window")?;
    let history = browser.history()?;
    let original = browser.location().href()?;
    history.replace_state_with_url(&JsValue::NULL, "", Some("/first"))?;
    let _mounted = App::new()
        .window(
            WindowOptions::default()
                .path_routing(true)
                .canvas("route-host"),
            || {
                let (window, route) = (window_handle(), route());
                effect(move || window.set_title(route.get()));
                div().size_full().on_click(move |_| {
                    window.navigate("/second");
                    window.redirect("/final");
                })
            },
        )
        .mount()
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    let canvas = drawn(&document, &container, "/first").await?;
    click(&canvas)?;
    until("redirect", || {
        browser.location().pathname().as_deref() == Ok("/final")
    })
    .await?;
    assert_eq!(browser.location().hash()?, "");
    history.back()?;
    until("back", || document.title() == "/first").await?;
    history.replace_state_with_url(&JsValue::NULL, "", Some(&original))
}

#[wasm_bindgen_test]
async fn a_mounted_app_sizes_its_canvas_and_answers_dom_pointer_events() -> Result<(), JsValue> {
    let document = document()?;
    let container = container(&document, "pointer-host")?;
    App::new()
        .window(
            WindowOptions::default()
                .title("mounted")
                .canvas("pointer-host"),
            || {
                let clicks = signal(0u32);
                div().size_full().on_click(move |_| {
                    clicks.update(|count| *count += 1);
                    window_handle().set_title(format!("clicked {}", clicks.get()));
                })
            },
        )
        .run()
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    let canvas = drawn(&document, &container, "mounted").await?;
    let scale = web_sys::window().ok_or("no window")?.device_pixel_ratio();
    assert_eq!(canvas.height(), (100.0 * scale).round() as u32);
    click(&canvas)?;
    until("the click", || document.title() == "clicked 1").await
}

#[wasm_bindgen_test]
async fn the_input_kind_follows_the_pointer_that_was_last_used() -> Result<(), JsValue> {
    let document = document()?;
    let container = container(&document, "input-host")?;
    App::new()
        .window(WindowOptions::default().canvas("input-host"), || {
            let (input, window) = (input(), window_handle());
            effect(move || window.set_title(format!("input {:?}", input.get())));
            div().size_full()
        })
        .run()
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    let canvas = drawn(&document, &container, "input Pointer").await?;
    tap(&canvas)?;
    until("the touch", || document.title() == "input Touch").await?;
    click(&canvas)?;
    until("the mouse", || document.title() == "input Pointer").await
}

#[wasm_bindgen_test]
async fn autofocus_moves_dom_focus_from_the_body_but_not_another_control() -> Result<(), JsValue> {
    let document = document()?;
    let button = document
        .create_element("button")?
        .dyn_into::<HtmlElement>()?;
    document.body().ok_or("no body")?.append_child(&button)?;
    for keep_focus in [false, true] {
        button.focus()?;
        if !keep_focus {
            button.blur()?;
        }
        let container = container(&document, "autofocus-host")?;
        let _mounted = App::new()
            .window(WindowOptions::default().canvas("autofocus-host"), || {
                editable(signal(String::new())).autofocus().size_full()
            })
            .mount()
            .await
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        next_frame().await?;
        let active = document.active_element().ok_or("no active element")?;
        if keep_focus {
            assert_eq!(active.dyn_into::<HtmlElement>()?, button);
        } else {
            assert_eq!(active.tag_name(), "TEXTAREA");
        }
        container.remove();
    }
    button.remove();
    Ok(())
}

#[wasm_bindgen_test]
async fn paste_reaches_the_editor_after_window_focus_returns() -> Result<(), JsValue> {
    let document = document()?;
    let container = container(&document, "paste-host")?;
    App::new()
        .window(
            WindowOptions::default().title("paste").canvas("paste-host"),
            || {
                let value = signal(String::new());
                let window = window_handle();
                effect(move || {
                    let text = value.get();
                    if !text.is_empty() {
                        window.set_title(format!("value {text}"));
                    }
                });
                div().size_full().child(editable(value).w_full().h(30.0))
            },
        )
        .run()
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    let canvas = drawn(&document, &container, "paste").await?;
    click(&canvas)?;
    until("the text input focus", || {
        document
            .active_element()
            .is_some_and(|active| active.tag_name() == "TEXTAREA")
    })
    .await?;
    let input = document.active_element().ok_or("no focused input")?;
    switch_away_and_back();
    next_frame().await?;
    assert_eq!(document.active_element(), Some(input.clone()));
    let init = ClipboardEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_clipboard_data(Some(&DataTransfer::new()?));
    let paste = ClipboardEvent::new_with_event_init_dict("paste", &init)?;
    // Firefox gives synthetic paste events their own empty DataTransfer.
    paste
        .clipboard_data()
        .ok_or("no clipboard data")?
        .set_data("text/plain", "from the page")?;
    input.dispatch_event(&paste)?;
    until("the pasted text", || {
        document.title() == "value from the page"
    })
    .await?;
    assert!(paste.default_prevented());
    Ok(())
}

#[wasm_bindgen_test]
async fn a_mounted_app_wakes_for_a_browser_timer() -> Result<(), JsValue> {
    let document = document()?;
    container(&document, "timer-host")?;
    let _mounted = App::new()
        .window(
            WindowOptions::default().title("timer").canvas("timer-host"),
            timed_title("woke"),
        )
        .mount()
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    until("the timer", || document.title() == "woke").await
}

#[wasm_bindgen_test]
async fn hiding_a_focused_editor_does_not_arm_a_caret_timer() -> Result<(), JsValue> {
    let document = document()?;
    let container = container(&document, "hidden-editor")?;
    let mounted = App::new()
        .window(
            WindowOptions::default()
                .title("caret")
                .canvas("hidden-editor"),
            || editable(signal(String::new())).size_full(),
        )
        .mount()
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    let canvas = drawn(&document, &container, "caret").await?;
    click(&canvas)?;
    until("the editor focus", || {
        document
            .active_element()
            .is_some_and(|el| el.tag_name() == "TEXTAREA")
    })
    .await?;
    next_frame().await?;
    let timers = timers_on_hide();
    drop(mounted);
    container.remove();
    assert_eq!(timers, 0);
    Ok(())
}

#[wasm_bindgen_test]
async fn unmounting_cancels_pending_wakes() -> Result<(), JsValue> {
    let document = document()?;
    container(&document, "unmount-host")?;
    let mounted = App::new()
        .window(
            WindowOptions::default()
                .title("unmount")
                .canvas("unmount-host"),
            timed_title("too late"),
        )
        .mount()
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    until("the title", || document.title() == "unmount").await?;
    drop(mounted);
    TimeoutFuture::new(60).await;
    assert_eq!(document.title(), "unmount");
    Ok(())
}

#[wasm_bindgen(inline_js = "
export function switch_away_and_back() {
    Object.defineProperty(document, 'hasFocus', {value: () => false, configurable: true});
    try {
        window.dispatchEvent(new Event('blur'));
    } finally {
        delete document.hasFocus;
        window.dispatchEvent(new Event('focus'));
    }
}
export function timers_on_hide() {
    const timeout = window.setTimeout;
    let timers = 0;
    Object.defineProperty(document, 'hidden', {value: true, configurable: true});
    try {
        window.setTimeout = (...args) => { ++timers; return timeout.apply(window, args); };
        document.dispatchEvent(new Event('visibilitychange'));
    } finally {
        window.setTimeout = timeout;
        delete document.hidden;
        document.dispatchEvent(new Event('visibilitychange'));
    }
    return timers;
}")]
extern "C" {
    fn switch_away_and_back();
    fn timers_on_hide() -> u32;
}

fn timed_title(title: &'static str) -> impl FnOnce() -> rouge::core::Div {
    move || {
        let window = window_handle();
        spawn(async move {
            sleep(Duration::from_millis(30)).await;
            window.set_title(title);
        });
        div().size_full()
    }
}

#[wasm_bindgen_test]
async fn touch_editor_exposes_native_selection_and_pastes_over_it() -> Result<(), JsValue> {
    let document = document()?;
    let container = container(&document, "touch-editor")?;
    let mounted = App::new()
        .window(
            WindowOptions::default()
                .title("touch")
                .canvas("touch-editor"),
            || {
                let value = signal(String::new());
                let window = window_handle();
                effect(move || window.set_title(format!("touch{}", value.get())));
                div().size_full().child(div().h(40.0)).child(
                    editable(value)
                        .multiline()
                        .native_touch_input()
                        .w_full()
                        .h(40.0),
                )
            },
        )
        .mount()
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    let canvas = drawn(&document, &container, "touch").await?;
    let rect = canvas.get_bounding_client_rect();
    let target =
        || document.element_from_point(rect.left() as f32 + 30.0, rect.top() as f32 + 55.0);
    assert_eq!(target(), Some(canvas.clone().into()));
    tap(&canvas)?;
    until("touch target", || {
        target().is_some_and(|el| el.tag_name() == "TEXTAREA")
    })
    .await?;
    let field = target()
        .ok_or("missing input")?
        .dyn_into::<HtmlTextAreaElement>()?;
    let menu = Event::new("contextmenu")?;
    menu.init_event_with_bubbles_and_cancelable("contextmenu", true, true);
    assert!(field.dispatch_event(&menu)?);
    field.focus()?;
    let clipboard = |name: &str, text: &str| -> Result<String, JsValue> {
        let init = ClipboardEventInit::new();
        init.set_cancelable(true);
        init.set_clipboard_data(Some(&DataTransfer::new()?));
        let event = ClipboardEvent::new_with_event_init_dict(name, &init)?;
        let data = event.clipboard_data().ok_or("no data")?;
        data.set_data("text/plain", text)?;
        field.dispatch_event(&event)?;
        assert!(event.default_prevented());
        data.get_data("text/plain")
    };
    clipboard("paste", "😀 hello")?;
    until("paste into empty field", || field.value() == "😀 hello").await?;
    field.set_selection_range(3, 8)?;
    assert_eq!(clipboard("copy", "")?, "hello");
    clipboard("paste", "world\nnext")?;
    until("selection replacement", || {
        document.title() == "touch😀 world next" && field.value() == "😀 world\nnext"
    })
    .await?;
    field.set_selection_range(0, 2)?;
    assert_eq!(clipboard("cut", "")?, "😀");
    until("cut", || field.value() == " world\nnext").await?;
    field.set_value("typed");
    field.dispatch_event(&Event::new("input")?)?;
    until("native input", || document.title() == "touchtyped").await?;
    click(&canvas)?;
    until("pointer mode", || target() == Some(canvas.clone().into())).await?;
    drop(mounted);
    container.remove();
    Ok(())
}
