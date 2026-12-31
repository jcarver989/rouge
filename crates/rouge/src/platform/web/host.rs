use super::Worker;
use super::clipboard::{Pasted, WebClipboard};
use super::dom::{
    INPUT_STYLE, Listener, appearance, canvas, coarse_pointer, color_scheme, convention, field,
    input_kind, inserts, insets, missing, modifiers, physical, probe, report, report_panics, route,
    textarea,
};
use super::files::{has_files, listed, read};
use super::gpu::{evict, link, recover};
use super::trace::PerformanceLayer;
use super::{Transport, dom_key};
use crate::app::{App, AppError, RootFn, WindowOptions};
use crate::changes::{TextInput, Tracked};
use crate::compositing::Compositing;
use crate::driver::{Driver, Output, Setup};
use crate::platform::solo::Solo;
use crate::platform::{LINE_SCROLL, css_cursor, system_locale, warn, web_engine};
use crate::profile::{ProfileSettings, subscribe};
use crate::shell::Shell;
use js_sys::{Array, Function};
use rouge_core::text::{byte_offset, utf16_offset};
use rouge_core::{
    Color, EditAction, EditTransaction, EditorId, FileDropPhase, ImeEvent, InputKind, KeyEvent,
    Pacing, Point, PointerButton, TouchPhase, Ui, WindowCommand, WindowId,
};
use rouge_reactive::Runtime;
use rouge_render::{Gpu, Warmup};
use std::cell::{Cell, OnceCell, RefCell};
use std::mem::{forget, replace, take};
use std::ops::Range;
use std::rc::{Rc, Weak};
use std::time::Duration;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::{
    ClipboardEvent, CompositionEvent, Document, DomRect, DragEvent, Element, Event, EventTarget,
    HtmlCanvasElement, HtmlElement, HtmlTextAreaElement, InputEvent, KeyboardEvent, PointerEvent,
    ResizeObserver, ResizeObserverBoxOptions, ResizeObserverEntry, ResizeObserverOptions,
    ResizeObserverSize, UrlSearchParams, WebGl2RenderingContext, WheelEvent, Window, window,
};
use web_time::Instant;
use wgpu::{Backends, PresentMode, Surface};

type Slot = Rc<OnceCell<Weak<Host>>>;

thread_local! {
    static HOSTS: RefCell<Vec<Weak<Host>>> = const { RefCell::new(Vec::new()) };
    static NEXT_HOST: Cell<u64> = const { Cell::new(0) };
}

const PINCH_PER_PIXEL: f64 = 0.01;
const FRAME_MS: Range<f64> = 4.0..50.0;
const FRAME_SMOOTHING: f64 = 0.1;
const SPARE_WORK: f64 = 0.75;

pub(super) fn next_id() -> u64 {
    NEXT_HOST.replace(NEXT_HOST.get() + 1)
}

pub(super) fn hosts() -> Vec<Rc<Host>> {
    HOSTS.with_borrow(|hosts| hosts.iter().filter_map(Weak::upgrade).collect())
}

fn host(id: u64) -> Option<Rc<Host>> {
    hosts().into_iter().find(|host| host.id == id)
}

pub(super) fn fallback(id: u64) {
    spawn_local(async move {
        if let Some(host) = host(id).filter(|host| host.worker.get() && host.live()) {
            warn("compositor worker failed; switching to inline rendering");
            host.lose();
            recover();
        }
    });
}

pub(super) fn wake(id: u64) {
    let Some(waking) = host(id).map(|host| host.waking.replace(true)) else {
        return;
    };
    if waking {
        return;
    }
    spawn_local(async move {
        if let Some(host) = host(id) {
            host.waking.set(false);
            host.update(|_, _| {});
        }
    });
}

pub struct Mounted {
    _hosts: Vec<Rc<Host>>,
}

pub(crate) fn run(app: App) -> Result<(), AppError> {
    spawn_local(async move {
        match mount_windows(app).await {
            Ok(hosts) => forget(hosts),
            Err((canvas, error)) => report(canvas.as_deref(), &error),
        }
    });
    Ok(())
}

pub(crate) async fn mount(app: App) -> Result<Mounted, AppError> {
    mount_windows(app)
        .await
        .map(|hosts| Mounted { _hosts: hosts })
        .map_err(|(_, error)| error)
}

async fn mount_windows(app: App) -> Result<Vec<Rc<Host>>, (Option<String>, AppError)> {
    report_panics();
    let params = window()
        .and_then(|window| window.location().search().ok())
        .and_then(|search| UrlSearchParams::new_with_str(&search).ok());
    let param = |name: &str| params.as_ref()?.get(name);
    let settings = ProfileSettings::read(param);
    if settings.trace.is_some() {
        subscribe(PerformanceLayer);
    }
    let backends = param("rouge_backend")
        .map(|names| Backends::from_comma_list(&names))
        .filter(|backends| !backends.is_empty())
        .unwrap_or_default();
    let inline = settings.present_mode.is_some()
        || param("rouge_compositor").is_some_and(|mode| mode == "inline");
    let (mut shell, windows) = Shell::new(app, settings);
    shell.system_fonts = false;
    let mut hosts = Vec::with_capacity(windows.len());
    for (mut options, root) in windows {
        if inline || options.canvas.is_some() {
            options.compositor_worker = None;
        }
        let canvas = options.canvas.clone();
        let host = Host::mount(options, root, &shell, backends).await;
        hosts.push(host.map_err(|error| (canvas, error))?);
    }
    Ok(hosts)
}

