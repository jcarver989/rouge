use crate::content::WebContent;
use crate::engine::{
    EnginePage, PageCommand, Placement, WebEngine, WebViewEvent, WebViewEvents, WebViewOptions,
    provide_web_engine,
};
use crate::error::WebViewError;
use crate::video::{VideoEngine, VideoFormat, provide_video_engine};
use rouge_core::SurfaceStatus;
use rouge_reactive::{ReadSignal, SignalSender, effect, on_cleanup};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

struct Opened {
    options: WebViewOptions,
    events: WebViewEvents,
    calls: RefCell<Vec<PageCommand>>,
    closed: Cell<bool>,
}

#[derive(Default)]
struct State {
    failure: Option<WebViewError>,
    without_scripts: bool,
    beneath: bool,
    pages: Vec<Rc<Opened>>,
    video: Option<(VideoFormat, bool)>,
    video_placement: Option<Placement>,
    video_status: Vec<SignalSender<SurfaceStatus>>,
    video_drops: usize,
}

#[derive(Clone, Default)]
pub struct FakeEngine(Rc<RefCell<State>>);

impl FakeEngine {
    pub fn new() -> Self {
        FakeEngine::default()
    }

    pub fn install(&self) -> impl FnOnce() + 'static {
        let engine = self.clone();
        move || {
            provide_video_engine(engine.clone());
            provide_web_engine(engine);
        }
    }

    pub fn failing(self, error: WebViewError) -> Self {
        self.0.borrow_mut().failure = Some(error);
        self
    }

    pub fn without_content_scripts(self) -> Self {
        self.0.borrow_mut().without_scripts = true;
        self
    }

    pub fn placing_pages_beneath(self) -> Self {
        self.0.borrow_mut().beneath = true;
        self
    }

    pub fn get_video(&self) -> Option<(VideoFormat, bool)> {
        self.0.borrow().video
    }

    pub fn get_video_placement(&self) -> Option<Placement> {
        self.0.borrow().video_placement
    }

    pub fn count_video_drops(&self) -> usize {
        self.0.borrow().video_drops
    }

    pub fn emit_video_status(&self, index: usize, status: SurfaceStatus) {
        self.0.borrow().video_status[index].set(status);
    }

    pub fn opened(&self) -> usize {
        self.0.borrow().pages.len()
    }

    fn page(&self, index: usize) -> Option<Rc<Opened>> {
        self.0.borrow().pages.get(index).cloned()
    }

    pub fn options(&self, page: usize) -> Option<WebViewOptions> {
        self.page(page).map(|page| page.options.clone())
    }

    pub fn calls(&self, page: usize) -> Vec<PageCommand> {
        self.page(page)
            .map_or_default(|page| page.calls.borrow().clone())
    }

    pub fn take_calls(&self, page: usize) -> Vec<PageCommand> {
        self.page(page).map_or_default(|page| page.calls.take())
    }

    pub fn placement(&self, page: usize) -> Option<Placement> {
        self.page(page)?
            .calls
            .borrow()
            .iter()
            .rev()
            .find_map(|call| match call {
                PageCommand::Place(placed) => Some(*placed),
                _ => None,
            })
    }

    pub fn content(&self, page: usize) -> Option<WebContent> {
        self.page(page)?
            .calls
            .borrow()
            .iter()
            .rev()
            .find_map(|call| match call {
                PageCommand::Load(content) => Some(content.clone()),
                _ => None,
            })
    }

    pub fn closed(&self, page: usize) -> bool {
        self.page(page).is_some_and(|page| page.closed.get())
    }

    pub fn emit(&self, page: usize, event: WebViewEvent) {
        if let Some(page) = self.page(page) {
            page.events.send(event);
        }
    }
}

impl VideoEngine for FakeEngine {
    fn mount_video(
        &self,
        _: Arc<[u8]>,
        format: VideoFormat,
        autoplay: bool,
        placement: ReadSignal<Placement>,
        status: SignalSender<SurfaceStatus>,
        _: SignalSender<bool>,
    ) {
        let mut state = self.0.borrow_mut();
        state.video = Some((format, autoplay));
        state.video_status.push(status);
        drop(state);
        let active = self.0.clone();
        effect(move || active.borrow_mut().video_placement = Some(placement.get()));
        let inner = self.0.clone();
        on_cleanup(move || {
            let mut state = inner.borrow_mut();
            state.video_drops += 1;
            state.video = None;
            state.video_placement = None;
        });
    }

    fn beneath(&self) -> bool {
        self.0.borrow().beneath
    }
}

impl WebEngine for FakeEngine {
    fn open(
        &self,
        options: WebViewOptions,
        events: WebViewEvents,
    ) -> Result<Box<dyn EnginePage>, WebViewError> {
        let mut state = self.0.borrow_mut();
        if let Some(error) = state.failure.clone() {
            return Err(error);
        }
        let scripted = options.content_script.is_some() && !state.without_scripts;
        let page = Rc::new(Opened {
            options,
            events,
            calls: RefCell::default(),
            closed: Cell::new(false),
        });
        state.pages.push(page.clone());
        Ok(Box::new(FakePage(page, scripted)))
    }

    fn beneath(&self) -> bool {
        self.0.borrow().beneath
    }
}

struct FakePage(Rc<Opened>, bool);

impl EnginePage for FakePage {
    fn apply(&mut self, command: PageCommand) {
        self.0.calls.borrow_mut().push(command);
    }

    fn has_content_script(&self) -> bool {
        self.1
    }
}

impl Drop for FakePage {
    fn drop(&mut self) {
        self.0.closed.set(true);
    }
}
