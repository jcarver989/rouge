use super::Transport;
use super::host::{fallback, wake};
use crate::compositing::Compositing;
use js_sys::Uint8Array;
use postcard::{from_bytes, to_allocvec};
use rouge_core::{Commit, CompositorEvent, Message, WindowId};
use rouge_render::Warmup;
use std::sync::mpsc::{Receiver, channel};
use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, HtmlElement};
use web_time::Instant;
use wgpu::Backends;

#[wasm_bindgen(module = "/src/platform/web/worker.js")]
extern "C" {
    type Connection;
    #[wasm_bindgen(catch)]
    async fn start(
        url: &str,
        input: &HtmlCanvasElement,
        backends: u32,
        warmup: Vec<u8>,
        profile: bool,
        deliver: &Closure<dyn FnMut(JsValue)>,
    ) -> Result<Connection, JsValue>;
    #[wasm_bindgen(method, getter)]
    fn limit(this: &Connection) -> u32;
    #[wasm_bindgen(method, getter)]
    fn layer(this: &Connection) -> HtmlElement;
    #[wasm_bindgen(method, catch)]
    fn send(this: &Connection, bytes: Vec<u8>) -> Result<(), JsValue>;
    #[wasm_bindgen(method)]
    fn stop(this: &Connection);
}

pub(crate) struct Worker {
    id: u64,
    warmup: Warmup,
    connection: Connection,
    messages: Receiver<Message>,
    pub(crate) surfaces: Option<Message>,
    _deliver: Closure<dyn FnMut(JsValue)>,
}

impl Worker {
    pub(super) async fn open(
        id: u64,
        url: &str,
        canvas: &HtmlCanvasElement,
        backends: Backends,
        warmup: &Warmup,
        profile: bool,
    ) -> Result<(Compositing, u32, HtmlElement), JsValue> {
        let (sender, messages) = channel();
        let (reply, events) = channel();
        let deliver = Closure::new(move |data: JsValue| {
            let bytes = data.dyn_into::<Uint8Array>().ok();
            let Some(frame) = bytes.and_then(|bytes| from_bytes(&bytes.to_vec()).ok()) else {
                return fallback(id);
            };
            let _ = reply.send((WindowId(0), CompositorEvent::Presented(frame)));
            wake(id);
        });
        let shaders = to_allocvec(warmup).map_err(JsError::from)?;
        let epoch = Instant::now();
        let connection = start(url, canvas, backends.bits(), shaders, profile, &deliver).await?;
        let (limit, layer) = (connection.limit(), connection.layer());
        let worker = Self {
            id,
            warmup: warmup.clone(),
            connection,
            messages,
            surfaces: None,
            _deliver: deliver,
        };
        let compositor = Compositing {
            messages: sender,
            events,
            epoch,
            transport: Transport::Worker(Box::new(worker)),
        };
        Ok((compositor, limit, layer))
    }

    pub(crate) fn flush(&mut self) {
        for message in self.messages.try_iter() {
            let Message::Commit(window, mut commit) = message else {
                continue;
            };
            if let Some(surfaces) = commit.take_surfaces() {
                self.surfaces = Some(Message::Commit(window, surfaces));
                return fallback(self.id);
            }
            commit.index_shaders(&self.warmup);
            if self.post(&commit).is_err() {
                return fallback(self.id);
            }
        }
    }

    fn post(&self, commit: &Commit) -> Result<(), JsValue> {
        let bytes = to_allocvec(commit).map_err(JsError::from)?;
        self.connection.send(bytes)
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.connection.stop();
    }
}