struct State {
    solo: Solo,
    tracked: Tracked,
    pressed: bool,
    composing: bool,
    mirrored: Option<(EditorId, (usize, usize))>,
    clock: Clock,
    commands: Vec<WindowCommand>,
}

impl State {
    fn ui(&mut self) -> &mut Ui {
        self.solo.driver.ui()
    }
}

struct Clock {
    last_frame: Option<f64>,
    frame_ms: f64,
    work_ms: f64,
    target: Option<Instant>,
}

impl Clock {
    fn tick(&mut self, time: f64, chained: bool) -> Duration {
        let last = self.last_frame.replace(time);
        let spare = self.work_ms < self.frame_ms * SPARE_WORK;
        if let Some(last) = last.filter(|_| chained && spare) {
            let delta = time - last;
            if FRAME_MS.contains(&delta) {
                self.frame_ms += (delta - self.frame_ms) * FRAME_SMOOTHING;
            }
        }
        self.interval()
    }

    fn interval(&self) -> Duration {
        Duration::from_secs_f64(self.frame_ms / 1000.0)
    }

    fn target(&mut self, time: f64, now: f64) -> Instant {
        let wall = Instant::now();
        let age = Duration::from_secs_f64(((now - time) / 1000.0).max(0.0));
        let target = wall.checked_sub(age).unwrap_or(wall) + self.interval();
        *self
            .target
            .insert(self.target.map_or(target, |last| last.max(target)))
    }
}

pub(super) struct Host {
    path_routing: bool,
    window: Window,
    pub(super) document: Document,
    pub(super) canvas: HtmlCanvasElement,
    input: HtmlTextAreaElement,
    probe: Element,
    state: RefCell<State>,
    id: u64,
    waking: Cell<bool>,
    runtime: Runtime,
    clipboard: WebClipboard,
    frame: Cell<Option<i32>>,
    chained: Cell<bool>,
    warmed: Cell<bool>,
    timer: Cell<Option<i32>>,
    wake: Closure<dyn FnMut()>,
    rect: RefCell<Option<DomRect>>,
    pixels: Cell<(u32, u32)>,
    resized: Cell<bool>,
    editable: Cell<bool>,
    animate: Closure<dyn FnMut(f64)>,
    observer: ResizeObserver,
    pub(super) backends: Backends,
    pub(super) warmup: Warmup,
    present_mode: Option<PresentMode>,
    pub(super) device: Cell<Option<u64>>,
    worker: Cell<bool>,
    background: Cell<Option<Color>>,
    _measured: Closure<dyn FnMut(Array)>,
    _listeners: Vec<Listener>,
}

impl Drop for Host {
    fn drop(&mut self) {
        self.observer.disconnect();
        if let Some(frame) = self.frame.take() {
            let _ = self.window.cancel_animation_frame(frame);
        }
        if let Some(timer) = self.timer.take() {
            self.window.clear_timeout_with_handle(timer);
        }
        self.input.remove();
        self.probe.remove();
        HOSTS.with_borrow_mut(|hosts| hosts.retain(|host| host.strong_count() > 0));
    }
}

