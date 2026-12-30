use super::SystemEngine;
use super::shared::document::document;
use crate::content::WebContent;
use crate::engine::{
    EnginePage, PageCommand, Placement, WebEngine, WebViewEvent, WebViewEvents, WebViewOptions,
};
use crate::error::WebViewError;
use crate::video::{VideoEngine, VideoFormat};
use gloo_events::EventListener;
use js_sys::{Array, JSON, Uint8Array};
use rouge_core::{SurfaceError, SurfaceStatus};
use rouge_reactive::{ReadSignal, SignalSender, effect, on_cleanup};
use std::cell::Cell;
use std::mem::DropGuard;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Blob, BlobPropertyBag, HtmlVideoElement, KeyboardEvent, Url};
use web_sys::{Event, HtmlCanvasElement, HtmlElement, HtmlIFrameElement, MessageEvent, Window};

const CONTAINER_STYLE: &str = "position:fixed;overflow:hidden;display:none;margin:0;padding:0;";
const FRAME_STYLE: &str =
    "position:absolute;border:0;margin:0;padding:0;transform-origin:0 0;background:#fff;";
const SANDBOX: &str = "allow-scripts allow-forms allow-popups allow-modals allow-downloads";
const PAGE_OPACITY: &str = "--rouge-page-opacity";
const RELAYOUT_EVENTS: [&str; 2] = ["resize", "scroll"];

#[wasm_bindgen(module = "/src/platform/web/sandbox.js")]
extern "C" {
    fn sandbox(frame: &HtmlIFrameElement, html: &str, script: &str) -> String;
    fn disconnect(frame: &HtmlIFrameElement);
    fn post(frame: &HtmlIFrameElement, text: &str);
}

type Host = (HtmlCanvasElement, Option<HtmlElement>);

impl VideoEngine for SystemEngine<Host> {
    fn mount_video(
        &self,
        bytes: Arc<[u8]>,
        format: VideoFormat,
        autoplay: bool,
        placement: ReadSignal<Placement>,
        status: SignalSender<SurfaceStatus>,
        dismiss: SignalSender<bool>,
    ) {
        let Ok(url) = create_video_url(&bytes, format) else {
            return report_video_failure(&status, "could not create video source");
        };
        let url = DropGuard::new(url, |url| {
            let _ = Url::revoke_object_url(&url);
        });
        let Ok((dom, mut listeners)) = Dom::<HtmlVideoElement>::mount(&self.0, "video") else {
            return report_video_failure(&status, "could not mount video");
        };
        listeners.extend(dom.listen_for_video_events(status, dismiss));
        dom.configure_video(&url, autoplay);
        dom.track_video_placement(placement);
        on_cleanup(move || {
            drop(listeners);
            dom.release_video();
            drop(url);
        });
    }

    fn beneath(&self) -> bool {
        self.0.1.is_some()
    }
}

fn report_video_failure(status: &SignalSender<SurfaceStatus>, message: &str) {
    status.set(SurfaceStatus::Failed(SurfaceError::Producer(
        message.to_owned(),
    )));
}

fn create_video_url(bytes: &[u8], format: VideoFormat) -> Result<String, JsValue> {
    let options = BlobPropertyBag::new();
    options.set_type(format.as_mime());
    let parts = Array::of1(&Uint8Array::from(bytes));
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
    Url::create_object_url_with_blob(&blob)
}

impl Dom<HtmlVideoElement> {
    fn configure_video(&self, url: &str, autoplay: bool) {
        let _ = self.container.style().set_property("contain", "paint");
        self.frame.set_controls(true);
        self.frame.set_autoplay(autoplay);
        let _ = self.frame.set_attribute("playsinline", "");
        let _ = self.frame.style().set_property("background", "black");
        self.frame.set_src(url);
    }

    fn listen_for_video_events(
        &self,
        status: SignalSender<SurfaceStatus>,
        dismiss: SignalSender<bool>,
    ) -> [EventListener; 3] {
        let ready = status.clone();
        [
            EventListener::once(&self.frame, "loadeddata", move |_| {
                ready.set(SurfaceStatus::Live)
            }),
            EventListener::once(&self.frame, "error", move |_| {
                report_video_failure(&status, "video decoding failed")
            }),
            EventListener::new(&self.frame, "keydown", move |event| {
                if let Some(key) = event.dyn_ref::<KeyboardEvent>()
                    && key.key() == "Escape"
                    && web_sys::window()
                        .and_then(|w| w.document())
                        .and_then(|d| d.fullscreen_element())
                        .is_none()
                {
                    dismiss.set(true);
                }
            }),
        ]
    }

