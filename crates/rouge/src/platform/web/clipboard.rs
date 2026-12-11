use super::files::read;
use rouge_core::{Clipboard, ClipboardMedia, PasteRequest};
use rouge_reactive::spawn;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen_futures::JsFuture;
use web_sys::File;

#[derive(Clone, Default)]
pub(crate) struct WebClipboard(Rc<RefCell<Exchange>>);

pub(crate) struct Pasted {
    pub(crate) text: String,
    pub(crate) files: Vec<File>,
}

#[derive(Default)]
struct Exchange {
    pasted: Option<Pasted>,
    copied: Option<String>,
    capturing: bool,
}

impl WebClipboard {
    pub(crate) fn paste_from(&self, pasted: Pasted, paste: impl FnOnce() -> bool) -> bool {
        self.0.borrow_mut().pasted = Some(pasted);
        let handled = paste();
        self.0.borrow_mut().pasted = None;
        handled
    }

    pub(crate) fn copy_into(&self, copy: impl FnOnce() -> bool) -> Option<String> {
        self.0.borrow_mut().capturing = true;
        copy();
        let mut exchange = self.0.borrow_mut();
        exchange.capturing = false;
        exchange.copied.take()
    }
}

impl Clipboard for WebClipboard {
    fn write(&mut self, text: &str) {
        let mut exchange = self.0.borrow_mut();
        if exchange.capturing {
            exchange.copied = Some(text.to_owned());
            return;
        }
        let Some(clipboard) = web_sys::window().map(|window| window.navigator().clipboard()) else {
            return;
        };
        let written = JsFuture::from(clipboard.write_text(text));
        spawn(async move {
            if let Err(error) = written.await {
                web_sys::console::warn_1(&error);
            }
        });
    }

    fn read(&mut self, request: PasteRequest) {
        if let Some(Pasted { text, files }) = self.0.borrow_mut().pasted.take() {
            if files.is_empty() || !request.wants_media() {
                request.text(text);
            } else {
                spawn(async move { request.media(ClipboardMedia::Files(read(files).await)) });
            }
            return;
        }
        let Some(clipboard) = web_sys::window().map(|window| window.navigator().clipboard()) else {
            return;
        };
        let read = JsFuture::from(clipboard.read_text());
        spawn(async move {
            match read.await {
                Ok(text) => {
                    if let Some(text) = text.as_string() {
                        request.text(text);
                    }
                }
                Err(error) => web_sys::console::warn_1(&error),
            }
        });
    }
}