impl Host {
    async fn mount(
        options: WindowOptions,
        root: RootFn,
        shell: &Shell,
        backends: Backends,
    ) -> Result<Rc<Host>, AppError> {
        let window = window().ok_or_else(|| missing("window"))?;
        let document = window.document().ok_or_else(|| missing("document"))?;
        let canvas = canvas(&document, options.canvas.as_deref())?;
        let (warmup, profile) = (&shell.warmup, &shell.profile);
        let id = next_id();
        let remote = match &options.compositor_worker {
            Some(url) => {
                let trace = profile.trace.is_some();
                Worker::open(id, url, &canvas, backends, warmup, trace)
                    .await
                    .inspect_err(|error| warn(&format!("using inline compositor: {error:?}")))
                    .ok()
            }
            None => None,
        };
        let local = match remote {
            Some(_) => None,
            None => Some(link(&canvas, backends, warmup).await?),
        };
        let input = textarea(&document)?;
        let probe = probe(&document)?;
        canvas.set_tab_index(0);
        let rect = canvas.get_bounding_client_rect();
        let scale = window.device_pixel_ratio();
        let pixels = physical(rect.width(), rect.height(), scale);
        let setup = |pixels, limit, environment| Setup {
            pixels,
            limit,
            environment,
            scale: scale as f32,
            interval: Duration::from_secs_f64(1.0 / 60.0),
            pacing: Pacing::Host,
            appearance: appearance(&window),
            input: input_kind(&window),
            convention: convention(&window),
        };
        let (device, compositor, setup, layer, target) = match (remote, local) {
            (Some((compositor, limit, layer)), _) => {
                let setup = setup(pixels, limit, "Web worker".to_owned());
                (id, compositor, setup, Some(layer), None)
            }
            (None, Some((device, gpu, surface))) => {
                let output = Output::new(&gpu, surface, pixels, profile.present_mode, None)?;
                let compositor = Compositing::inline(&gpu, Instant::now(), move || wake(id));
                let setup = setup(output.target.size(), output.limit, output.environment);
                (device, compositor, setup, None, Some(output.target))
            }
            (None, None) => return Err(AppError::UnsupportedSurface),
        };
        let worker = matches!(compositor.transport, Transport::Worker(_));
        let clipboard = WebClipboard::default();
        let slot = Slot::default();
        let runtime = Runtime::with_waker(move || wake(id));
        let driver = {
            let _entered = runtime.enter();
            let engine = web_engine((canvas.clone(), layer));
            let root = shell.root(options.title, system_locale(), false, root, engine);
            let pasted = clipboard.clone();
            let mut driver = Driver::new(WindowId(0), shell, &compositor, setup, pasted, root);
            if let Some(target) = target {
                driver.attach(target);
            }
            driver.ui().set_route(route(&window, options.path_routing));
            driver
        };
        let animate = Closure::new(bind(&slot, Host::draw));
        let timed = bind(&slot, |host, ()| {
            host.timer.set(None);
            host.update(|_, _| {});
        });
        let wake = Closure::new(move || timed(()));
        let measured: Closure<dyn FnMut(Array)> =
            Closure::new(bind(&slot, |host, entries: Array| host.observe(&entries)));
        let observer = ResizeObserver::new(measured.as_ref().unchecked_ref())?;
        let listeners = listeners(&slot, &window, &document, &canvas, &input)?;
        let host = Rc::new(Host {
            path_routing: options.path_routing,
            id,
            waking: Cell::new(false),
            window,
            document,
            canvas,
            input,
            probe,
            state: RefCell::new(State {
                solo: Solo { driver, compositor },
                tracked: Tracked::default(),
                pressed: false,
                composing: false,
                mirrored: None,
                clock: Clock {
                    last_frame: None,
                    frame_ms: 1000.0 / 60.0,
                    work_ms: 0.0,
                    target: None,
                },
                commands: Vec::new(),
            }),
            runtime,
            clipboard,
            frame: Cell::new(None),
            chained: Cell::new(false),
            warmed: Cell::new(false),
            timer: Cell::new(None),
            wake,
            rect: RefCell::new(Some(rect)),
            pixels: Cell::new(pixels),
            resized: Cell::new(true),
            editable: Cell::new(false),
            animate,
            observer,
            backends,
            warmup: warmup.clone(),
            present_mode: profile.present_mode,
            device: Cell::new(Some(device)),
            worker: Cell::new(worker),
            background: Cell::new(None),
            _measured: measured,
            _listeners: listeners,
        });
        let _ = slot.set(Rc::downgrade(&host));
        HOSTS.with_borrow_mut(|hosts| hosts.push(Rc::downgrade(&host)));
        let options = ResizeObserverOptions::new();
        options.set_box(ResizeObserverBoxOptions::DevicePixelContentBox);
        let observe: Function = field(&host.observer, "observe").dyn_into()?;
        if observe
            .call2(&host.observer, &host.canvas, &options)
            .is_err()
        {
            host.observer.observe(&host.canvas);
        }
        host.update(Host::inset);
        Ok(host)
    }

    fn update(&self, change: impl FnOnce(&Host, &mut State)) {
        let _entered = self.runtime.enter();
        let Ok(mut state) = self.state.try_borrow_mut() else {
            return;
        };
        change(self, &mut state);
        let live = self.live();
        if live && !self.document.hidden() {
            drop(state);
            self.schedule();
            return;
        }
        if !live {
            state.solo.driver.refresh();
        }
        self.commands(&mut state);
        let due = self.due(&mut state);
        let interval = state.clock.interval();
        drop(state);
        self.schedule_at(due, interval);
    }

    fn schedule_at(&self, due: Option<Instant>, interval: Duration) {
        if let Some(timer) = self.timer.take() {
            self.window.clear_timeout_with_handle(timer);
        }
        let Some(due) = due else { return };
        let delay = due.saturating_duration_since(Instant::now());
        if delay <= interval {
            self.schedule();
            return;
        }
        let callback = self.wake.as_ref().unchecked_ref();
        let millis = (delay.saturating_sub(interval))
            .as_millis()
            .try_into()
            .unwrap_or(i32::MAX);
        self.timer.set(
            self.window
                .set_timeout_with_callback_and_timeout_and_arguments_0(callback, millis)
                .ok(),
        );
    }

    fn schedule(&self) {
        if self.frame.get().is_none() && !self.document.hidden() && self.live() {
            let callback = self.animate.as_ref().unchecked_ref();
            self.frame
                .set(self.window.request_animation_frame(callback).ok());
        }
    }