    fn track_video_placement(self: &Rc<Self>, placement: ReadSignal<Placement>) {
        let shown = self.clone();
        effect(move || {
            shown.placement.set(placement.get());
            shown.lay_out();
            let style = shown.container.style();
            if let Ok(radius) = style.get_property_value("border-radius") {
                let _ = style.set_property("clip-path", &format!("inset(0 round {radius})"));
            }
        });
    }

    fn release_video(&self) {
        let _ = self.frame.pause();
        let _ = self.frame.remove_attribute("src");
        self.frame.load();
        self.container.remove();
        let _ = self.canvas.focus();
    }
}

impl WebEngine for SystemEngine<Host> {
    fn open(
        &self,
        options: WebViewOptions,
        events: WebViewEvents,
    ) -> Result<Box<dyn EnginePage>, WebViewError> {
        let script = options
            .content_script
            .filter(|_| options.allow_sandbox_fallback);
        Page::open(&self.0, script, events)
            .map(|page| Box::new(page) as Box<dyn EnginePage>)
            .map_err(|error| WebViewError::Create(format!("{error:?}")))
    }

    fn beneath(&self) -> bool {
        self.0.1.is_some()
    }
}

struct Dom<T = HtmlIFrameElement> {
    canvas: HtmlCanvasElement,
    container: HtmlElement,
    frame: T,
    placement: Cell<Placement>,
    connected: Cell<bool>,
}

impl<T: AsRef<HtmlElement>> Dom<T> {
    fn mount((canvas, layer): &Host, tag: &str) -> Result<(Rc<Self>, Vec<EventListener>), JsValue>
    where
        T: JsCast + 'static,
    {
        let window = web_sys::window().ok_or("no window")?;
        let document = window.document().ok_or("no document")?;
        let container: HtmlElement = document.create_element("div")?.dyn_into()?;
        container.set_attribute("style", CONTAINER_STYLE)?;
        let frame: T = document.create_element(tag)?.dyn_into()?;
        let element: &HtmlElement = frame.as_ref();
        element.set_attribute("style", FRAME_STYLE)?;
        container.append_child(element)?;
        let parent = layer
            .clone()
            .map(Into::into)
            .or_else(|| canvas.parent_element())
            .or_else(|| document.body().map(Into::into))
            .ok_or("the canvas is not in the document")?;
        let dom = Rc::new(Dom {
            canvas: canvas.clone(),
            container,
            frame,
            placement: Cell::new(Placement::default()),
            connected: Cell::new(false),
        });
        let listeners: Vec<EventListener> = RELAYOUT_EVENTS
            .into_iter()
            .map(|name| {
                let dom = dom.clone();
                EventListener::new(&window, name, move |_| dom.lay_out())
            })
            .collect();
        parent.append_child(&dom.container)?;
        Ok((dom, listeners))
    }

    fn lay_out(&self) {
        let style = self.container.style();
        let Some(layout) = self.placement.get().layout(1.0) else {
            let _ = style.set_property("display", "none");
            return;
        };
        let origin = self.canvas.get_bounding_client_rect();
        let (clip, page, corners) = (layout.clip, layout.page, layout.corners);
        let unzoomed = layout.unzoomed;
        let pointer = if layout.interactive { "auto" } else { "none" };
        let pixels = |value: f64| format!("{value}px");
        let container = [
            ("display", "block".to_owned()),
            ("left", pixels(origin.left() + f64::from(clip.origin.x))),
            ("top", pixels(origin.top() + f64::from(clip.origin.y))),
            ("width", pixels(f64::from(clip.size.width))),
            ("height", pixels(f64::from(clip.size.height))),
            ("pointer-events", pointer.to_owned()),
            (
                "border-radius",
                format!(
                    "{}px {}px {}px {}px",
                    corners.top_left, corners.top_right, corners.bottom_right, corners.bottom_left
                ),
            ),
        ];
        for (property, value) in container {
            let _ = style.set_property(property, &value);
        }
        let inner = [
            ("left", pixels(f64::from(page.origin.x))),
            ("top", pixels(f64::from(page.origin.y))),
            ("width", pixels(f64::from(unzoomed.width))),
            ("height", pixels(f64::from(unzoomed.height))),
            ("transform", format!("scale({})", layout.zoom)),
            ("pointer-events", pointer.to_owned()),
        ];
        let style = self.frame.as_ref().style();
        for (property, value) in inner {
            let _ = style.set_property(property, &value);
        }
    }
}

