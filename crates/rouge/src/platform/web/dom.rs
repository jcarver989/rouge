use crate::app::AppError;
use js_sys::{Error as JsError, Reflect};
use rouge_core::{Appearance, InputKind, KeyConvention, Modifiers};
use rouge_render::Edges;
use std::panic::{PanicHookInfo, set_hook};
use std::sync::Once;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    AddEventListenerOptions, Document, DomRect, Element, Event, EventTarget, HtmlCanvasElement,
    HtmlElement, HtmlTextAreaElement, InputEvent, MediaQueryList, Window, console, window,
};

const KEYBOARD_SLACK: f32 = 1.0;
const CANVAS_STYLE: &str = "display:block;touch-action:none;outline:none;\
    -webkit-tap-highlight-color:transparent;user-select:none;-webkit-user-select:none;";
const PAGE_STYLE: &str = "position:fixed;inset:0;width:100%;height:100%;";
pub(super) const INPUT_STYLE: &str = "position:fixed;left:0;top:0;opacity:0;pointer-events:none;\
    width:1px;height:1px;padding:0;border:0;resize:none;font-size:16px;";
const PROBE_STYLE: &str = "position:fixed;left:0;top:0;width:0;height:0;visibility:hidden;\
    pointer-events:none;padding:env(safe-area-inset-top) env(safe-area-inset-right) \
    env(safe-area-inset-bottom) env(safe-area-inset-left);";

impl From<JsValue> for AppError {
    fn from(value: JsValue) -> Self {
        AppError::Browser(
            value
                .as_string()
                .or_else(|| {
                    value
                        .dyn_ref::<JsError>()
                        .map(|error| String::from(error.message()))
                })
                .unwrap_or_else(|| format!("{value:?}")),
        )
    }
}

pub(super) struct Listener {
    target: EventTarget,
    names: &'static [&'static str],
    closure: Closure<dyn FnMut(Event)>,
}

impl Listener {
    pub(super) fn new(
        target: EventTarget,
        names: &'static [&'static str],
        handle: impl FnMut(Event) + 'static,
    ) -> Result<Listener, AppError> {
        let listener = Listener {
            target,
            names,
            closure: Closure::new(handle),
        };
        let options = AddEventListenerOptions::new();
        options.set_passive(false);
        for name in names {
            listener
                .target
                .add_event_listener_with_callback_and_add_event_listener_options(
                    name,
                    listener.closure.as_ref().unchecked_ref(),
                    &options,
                )?;
        }
        Ok(listener)
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        for name in self.names {
            let _ = self
                .target
                .remove_event_listener_with_callback(name, self.closure.as_ref().unchecked_ref());
        }
    }
}

pub(super) fn insets(window: &Window, probe: &Element, rect: &DomRect) -> (Edges, f32) {
    let page = (
        pixels(&window.inner_width()),
        pixels(&window.inner_height()),
    );
    let style = window.get_computed_style(probe).ok().flatten();
    let padding = |side: &str| {
        let value = style
            .as_ref()
            .and_then(|style| style.get_property_value(side).ok());
        value.map_or(0.0, |value| length(&value))
    };
    let reach = |inset: f64, gap: f64| (inset - gap).max(0.0) as f32;
    let safe = Edges {
        top: reach(padding("padding-top"), rect.top()),
        right: reach(padding("padding-right"), page.0 - rect.right()),
        bottom: reach(padding("padding-bottom"), page.1 - rect.bottom()),
        left: reach(padding("padding-left"), rect.left()),
    };
    let shown = visual_viewport(window).map_or(page.1, |(top, height)| top + height);
    let keyboard = reach(rect.bottom().min(page.1), shown);
    let keyboard = if keyboard > KEYBOARD_SLACK {
        keyboard
    } else {
        0.0
    };
    (safe, keyboard)
}

pub(super) fn route(window: &Window, path_routing: bool) -> String {
    if path_routing {
        return window.location().pathname().unwrap_or_default();
    }
    window
        .location()
        .hash()
        .map_or_default(|hash| hash.trim_start_matches('#').to_owned())
}

pub(super) fn canvas(document: &Document, id: Option<&str>) -> Result<HtmlCanvasElement, AppError> {
    let parent = id
        .map(|id| {
            document
                .get_element_by_id(id)
                .ok_or_else(|| AppError::Browser(format!("no element with id `{id}`")))
        })
        .transpose()?;
    if let Some(canvas) = parent
        .as_ref()
        .and_then(|element| element.dyn_ref::<HtmlCanvasElement>())
    {
        let style = canvas.style();
        style.set_css_text(&format!("{CANVAS_STYLE}{}", style.css_text()));
        return Ok(canvas.clone());
    }
    let canvas = document
        .create_element("canvas")?
        .dyn_into::<HtmlCanvasElement>()
        .map_err(JsValue::from)?;
    let (parent, size) = match parent {
        Some(parent) => (parent, "width:100%;height:100%;"),
        None => (body(document)?.into(), PAGE_STYLE),
    };
    canvas.set_attribute("style", &format!("{CANVAS_STYLE}{size}"))?;
    parent.append_child(&canvas)?;
    Ok(canvas)
}