    fn commands(&self, state: &mut State) {
        let mut commands = take(&mut state.commands);
        state.solo.driver.commands(&mut commands);
        for command in commands.drain(..) {
            match command {
                WindowCommand::SetTitle(title) => self.document.set_title(&title),
                WindowCommand::Navigate(path) if self.path_routing => {
                    if let Ok(history) = self.window.history() {
                        let _ = history.push_state_with_url(&JsValue::NULL, "", Some(&path));
                    }
                }
                WindowCommand::Navigate(path) => {
                    let _ = self.window.location().set_hash(&path);
                }
                WindowCommand::Redirect(path) => {
                    let url = if self.path_routing {
                        path
                    } else {
                        format!("#{path}")
                    };
                    if let Ok(history) = self.window.history() {
                        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&url));
                    }
                }
                WindowCommand::Focus => {
                    let _ = self.canvas.focus();
                }
                _ => {}
            }
        }
        state.commands = commands;
    }

    fn due(&self, state: &mut State) -> Option<Instant> {
        if self.document.hidden() {
            return None;
        }
        let now = Instant::now();
        if self.resized.get() {
            return Some(now);
        }
        state.solo.next_wake(now)
    }

    fn invalidate_rect(&self) {
        self.rect.replace(None);
    }

    fn rect(&self) -> DomRect {
        self.rect
            .borrow_mut()
            .get_or_insert_with(|| self.canvas.get_bounding_client_rect())
            .clone()
    }

    fn zoom(&self, ui: &Ui) -> f64 {
        f64::from(ui.scale()) / self.window.device_pixel_ratio()
    }

    fn local(&self, event: &JsValue, ui: &Ui) -> Point {
        let rect = self.rect();
        let zoom = self.zoom(ui);
        let axis = |name: &str, origin: f64| {
            ((field(event, name).as_f64().unwrap_or_default() - origin) / zoom) as f32
        };
        Point::new(axis("clientX", rect.left()), axis("clientY", rect.top()))
    }

    fn observe(&self, entries: &Array) {
        self.invalidate_rect();
        let Some(entry) = entries
            .iter()
            .last()
            .and_then(|entry| entry.dyn_into::<ResizeObserverEntry>().ok())
        else {
            return;
        };
        let exact = field(&entry, "devicePixelContentBoxSize")
            .dyn_into::<Array>()
            .ok()
            .and_then(|sizes| sizes.get(0).dyn_into::<ResizeObserverSize>().ok());
        let rect = entry.content_rect();
        self.pixels.set(match exact {
            Some(size) => physical(size.inline_size(), size.block_size(), 1.0),
            None => physical(
                rect.width(),
                rect.height(),
                self.window.device_pixel_ratio(),
            ),
        });
        self.resized.set(true);
        self.schedule();
    }

    fn paint_background(&self, state: &mut State) {
        let color = state.ui().clear_color();
        if self.worker.get() && self.background.replace(Some(color)) != Some(color) {
            let [red, green, blue, _] = color.to_rgba8();
            let css = format!("rgb({red} {green} {blue})");
            let _ = self.canvas.style().set_property("background", &css);
        }
    }

    fn draw(&self, time: f64) {
        self.frame.set(None);
        if !self.live() || self.document.hidden() {
            return;
        }
        let chained = self.chained.replace(false);
        let _entered = self.runtime.enter();
        let Ok(mut state) = self.state.try_borrow_mut() else {
            self.schedule();
            return;
        };
        let started = Instant::now();
        let interval = state.clock.tick(time, chained);
        let now = self.window.performance().map_or(time, |clock| clock.now());
        let target = state.clock.target(time, now);
        state
            .solo
            .driver
            .configure(|config| config.interval = interval);
        if self.resized.take() {
            let scale = self.window.device_pixel_ratio() as f32;
            if let Some((width, height)) = state.solo.driver.resize(self.pixels.get(), scale) {
                if self.canvas.width() != width {
                    self.canvas.set_width(width);
                }
                if self.canvas.height() != height {
                    self.canvas.set_height(height);
                }
            }
        }
        self.commands(&mut state);
        self.paint_background(&mut state);
        let (_, next_wake) = state.solo.turn(Instant::now(), target);
        if !self.warmed.get() && state.solo.driver.frames > 0 {
            self.warmed.set(true);
            self.warm_soon();
        }
        let due = if self.resized.get() {
            Some(Instant::now())
        } else {
            next_wake
        };
        let input = self.sync(&mut state);
        state.clock.work_ms = started.elapsed().as_secs_f64() * 1000.0;
        drop(state);
        self.place_input(input, false);
        self.schedule_at(due, interval);
        self.chained.set(self.frame.get().is_some());
    }

    fn warm_soon(&self) {
        let id = self.id;
        let warm = Closure::once_into_js(move || {
            if let Some(host) = host(id).filter(|host| host.live()) {
                host.update(|_, state| state.solo.compositor.finish_warmup());
            }
        });
        let _ = (self.window)
            .set_timeout_with_callback_and_timeout_and_arguments_0(warm.unchecked_ref(), 0);
    }

    fn sync(&self, state: &mut State) -> Option<(TextInput, InputKind)> {
        self.mirror(state);
        let ui = state.solo.driver.ui();
        let changes = state.tracked.changes(ui);
        if let Some(cursor) = changes.cursor {
            let _ = self
                .canvas
                .style()
                .set_property("cursor", css_cursor(cursor));
        }
        changes.text_input.map(|input| (input, ui.input_kind()))
    }

    fn mirror(&self, state: &mut State) {
        let ui = state.solo.driver.ui();
        let Some(editor) = ui.touch_editor() else {
            if state.mirrored.take().is_some() {
                self.input.style().set_css_text(INPUT_STYLE);
                self.input.set_value("");
                state.composing = false;
            }
            return;
        };
        let rect = editor.visible_bounds();
        let canvas = self.rect();
        let zoom = self.zoom(ui);
        let px = |n: f32| f64::from(n) * zoom;
        let style = format!(
            "{INPUT_STYLE}pointer-events:auto;opacity:1;background:transparent;color:transparent;\
            appearance:none;-webkit-touch-callout:default;user-select:text;-webkit-user-select:text;\
            font-family:system-ui;outline:none;margin:0;scrollbar-width:none;\
            left:{}px;top:{}px;width:{}px;height:{}px;line-height:{}px;",
            canvas.left() + px(rect.origin.x),
            canvas.top() + px(rect.origin.y),
            px(rect.size.width),
            px(rect.size.height),
            px(editor.line_height())
        );
        if self.input.get_attribute("style").as_deref() != Some(&style) {
            let _ = self.input.set_attribute("style", &style);
        }
        if state.composing {
            return;
        }
        let text = editor.text();
        let changed = self.input.value() != text;
        if changed {
            self.input.set_value(text);
        }
        let selection = editor.selection();
        let previous = state.mirrored.replace((editor.id(), selection));
        if changed || previous != state.mirrored {
            let (a, b) = selection;
            let unit = |offset| utf16_offset(text, offset) as u32;
            let _ = self.input.set_selection_range_with_direction(
                unit(a.min(b)),
                unit(a.max(b)),
                if a > b { "backward" } else { "forward" },
            );
        }
    }

    fn read_mirror(&self, state: &mut State, input: bool) {
        let Some((id, _)) = state.mirrored else {
            return;
        };
        let ui = state.solo.driver.ui();
        let Some(editor) = ui.editor().filter(|editor| editor.id() == id) else {
            return;
        };
        let text = self.input.value();
        if !input && text != editor.text() {
            return;
        }
        let (Ok(Some(start)), Ok(Some(end))) =
            (self.input.selection_start(), self.input.selection_end())
        else {
            return;
        };
        let mut a = byte_offset(&text, start as usize);
        let mut b = byte_offset(&text, end as usize);
        if self.input.selection_direction().ok().flatten().as_deref() == Some("backward") {
            std::mem::swap(&mut a, &mut b);
        }
        if text != editor.text() || (a, b) != editor.selection() {
            state.mirrored = Some((id, (a, b)));
            let edit = EditTransaction::between(editor.text(), &text).select(a, b);
            ui.edit_text(edit);
        }
    }

    fn place_input(&self, input: Option<(TextInput, InputKind)>, focus: bool) {
        let autofocus = !self.editable.get()
            && matches!(input, Some((TextInput::On { .. }, InputKind::Pointer)));
        if let Some((input, input_kind)) = input {
            self.editable.set(matches!(input, TextInput::On { .. }));
            if let TextInput::On { area } = input {
                if input_kind.is_touch() {
                    let _ = self.input.style().remove_property("transform");
                } else if let Some(area) = area {
                    let rect = self.rect();
                    let ratio = self.window.device_pixel_ratio();
                    let _ = self.input.style().set_property(
                        "transform",
                        &format!(
                            "translate({}px,{}px)",
                            rect.left() + f64::from(area.origin.x) / ratio,
                            rect.top() + f64::from(area.origin.y + area.size.height) / ratio
                        ),
                    );
                }
            }
        }
        let (from, to): (&HtmlElement, &HtmlElement) = if self.editable.get() {
            (&self.canvas, &self.input)
        } else {
            (&self.input, &self.canvas)
        };
        let active = self.document.active_element();
        if focus
            || active.is_some_and(|active| {
                &active == from.as_ref() || (autofocus && active.tag_name() == "BODY")
            })
        {
            let _ = to.focus();
        }
    }

    fn blur(&self, state: &mut State) {
        if self.document.has_focus().unwrap_or(false) {
            return;
        }
        if state.mirrored.is_none() {
            self.input.set_value("");
        } else {
            state.composing = false;
        }
        state.solo.driver.focus(false);
        if take(&mut state.composing) {
            state.ui().ime(ImeEvent::Preedit {
                text: String::new(),
                cursor: None,
            });
        }
    }

    fn inset(&self, state: &mut State) {
        let (safe, keyboard) = insets(&self.window, &self.probe, &self.rect());
        state.ui().set_safe_area(safe);
        state.ui().set_keyboard_inset(keyboard);
    }

    fn visibility(&self, state: &mut State) {
        let visible = !self.document.hidden();
        state.solo.driver.show(visible);
        if visible {
            self.resized.set(true);
            recover();
        }
    }

    fn live(&self) -> bool {
        self.device.get().is_some()
    }

    pub(super) fn linkable(&self) -> bool {
        !self.live() && (self.worker.get() || !self.context_lost())
    }

    pub(super) fn relink(
        &self,
        linked: Result<(u64, Gpu, Surface<'static>), AppError>,
    ) -> Result<(), AppError> {
        let mut relinked = Ok(());
        self.update(|host, state| {
            relinked = linked.and_then(|(device, gpu, surface)| {
                let (id, pixels) = (host.id, state.solo.driver.pixels);
                let output = Output::new(&gpu, surface, pixels, host.present_mode, None)?;
                state.solo.reconnect(&gpu, output, move || wake(id));
                host.worker.set(false);
                host.warmed.set(false);
                host.resized.set(true);
                host.device.set(Some(device));
                Ok(())
            });
        });
        relinked
    }

    pub(super) fn context_lost(&self) -> bool {
        self.canvas
            .get_context("webgl2")
            .ok()
            .flatten()
            .and_then(|context| context.dyn_into::<WebGl2RenderingContext>().ok())
            .is_some_and(|gl| gl.is_context_lost())
    }

    fn context(&self, event: &Event) {
        match event.type_().as_str() {
            "webglcontextlost" => {
                event.prevent_default();
                self.lose();
            }
            "webglcontextrestored" => recover(),
            _ => {}
        }
    }

    pub(super) fn lose(&self) {
        evict(self.device.take());
        if let Some(frame) = self.frame.take() {
            let _ = self.window.cancel_animation_frame(frame);
        }
        wake(self.id);
    }

    fn leave(state: &mut State, event: &Event) {
        let touch = event
            .dyn_ref::<PointerEvent>()
            .is_some_and(|event| event.pointer_type() == "touch");
        if !touch && !state.solo.driver.touching() {
            state.ui().pointer_left();
        }
    }

    fn pointer(&self, state: &mut State, event: &PointerEvent) {
        let (name, kind) = (event.type_(), event.pointer_type());
        let ui = state.solo.driver.ui();
        let position = self.local(event, ui);
        ui.set_modifiers(modifiers(event));
        match kind.as_str() {
            "touch" => {
                ui.set_input(InputKind::Touch);
                return self.touch(state, &name, event, position);
            }
            "mouse" => ui.set_input(InputKind::Pointer),
            _ => {}
        }
        if matches!(name.as_str(), "pointercancel" | "lostpointercapture") {
            if replace(&mut state.pressed, false) || name == "pointercancel" {
                ui.pointer_cancel();
            }
            return;
        }
        ui.pointer_moved(position);
        let button = match event.button() {
            0 => PointerButton::Primary,
            1 => PointerButton::Middle,
            2 => PointerButton::Secondary,
            -1 => return,
            other => PointerButton::Other(other as u16),
        };
        match name.as_str() {
            "pointerdown" => {
                state.pressed = true;
                ui.pointer_down(button);
                let _ = self.canvas.set_pointer_capture(event.pointer_id());
                self.place_input(self.sync(state), true);
                event.prevent_default();
            }
            "pointerup" => {
                state.pressed = false;
                ui.pointer_up(button);
            }
            _ => {}
        }
    }

    fn touch(&self, state: &mut State, name: &str, event: &PointerEvent, position: Point) {
        let phase = match name {
            "pointerdown" => TouchPhase::Start,
            "pointermove" => TouchPhase::Move,
            "pointerup" => TouchPhase::End,
            "pointercancel" | "lostpointercapture" => TouchPhase::Cancel,
            _ => return,
        };
        let driver = &mut state.solo.driver;
        if phase == TouchPhase::Start && event.is_primary() {
            driver.cancel_touch();
        }
        let id = u64::from(event.pointer_id().cast_unsigned());
        let Some(phase) = driver.touch(id, phase, position) else {
            return;
        };
        event.prevent_default();
        match phase {
            TouchPhase::Start => {
                let _ = self.canvas.set_pointer_capture(event.pointer_id());
            }
            TouchPhase::End => self.place_input(self.sync(state), true),
            TouchPhase::Move | TouchPhase::Cancel => {}
        }
    }

    fn wheel(&self, state: &mut State, event: &WheelEvent) {
        let unit = match event.delta_mode() {
            WheelEvent::DOM_DELTA_LINE => f64::from(LINE_SCROLL),
            WheelEvent::DOM_DELTA_PAGE => self.rect().height(),
            _ => 1.0,
        };
        let ui = state.solo.driver.ui();
        let position = self.local(event, ui);
        ui.pointer_moved(position);
        if event.ctrl_key() {
            let scale = (-event.delta_y() * unit * PINCH_PER_PIXEL).exp() as f32;
            if ui.pinch(scale) {
                event.prevent_default();
            }
            return;
        }
        let unit = unit / self.zoom(ui);
        if ui.scroll(Point::new(
            (-event.delta_x() * unit) as f32,
            (-event.delta_y() * unit) as f32,
        )) {
            event.prevent_default();
        }
    }

    fn key(&self, state: &mut State, event: &KeyboardEvent) {
        if event.is_composing() || state.composing {
            return;
        }
        let ui = state.solo.driver.ui();
        let modifiers = modifiers(event);
        if ui.convention().command(modifiers)
            && ui.accepts_text()
            && matches!(event.key().to_ascii_lowercase().as_str(), "x" | "c" | "v")
        {
            return;
        }
        let mut key = KeyEvent::new(dom_key(&event.key(), &event.code(), event.shift_key()))
            .with_modifiers(modifiers);
        key.repeat = event.repeat();
        let handled = if event.type_() == "keydown" {
            ui.key_down(key)
        } else {
            ui.key_up(key)
        };
        if handled {
            event.prevent_default();
        }
        self.place_input(self.sync(state), false);
    }

    fn before_input(state: &mut State, event: &InputEvent) {
        if state.mirrored.is_some()
            || state.composing
            || event.is_composing()
            || !inserts(event)
            || !event.cancelable()
        {
            return;
        }
        if let Some(data) = event.data() {
            state.ui().ime(ImeEvent::Commit(data));
            event.prevent_default();
        }
    }

    fn inserted(&self, state: &mut State, event: &Event) {
        if state.mirrored.is_some() {
            return self.read_mirror(state, true);
        }
        if state.composing {
            return;
        }
        if event.dyn_ref::<InputEvent>().is_some_and(inserts) {
            let text = self.input.value();
            if !text.is_empty() {
                state.ui().ime(ImeEvent::Commit(text));
            }
        }
        self.input.set_value("");
    }

    fn compose(&self, state: &mut State, event: &CompositionEvent) {
        let name = event.type_();
        let text = event.data().unwrap_or_default();
        if state.mirrored.is_some() {
            state.composing = name != "compositionend";
            if !state.composing {
                self.read_mirror(state, true);
            }
            return;
        }
        state.composing |= name == "compositionstart";
        if !state.composing {
            return;
        }
        let ui = state.solo.driver.ui();
        if name == "compositionend" {
            state.composing = false;
            ui.ime(if text.is_empty() {
                ImeEvent::Preedit { text, cursor: None }
            } else {
                ImeEvent::Commit(text)
            });
            self.input.set_value("");
        } else {
            let end = text.len();
            ui.ime(ImeEvent::Preedit {
                text,
                cursor: Some((end, end)),
            });
        }
    }

    fn drag(&self, state: &mut State, event: &DragEvent) {
        let name = event.type_();
        let Some(transfer) = event.data_transfer().filter(has_files) else {
            return;
        };
        event.prevent_default();
        let ui = state.solo.driver.ui();
        if name == "dragleave" {
            ui.file_drop(FileDropPhase::Leave, Vec::new());
            return;
        }
        ui.pointer_moved(self.local(event, ui));
        if name != "drop" {
            ui.file_drop(FileDropPhase::Hover, Vec::new());
            return;
        }
        let (id, files) = (self.id, listed(transfer.files()));
        spawn_local(async move {
            let files = read(files).await;
            if let Some(host) = host(id) {
                host.update(|_, state| {
                    state.ui().file_drop(FileDropPhase::Drop, files);
                });
            }
        });
    }

    fn clipboard_event(&self, state: &mut State, event: &ClipboardEvent) {
        let name = event.type_();
        let Some(data) = event.clipboard_data() else {
            return;
        };
        self.read_mirror(state, false);
        let ui = state.solo.driver.ui();
        let handled = if name == "paste" {
            let Ok(text) = data.get_data("text/plain") else {
                return;
            };
            let rich = data
                .get_data("text/html")
                .is_ok_and(|html| !html.is_empty());
            let files = if text.is_empty() || !rich {
                listed(data.files())
            } else {
                Vec::new()
            };
            self.clipboard.paste_from(Pasted { text, files }, || {
                ui.dispatch_action(EditAction::Paste)
            })
        } else {
            let action = if name == "cut" {
                EditAction::Cut
            } else {
                EditAction::Copy
            };
            self.clipboard
                .copy_into(|| ui.dispatch_action(action))
                .is_some_and(|text| data.set_data("text/plain", &text).is_ok())
        };
        if handled {
            event.prevent_default();
        }
    }
}