struct Page {
    dom: Rc<Dom>,
    events: WebViewEvents,
    content: Option<WebContent>,
    script: Option<String>,
    _listeners: Vec<EventListener>,
}

impl Page {
    fn open(host: &Host, script: Option<String>, events: WebViewEvents) -> Result<Self, JsValue> {
        let window = web_sys::window().ok_or("no window")?;
        let (dom, mut listeners) = Dom::<HtmlIFrameElement>::mount(host, "iframe")?;
        let loaded = events.clone();
        let target = dom.clone();
        listeners.push(EventListener::new(&dom.frame, "load", move |_| {
            if target.connected.take() {
                loaded.send(WebViewEvent::SandboxConnected(false));
            }
            loaded.send(WebViewEvent::Progress(1.0));
            loaded.send(WebViewEvent::Loading(false));
        }));
        let (messages, source) = (events.clone(), dom.clone());
        if script.is_some() {
            listeners.push(EventListener::new(&dom.frame, "message", move |event| {
                if let Some(text) = event
                    .dyn_ref::<MessageEvent>()
                    .and_then(|event| event.data().as_string())
                {
                    if !source.connected.replace(true) {
                        messages.send(WebViewEvent::SandboxConnected(true));
                    }
                    messages.send(WebViewEvent::Message(text));
                }
            }));
        } else {
            listeners.push(EventListener::new(&window, "message", move |event| {
                if let Some(text) = message_from(&source.frame, event) {
                    messages.send(WebViewEvent::Message(text));
                }
            }));
        }
        Ok(Page {
            dom,
            events,
            content: None,
            script,
            _listeners: listeners,
        })
    }

    fn show(&self, content: &WebContent) {
        let frame = &self.dom.frame;
        disconnect(frame);
        self.events.send(WebViewEvent::Progress(0.0));
        self.events.send(WebViewEvent::Loading(true));
        match content {
            WebContent::Url(url) => {
                let _ = frame.remove_attribute("srcdoc");
                let _ = frame.remove_attribute("sandbox");
                frame.set_src(url);
                self.events.send(WebViewEvent::Url(url.clone()));
            }
            WebContent::Html { html, base_url } => {
                let _ = frame.remove_attribute("src");
                let _ = frame.set_attribute("sandbox", SANDBOX);
                let mut html = document(html, base_url.as_deref());
                if let Some(script) = &self.script {
                    html = sandbox(frame, &html, script);
                }
                frame.set_srcdoc(&html);
                self.events
                    .send(WebViewEvent::Url(base_url.clone().unwrap_or_default()));
            }
        }
    }
}

fn message_from(frame: &HtmlIFrameElement, event: &Event) -> Option<String> {
    let event = event.dyn_ref::<MessageEvent>()?;
    let (source, window) = (event.source()?, frame.content_window()?);
    if JsValue::from(source) != JsValue::from(window) {
        return None;
    }
    let data = event.data();
    data.as_string().or_else(|| {
        JSON::stringify(&data)
            .ok()
            .and_then(|text| text.as_string())
    })
}

impl EnginePage for Page {
    fn apply(&mut self, command: PageCommand) {
        match command {
            PageCommand::Load(content) => {
                self.show(&content);
                self.content = Some(content);
            }
            PageCommand::Place(placement) => {
                let _ = (self.dom.container.style()).set_property(
                    "opacity",
                    &format!("var({PAGE_OPACITY}, {})", placement.opacity),
                );
                self.dom.container.set_inert(!placement.interactive);
                self.dom.placement.set(placement);
                self.dom.lay_out();
            }
            PageCommand::Reload => {
                if let Some(content) = &self.content {
                    self.show(content);
                }
            }
            PageCommand::Post(message) if self.script.is_some() => post(&self.dom.frame, &message),
            PageCommand::Post(message) => {
                if let Some(window) = self.dom.frame.content_window() {
                    let _ = Window::post_message(&window, &JsValue::from_str(&message), "*");
                }
            }
            PageCommand::Focus => drop(self.dom.frame.focus()),
            PageCommand::PostToScript(_)
            | PageCommand::Stop
            | PageCommand::Back
            | PageCommand::Forward => {}
        }
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        disconnect(&self.dom.frame);
        self.dom.container.remove();
    }
}
