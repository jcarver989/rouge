use crate::content::WebContent;
use crate::engine::{
    EnginePage, PageCommand, Placement, WebEngine, WebViewEvent, WebViewEvents, WebViewOptions,
};
use crate::error::WebViewError;
use crate::mounts::Presentation;
use rouge_core::{Rect, zoom};
use rouge_reactive::{
    Callback, Memo, ReadSignal, Signal, Stored, effect, signal, stored, use_context,
};
use std::mem::take;
use std::rc::Rc;

#[derive(Clone, Debug, Default, PartialEq)]
#[expect(clippy::struct_excessive_bools)]
pub struct PageState {
    pub url: String,
    pub title: String,
    pub loading: bool,
    pub progress: f32,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub failure: Option<String>,
    pub sandbox_connected: bool,
}

impl PageState {
    fn record(&mut self, event: WebViewEvent) {
        match event {
            WebViewEvent::Loading(loading) => {
                self.loading = loading;
                if loading {
                    self.failure = None;
                }
            }
            WebViewEvent::SandboxConnected(connected) => self.sandbox_connected = connected,
            WebViewEvent::Progress(progress) => self.progress = progress,
            WebViewEvent::Url(url) => self.url = url,
            WebViewEvent::Title(title) => self.title = title,
            WebViewEvent::History { back, forward } => {
                (self.can_go_back, self.can_go_forward) = (back, forward);
            }
            WebViewEvent::Failed(reason) => {
                self.loading = false;
                self.failure = Some(reason);
            }
            WebViewEvent::Message(_) | WebViewEvent::ScriptMessage(_) => {}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebPage {
    inner: Stored<Inner>,
    state: Signal<PageState>,
    placement: Signal<Placement>,
    crosshair: Option<ReadSignal<bool>>,
}

#[track_caller]
pub fn web_page(content: WebContent) -> WebPage {
    WebViewOptions::default().open(content)
}

impl WebViewOptions {
    #[track_caller]
    pub fn open(self, content: WebContent) -> WebPage {
        let inbox = signal(Vec::new());
        let sender = inbox.sender();
        let events = WebViewEvents::new(move |event| sender.update(move |queue| queue.push(event)));
        let opened = use_context::<Rc<dyn WebEngine>>()
            .ok_or(WebViewError::NoWindow)
            .and_then(|engine| engine.open(self, events));
        let (mut native, error) = match opened {
            Ok(native) => (native, None),
            Err(error) => (Box::new(Closed) as Box<dyn EnginePage>, Some(error)),
        };
        native.apply(PageCommand::Load(content.clone()));
        let page = WebPage {
            inner: stored(Inner {
                native,
                error,
                content,
                on_message: Callback::default(),
                on_script_message: Callback::default(),
                presentation: None,
            }),
            state: signal(PageState::default()),
            placement: signal(Placement::default()),
            crosshair: None,
        };
        effect(move || {
            if !inbox.with(Vec::is_empty)
                && let Some(events) = inbox.try_update(take)
            {
                for event in events {
                    page.hear(event);
                }
            }
        });
        page
    }
}

impl WebPage {
    pub fn crosshair(mut self, enabled: ReadSignal<bool>) -> Self {
        self.crosshair = Some(enabled);
        self
    }

    pub fn state(self) -> ReadSignal<PageState> {
        self.state.read_only()
    }

    pub fn error(self) -> Option<WebViewError> {
        self.with_inner(|inner| inner.error.clone()).flatten()
    }

    pub fn on_message(self, on_message: impl Into<Callback<(String,)>>) -> Self {
        let on_message = on_message.into();
        self.with_inner(|inner| inner.on_message = on_message);
        self
    }

    pub fn has_content_script(self) -> bool {
        self.with_inner(|inner| inner.native.has_content_script()) == Some(true)
    }

    pub fn on_script_message(self, on_message: impl Into<Callback<(String,)>>) -> Self {
        let on_message = on_message.into();
        self.with_inner(|inner| inner.on_script_message = on_message);
        self
    }

    pub fn load(self, content: WebContent) {
        self.with_inner(|inner| {
            if inner.content != content {
                inner.native.apply(PageCommand::Load(content.clone()));
                inner.content = content;
            }
        });
    }

    pub fn reload(self) {
        self.send(PageCommand::Reload);
    }

    pub fn stop(self) {
        self.send(PageCommand::Stop);
    }

    pub fn go_back(self) {
        self.send(PageCommand::Back);
    }

    pub fn go_forward(self) {
        self.send(PageCommand::Forward);
    }

    pub fn post_message(self, message: impl Into<String>) {
        self.send(PageCommand::Post(message.into()));
    }

    pub fn post_to_script(self, message: impl Into<String>) {
        self.send(PageCommand::PostToScript(message.into()));
    }

    pub fn focus(self) {
        self.send(PageCommand::Focus);
    }

    pub fn page_zoom(self) -> f32 {
        self.placement.with(|placement| placement.page_zoom) / zoom().get()
    }

    pub fn frame(self) -> Rect {
        let frame = self.placement.with(|placement| placement.frame);
        frame.scale(zoom().get().recip())
    }

    pub fn clip(self) -> Rect {
        let clip = self.placement.with(|placement| placement.clip);
        clip.scale(zoom().get().recip())
    }

    pub(crate) fn attach(
        self,
        group: Option<u64>,
        floating: bool,
        request: impl Fn() -> (Placement, Rect) + 'static,
    ) -> Option<Memo<f32>> {
        let id = self.state.id();
        let mounts = self.with_inner(|inner| {
            inner
                .presentation
                .get_or_insert_with(|| {
                    Presentation::new(id, move |placement| {
                        self.placement.set_if_changed(placement);
                        self.send(PageCommand::Place(placement));
                    })
                })
                .mounts
        });
        mounts.map(|mounts| {
            mounts.attach(id, group, floating, move || {
                let (mut placement, bounds) = request();
                placement.crosshair =
                    placement.interactive && self.crosshair.is_some_and(|on| on.get());
                (placement, bounds)
            })
        })
    }

    fn send(self, command: PageCommand) {
        self.with_inner(|inner| inner.native.apply(command));
    }

    fn hear(self, event: WebViewEvent) {
        match event {
            WebViewEvent::Message(message) => {
                if let Some(on_message) = self.with_inner(|inner| inner.on_message) {
                    on_message.call(message);
                }
            }
            WebViewEvent::ScriptMessage(message) => {
                if let Some(on_message) = self.with_inner(|inner| inner.on_script_message) {
                    on_message.call(message);
                }
            }
            event => self.state.update(|state| state.record(event)),
        }
    }

    fn with_inner<T>(self, use_inner: impl FnOnce(&mut Inner) -> T) -> Option<T> {
        self.inner.is_alive().then(|| self.inner.update(use_inner))
    }
}

struct Inner {
    native: Box<dyn EnginePage>,
    error: Option<WebViewError>,
    content: WebContent,
    on_message: Callback<(String,)>,
    on_script_message: Callback<(String,)>,
    presentation: Option<Presentation>,
}

struct Closed;

impl EnginePage for Closed {
    fn apply(&mut self, _command: PageCommand) {}
}
