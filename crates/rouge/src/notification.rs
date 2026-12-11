cfg_select! {
    target_os = "linux" => {
        #[path = "notification/linux.rs"]
        mod backend;
    }
    target_os = "macos" => {
        #[path = "notification/macos.rs"]
        mod backend;
    }
    target_arch = "wasm32" => {
        #[path = "notification/web.rs"]
        mod backend;
    }
    _ => {
        #[path = "notification/unsupported.rs"]
        mod backend;
    }
}

use crate::platform::warn;
use rouge_core::WindowHandle;
use rouge_reactive::{provide_context, spawn, use_context};
use std::cell::{Cell, RefCell};
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::future::{Future, ready};
use std::pin::Pin;
use std::rc::Rc;
use tokio::sync::oneshot::{Sender, channel};

pub type Clicked = Pin<Box<dyn Future<Output = bool>>>;

pub type Requested = Pin<Box<dyn Future<Output = Permission>>>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Permission {
    #[default]
    Granted,
    Prompt,
    Denied,
}

pub trait Notifier {
    fn show(&self, notification: &Notification) -> Clicked;

    fn permission(&self) -> Permission {
        Permission::Granted
    }

    fn request_permission(&self) -> Requested {
        Box::pin(ready(self.permission()))
    }
}

pub struct Notification {
    title: String,
    body: String,
    tag: Option<String>,
    on_click: Option<Box<dyn FnOnce()>>,
}

impl Notification {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Notification {
            title: title.into(),
            body: body.into(),
            tag: None,
            on_click: None,
        }
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    pub fn on_click(mut self, on_click: impl FnOnce() + 'static) -> Self {
        self.on_click = Some(Box::new(on_click));
        self
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn body(&self) -> &str {
        &self.body
    }

    pub fn tag_name(&self) -> Option<&str> {
        self.tag.as_deref()
    }

    pub fn clickable(&self) -> bool {
        self.on_click.is_some()
    }
}

impl Debug for Notification {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Notification")
            .field("title", &self.title)
            .field("body", &self.body)
            .field("tag", &self.tag)
            .field("clickable", &self.clickable())
            .finish_non_exhaustive()
    }
}

pub fn provide_notifier(notifier: Rc<dyn Notifier>) {
    provide_context(notifier);
}

pub fn notify(notification: Notification) {
    let Some(notifier) = use_context::<Rc<dyn Notifier>>() else {
        warn("notify: no notifier was provided, so the notification was dropped");
        return;
    };
    let clicked = notifier.show(&notification);
    let window = use_context::<WindowHandle>();
    let on_click = notification.on_click;
    spawn(async move {
        if clicked.await
            && let Some(on_click) = on_click
        {
            if let Some(window) = window {
                window.focus();
            }
            on_click();
        }
    });
}

pub fn notification_permission() -> Permission {
    use_context::<Rc<dyn Notifier>>().map_or(Permission::Denied, |notifier| notifier.permission())
}

pub fn request_notification_permission() -> Requested {
    match use_context::<Rc<dyn Notifier>>() {
        Some(notifier) => notifier.request_permission(),
        None => Box::pin(ready(Permission::Denied)),
    }
}

pub(crate) fn provide_system_notifier() {
    if use_context::<Rc<dyn Notifier>>().is_none() {
        provide_notifier(Rc::new(backend::System::new()));
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub title: String,
    pub body: String,
    pub tag: Option<String>,
}

struct Posted {
    shown: Shown,
    click: Option<Sender<()>>,
}

#[derive(Clone, Default)]
pub struct MemoryNotifier {
    posted: Rc<RefCell<Vec<Posted>>>,
    permission: Rc<Cell<Permission>>,
}

impl MemoryNotifier {
    pub fn with_permission(permission: Permission) -> Self {
        let notifier = Self::default();
        notifier.permission.set(permission);
        notifier
    }

    pub fn shown(&self) -> Vec<Shown> {
        self.posted
            .borrow()
            .iter()
            .map(|posted| posted.shown.clone())
            .collect()
    }

    pub fn click(&self, index: usize) -> bool {
        let click = self
            .posted
            .borrow_mut()
            .get_mut(index)
            .and_then(|posted| posted.click.take());
        click.is_some_and(|click| click.send(()).is_ok())
    }
}

impl Notifier for MemoryNotifier {
    fn show(&self, notification: &Notification) -> Clicked {
        if self.permission() != Permission::Granted {
            return Box::pin(ready(false));
        }
        let shown = Shown {
            title: notification.title.clone(),
            body: notification.body.clone(),
            tag: notification.tag.clone(),
        };
        let (click, clicked) = channel();
        self.posted.borrow_mut().push(Posted {
            shown,
            click: Some(click),
        });
        Box::pin(async move { clicked.await.is_ok() })
    }

    fn permission(&self) -> Permission {
        self.permission.get()
    }

    fn request_permission(&self) -> Requested {
        if self.permission() == Permission::Prompt {
            self.permission.set(Permission::Granted);
        }
        Box::pin(ready(self.permission()))
    }
}

impl Debug for MemoryNotifier {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_tuple("MemoryNotifier")
            .field(&self.shown())
            .finish()
    }
}
