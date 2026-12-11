use super::{Clicked, Notification, Notifier, Permission, Requested};
use crate::platform::warn;
use std::cell::Cell;
use std::rc::Rc;
use tokio::sync::oneshot::channel;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Notification as Native, NotificationOptions, NotificationPermission};

pub(super) struct System;

impl System {
    pub(super) fn new() -> Self {
        System
    }
}

impl Notifier for System {
    fn show(&self, notification: &Notification) -> Clicked {
        let title = notification.title().to_owned();
        let body = notification.body().to_owned();
        let tag = notification.tag_name().map(str::to_owned);
        let clickable = notification.clickable();
        Box::pin(async move {
            match show(&title, &body, tag.as_deref(), clickable).await {
                Ok(clicked) => clicked,
                Err(error) => {
                    warn(&format!("failed to show a notification: {error:?}"));
                    false
                }
            }
        })
    }

    fn permission(&self) -> Permission {
        match is_supported().then(Native::permission) {
            Some(NotificationPermission::Granted) => Permission::Granted,
            Some(NotificationPermission::Default) => Permission::Prompt,
            _ => Permission::Denied,
        }
    }

    fn request_permission(&self) -> Requested {
        let requested = is_supported().then(Native::request_permission);
        Box::pin(async move {
            if let Some(Ok(requested)) = requested {
                let _ = JsFuture::from(requested).await;
            }
            System.permission()
        })
    }
}

fn is_supported() -> bool {
    js_sys::Reflect::has(&js_sys::global(), &JsValue::from_str("Notification")).unwrap_or(false)
}

async fn show(
    title: &str,
    body: &str,
    tag: Option<&str>,
    clickable: bool,
) -> Result<bool, JsValue> {
    if System.permission() != Permission::Granted {
        return Err("notifications are not allowed for this page".into());
    }
    let options = NotificationOptions::new();
    options.set_body(body);
    if let Some(tag) = tag {
        options.set_tag(tag);
        options.set_renotify(true);
    }
    let native = Native::new_with_options(title, &options)?;
    if !clickable {
        return Ok(false);
    }
    let (click, clicked) = channel();
    let click = Rc::new(Cell::new(Some(click)));
    let closed = click.clone();
    let on_click = Closure::once_into_js(move || {
        if let Some(window) = web_sys::window() {
            let _ = window.focus();
        }
        if let Some(click) = click.take() {
            let _ = click.send(());
        }
    });
    let on_close = Closure::once_into_js(move || drop(closed.take()));
    native.set_onclick(Some(on_click.unchecked_ref()));
    native.set_onclose(Some(on_close.unchecked_ref()));
    let clicked = clicked.await.is_ok();
    native.close();
    Ok(clicked)
}