fn bind<T: 'static>(slot: &Slot, action: impl Fn(&Host, T) + 'static) -> impl Fn(T) + 'static {
    let slot = slot.clone();
    move |value| {
        if let Some(host) = slot.get().and_then(Weak::upgrade) {
            action(&host, value);
        }
    }
}

struct Listeners<'a> {
    slot: &'a Slot,
    all: Vec<Listener>,
}

impl Listeners<'_> {
    fn on<T: JsCast>(
        &mut self,
        target: &EventTarget,
        names: &'static [&'static str],
        handle: impl Fn(&Host, &mut State, &T) + 'static,
    ) -> Result<(), AppError> {
        self.outside(target, names, move |host, event| {
            host.update(|host, state| {
                if let Some(event) = event.dyn_ref() {
                    handle(host, state, event);
                }
            });
        })
    }

    fn outside(
        &mut self,
        target: &EventTarget,
        names: &'static [&'static str],
        handle: impl Fn(&Host, Event) + 'static,
    ) -> Result<(), AppError> {
        let listener = Listener::new(target.clone(), names, bind(self.slot, handle))?;
        self.all.push(listener);
        Ok(())
    }
}

fn listeners(
    slot: &Slot,
    window: &Window,
    document: &Document,
    canvas: &HtmlCanvasElement,
    input: &HtmlTextAreaElement,
) -> Result<Vec<Listener>, AppError> {
    let all = Vec::new();
    let mut listen = Listeners { slot, all };
    listen.on(window, &["resize", "scroll"], |host, state, _: &Event| {
        host.invalidate_rect();
        host.inset(state);
    })?;
    listen.on(window, &["focus"], |_, state, _: &Event| {
        state.solo.driver.focus(true);
    })?;
    listen.on(window, &["blur"], |host, state, _: &Event| host.blur(state))?;
    listen.on(window, &["languagechange"], |_, state, _: &Event| {
        state.ui().set_locale(system_locale());
    })?;
    listen.on(
        window,
        &["hashchange", "popstate"],
        |host, state, _: &Event| {
            let route = route(&host.window, host.path_routing);
            state.ui().set_route(route);
        },
    )?;
    listen.on(document, &["visibilitychange"], |host, state, _: &Event| {
        host.visibility(state);
    })?;
    listen.outside(
        canvas,
        &["webglcontextlost", "webglcontextrestored"],
        |host, event| host.context(&event),
    )?;
    listen.on(
        canvas,
        &[
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "lostpointercapture",
        ],
        Host::pointer,
    )?;
    listen.on(canvas, &["pointerleave"], |_, state, event| {
        Host::leave(state, event);
    })?;
    listen.on(canvas, &["contextmenu"], |_, _, event: &Event| {
        event.prevent_default();
    })?;
    listen.on(canvas, &["wheel"], Host::wheel)?;
    listen.on(
        canvas,
        &["dragenter", "dragover", "dragleave", "drop"],
        Host::drag,
    )?;
    let targets: [&EventTarget; 2] = [canvas, input];
    for target in targets {
        listen.on(target, &["keydown", "keyup"], Host::key)?;
        listen.on(target, &["copy", "cut", "paste"], Host::clipboard_event)?;
    }
    listen.on(input, &["focus"], |_, state, _: &Event| {
        if state.mirrored.is_some() {
            state.ui().focus_touch_editor();
        }
    })?;
    listen.on(input, &["scroll"], |host, state, _: &Event| {
        if state.mirrored.is_some() {
            let ui = state.ui();
            if let Some(editor) = ui.touch_editor() {
                let rect = editor.visible_bounds();
                let offset = rect.origin.y - editor.bounds().origin.y;
                let delta = offset - host.input.scroll_top() as f32 / host.zoom(ui) as f32;
                if delta.abs() >= 1.0 {
                    ui.pointer_moved(rect.center());
                    ui.scroll(Point::new(0.0, delta));
                    ui.pointer_left();
                }
            }
        }
    })?;
    listen.on(
        input,
        &["select", "selectionchange"],
        |host, state, _: &Event| {
            if !state.composing {
                host.read_mirror(state, false);
            }
        },
    )?;
    listen.on(input, &["beforeinput"], |_, state, event| {
        Host::before_input(state, event);
    })?;
    listen.on(input, &["input"], Host::inserted)?;
    listen.on(
        input,
        &["compositionstart", "compositionupdate", "compositionend"],
        Host::compose,
    )?;
    if let Some(query) = color_scheme(window) {
        listen.on(&query, &["change"], |host, state, _: &Event| {
            state.ui().set_appearance(appearance(&host.window));
        })?;
    }
    if let Some(query) = coarse_pointer(window) {
        listen.on(&query, &["change"], |host, state, _: &Event| {
            state.ui().set_input(input_kind(&host.window));
        })?;
    }
    let resolution = format!("(resolution: {}dppx)", window.device_pixel_ratio());
    if let Some(query) = window.match_media(&resolution)? {
        listen.on(&query, &["change"], |host, state, _: &Event| {
            host.invalidate_rect();
            host.resized.set(true);
            host.inset(state);
        })?;
    }
    if let Ok(viewport) = field(window, "visualViewport").dyn_into::<EventTarget>() {
        listen.on(
            &viewport,
            &["resize", "scroll"],
            |host, state, _: &Event| {
                host.inset(state);
            },
        )?;
    }
    Ok(listen.all)
}