pub(super) fn textarea(document: &Document) -> Result<HtmlTextAreaElement, AppError> {
    let input = document
        .create_element("textarea")?
        .dyn_into::<HtmlTextAreaElement>()
        .map_err(JsValue::from)?;
    for (name, value) in [
        ("aria-label", "Text input"),
        ("autocapitalize", "off"),
        ("autocomplete", "off"),
        ("autocorrect", "off"),
        ("spellcheck", "false"),
        ("style", INPUT_STYLE),
    ] {
        input.set_attribute(name, value)?;
    }
    input.set_tab_index(-1);
    body(document)?.append_child(&input)?;
    Ok(input)
}

fn body(document: &Document) -> Result<HtmlElement, AppError> {
    document.body().ok_or_else(|| missing("body"))
}

pub(super) fn missing(what: &str) -> AppError {
    AppError::Browser(format!("no browser {what}"))
}

pub(super) fn physical(width: f64, height: f64, scale: f64) -> (u32, u32) {
    (
        (width * scale).round() as u32,
        (height * scale).round() as u32,
    )
}

pub(super) fn field(target: &JsValue, name: &str) -> JsValue {
    Reflect::get(target, &name.into()).unwrap_or_default()
}

pub(super) fn inserts(event: &InputEvent) -> bool {
    matches!(
        event.input_type().as_str(),
        "insertText" | "insertReplacementText"
    )
}

pub(super) fn color_scheme(window: &Window) -> Option<MediaQueryList> {
    window
        .match_media("(prefers-color-scheme: dark)")
        .ok()
        .flatten()
}

pub(super) fn appearance(window: &Window) -> Appearance {
    if color_scheme(window).is_some_and(|query| query.matches()) {
        Appearance::Dark
    } else {
        Appearance::Light
    }
}

pub(super) fn coarse_pointer(window: &Window) -> Option<MediaQueryList> {
    window.match_media("(pointer: coarse)").ok().flatten()
}

fn visual_viewport(window: &Window) -> Option<(f64, f64)> {
    let viewport = field(window, "visualViewport");
    let read = |name: &str| field(&viewport, name).as_f64();
    read("offsetTop").zip(read("height"))
}

fn pixels(value: &Result<JsValue, JsValue>) -> f64 {
    value.as_ref().ok().and_then(JsValue::as_f64).unwrap_or(0.0)
}

fn length(value: &str) -> f64 {
    value.trim().trim_end_matches("px").parse().unwrap_or(0.0)
}

pub(super) fn probe(document: &Document) -> Result<Element, AppError> {
    let probe = document.create_element("div")?;
    probe.set_attribute("aria-hidden", "true")?;
    probe.set_attribute("style", PROBE_STYLE)?;
    body(document)?.append_child(&probe)?;
    Ok(probe)
}

pub(super) fn input_kind(window: &Window) -> InputKind {
    if coarse_pointer(window).is_some_and(|query| query.matches()) {
        InputKind::Touch
    } else {
        InputKind::Pointer
    }
}

pub(super) fn convention(window: &Window) -> KeyConvention {
    if is_apple(&platform_name(window)) {
        KeyConvention::Apple
    } else {
        KeyConvention::Standard
    }
}

pub(super) fn is_mac(platform: &str) -> bool {
    platform.starts_with("Mac") || platform == "macOS"
}

pub(super) fn is_apple(platform: &str) -> bool {
    is_mac(platform) || platform.starts_with("iP")
}

pub(super) fn platform_name(window: &Window) -> String {
    let navigator = window.navigator();
    field(&field(&navigator, "userAgentData"), "platform")
        .as_string()
        .or_else(|| navigator.platform().ok())
        .unwrap_or_default()
}

pub(super) fn modifiers(event: &JsValue) -> Modifiers {
    let flag = |name: &str| field(event, name).as_bool().unwrap_or_default();
    Modifiers {
        ctrl: flag("ctrlKey"),
        alt: flag("altKey"),
        shift: flag("shiftKey"),
        meta: flag("metaKey"),
        command: false,
    }
}

pub(super) fn report_panics() {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| set_hook(Box::new(report_panic)));
}

fn report_panic(info: &PanicHookInfo<'_>) {
    console::error_1(&JsError::new(&format!("rouge: {info}")));
}

pub(super) fn report(canvas: Option<&str>, error: &AppError) {
    console::error_1(&format!("rouge: {error}").into());
    let Some(document) = window().and_then(|window| window.document()) else {
        return;
    };
    let Ok(message) = document.create_element("p") else {
        return;
    };
    message.set_text_content(Some(&format!("This app could not start: {error}")));
    let _ = message.set_attribute("role", "alert");
    let parent = canvas
        .and_then(|id| document.get_element_by_id(id))
        .and_then(|element| element.parent_element())
        .or_else(|| document.body().map(Element::from));
    if let Some(parent) = parent {
        let _ = parent.append_child(&message);
    }
}
