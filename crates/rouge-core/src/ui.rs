mod gesture;
mod pointer;

use self::gesture::{Gesture, ScrollDrag};
use self::pointer::Finish;
use crate::access::{Action, ActionData, ActionRequest, Decrement, Increment, TreeId, TreeUpdate};
use crate::back::BackStack;
use crate::clipboard::Clipboard;
use crate::compositor::{Commit, CompositorEvent, LayerId};
use crate::container::{Container, InputKind};
use crate::event::{
    Chord, Cursor, ImeEvent, IntoChord, Key, KeyConvention, KeyEvent, Modifiers, PointerButton,
};
use crate::explain::{Explanation, PatchEvent};
use crate::inspect::{Input, Journal, Session, Snapshot, Target};
use crate::keymap::Keymap;
use crate::locale::Locale;
use crate::motion::{Clock, UiContext};
use crate::occlusion::Occlusions;
use crate::outline::Outline;
use crate::style::Dirty;
use crate::text::{Font, TextSystem};
use crate::theme::Theme;
use crate::timing::{FrameObservers, FrameTiming};
use crate::tree::edit::EditOp;
use crate::tree::{
    ActionHandler, EditTransaction, Editor, ElementId, Event, FrameStats, Listeners, MeasuredRows,
    On, PaintCache, Tree, emit,
};
use crate::view::{BuildCx, Patch, Queue, View};
use crate::window::{
    Appearance, AppearanceMode, EditAction, Menu, MenuItem, Sent, WindowCommand, WindowHandle,
};
use rouge_reactive::{
    Scope, Signal, batch, poll_tasks, provide_context, run_once, signal, start_trace, stats,
    take_stale_reads, take_trace, untrack,
};
use rouge_render::{Color, Edges, Point, Rect, Size};
use rouge_theme::Scheme;
use std::any::Any;
use std::cell::Cell;
use std::mem::take;
use std::rc::Rc;
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
use tracing::{trace_span, warn};
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

const MAX_RELAYOUTS: usize = 4;
const DRAG_SCROLL_FRAME: f64 = 1.0 / 60.0;
const BUSY_SHOWN: usize = 4;

pub struct Ui {
    window_handle: WindowHandle,
    system_appearance: Appearance,
    worn: (Scheme, Appearance),
    theme: Theme,
    pub(crate) tree: Tree,
    size: Signal<Size>,
    viewport: Size,
    safe_area: Signal<Edges>,
    insets: Edges,
    keyboard_inset: Signal<f32>,
    keyboard: f32,
    input: Signal<InputKind>,
    convention: KeyConvention,
    back: BackStack,
    device_scale: Signal<f32>,
    zoom: Signal<f32>,
    zoomed: f32,
    queue: Queue,
    scope: Scope,
    cache: PaintCache,
    text_system: TextSystem,
    pointer: Option<Point>,
    outside: bool,
    gesture: Gesture,
    trackpad: ScrollDrag,
    modifiers: Signal<Modifiers>,
    clicks: Option<(f64, Point, u32)>,
    clock: Rc<Cell<Clock>>,
    committed_clear: Option<Color>,
    committed_scale: Option<f32>,
    pixels: Option<(u32, u32)>,
    laid_out: Option<(u32, u32)>,
    committed_size: Option<(u32, u32)>,
    shortcuts: Vec<(Chord, MenuItem)>,
    measuring: FrameTiming,
    committed_timing: FrameTiming,
    frame_timing: FrameTiming,
    frame_observers: FrameObservers,
    explained: Vec<PatchEvent>,
    explaining: Option<FrameStats>,
    journal: Option<Box<Journal>>,
    pub(crate) session: Session,
}

struct Turn {
    clock: Rc<Cell<Clock>>,
    previous: Clock,
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.clock.set(self.previous);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wake {
    Idle,
    At(f64),
    Now,
}

impl Wake {
    pub fn sooner(self, other: Wake) -> Wake {
        match (self, other) {
            (Wake::Now, _) | (_, Wake::Now) => Wake::Now,
            (Wake::At(a), Wake::At(b)) => Wake::At(a.min(b)),
            (Wake::At(at), Wake::Idle) | (Wake::Idle, Wake::At(at)) => Wake::At(at),
            (Wake::Idle, Wake::Idle) => Wake::Idle,
        }
    }
}

impl Ui {
    pub fn new<T: View>(size: Size, root: impl FnOnce() -> T) -> Ui {
        Self::with_input(
            size,
            InputKind::default(),
            KeyConvention::default(),
            Appearance::Light,
            TextSystem::new(),
            root,
        )
    }

    pub fn with_input<T: View>(
        size: Size,
        input: InputKind,
        convention: KeyConvention,
        appearance: Appearance,
        mut text_system: TextSystem,
        root: impl FnOnce() -> T,
    ) -> Ui {
        let queue = Queue::default();
        let clock = Rc::new(Cell::new(Clock::new(Instant::now())));
        let mut tree = Tree::new(size, queue.clone(), clock.clone(), convention);
        let scope = Scope::root();
        let viewport = size;
        let device_scale = scope.run(|| signal(1.0));
        let frame_observers = scope.run(FrameObservers::new);
        let (size, safe_area, keyboard_inset, input, back, zoom, modifiers, window_handle, theme) =
            scope.run(|| {
                let size = signal(size);
                let zoom = signal(1.0);
                let modifiers = signal(Modifiers::NONE);
                let window_handle = WindowHandle {
                    queue: signal(queue.clone()),
                    title: signal(String::new()),
                    route: signal(String::new()),
                    appearance: signal(appearance),
                    appearance_mode: signal(AppearanceMode::System),
                    scheme: signal(Scheme::default()),
                    locale: signal(Locale::default()),
                    focused: signal(true),
                    size: size.read_only(),
                    scope,
                    device_scale: device_scale.read_only(),
                    zoom,
                    modifiers: modifiers.read_only(),
                };
                provide_context(window_handle);
                let safe_area = signal(Edges::ZERO);
                let keyboard_inset = signal(0.0);
                Container::window(
                    scope,
                    size.read_only(),
                    safe_area.read_only(),
                    keyboard_inset.read_only(),
                );
                let input = signal(input);
                InputKind::provide(input.read_only());
                provide_context(convention);
                let back = BackStack::provide();
                provide_context(Occlusions::new());
                provide_context(UiContext::new(
                    queue.clone(),
                    tree.layers.share(),
                    clock.clone(),
                ));
                provide_context(frame_observers);
                let keymap = Keymap(signal(Vec::new()));
                provide_context(keymap);
                tree.observe_keymap(keymap);
                let theme = Theme::provide(Scheme::default().palette(appearance));
                tree.set_theme(theme);
                let parent = tree.content();
                let mut cx = BuildCx {
                    parent,
                    tree: &mut tree,
                    queue: &queue,
                    text: &mut text_system,
                    theme: Some((theme, None)),
                };
                run_once(root).build(&mut cx);
                (
                    size,
                    safe_area,
                    keyboard_inset,
                    input,
                    back,
                    zoom,
                    modifiers,
                    window_handle,
                    theme,
                )
            });
        Ui {
            window_handle,
            system_appearance: appearance,
            worn: (Scheme::default(), appearance),
            theme,
            tree,
            size,
            viewport,
            safe_area,
            insets: Edges::ZERO,
            keyboard_inset,
            keyboard: 0.0,
            input,
            convention,
            back,
            device_scale,
            zoom,
            zoomed: 1.0,
            queue,
            scope,
            cache: PaintCache::new(1.0),
            text_system,
            pointer: None,
            outside: false,
            gesture: Gesture::Idle,
            trackpad: ScrollDrag::default(),
            modifiers,
            clicks: None,
            clock,
            committed_clear: None,
            committed_scale: None,
            pixels: None,
            laid_out: None,
            committed_size: None,
            shortcuts: Vec::new(),
            measuring: FrameTiming::default(),
            committed_timing: FrameTiming::default(),
            frame_timing: FrameTiming::default(),
            frame_observers,
            explained: Vec::new(),
            explaining: None,
            journal: None,
            session: Session::default(),
        }
    }

    fn mutate<T>(&mut self, f: impl FnOnce(&mut Tree) -> T) -> T {
        self.with_text(|tree, _| f(tree))
    }

    fn with_text<T>(&mut self, f: impl FnOnce(&mut Tree, &mut TextSystem) -> T) -> T {
        self.scope
            .run(|| batch(|| f(&mut self.tree, &mut self.text_system)))
    }

    fn set_pinned(&self, pinned: Option<f64>) -> Clock {
        let previous = self.clock.get();
        self.clock.set(Clock { pinned, ..previous });
        previous
    }

    fn pin(&self, now: f64) -> Turn {
        let previous = self.set_pinned(Some(now));
        Turn {
            clock: self.clock.clone(),
            previous,
        }
    }

    fn turn(&self) -> Turn {
        self.pin(self.time())
    }

    pub fn update(&mut self) -> bool {
        self.set_pinned(None);
        self.step(self.time())
    }

    pub fn update_at(&mut self, now: f64) -> bool {
        self.set_pinned(Some(now));
        self.step(now)
    }

    fn catch_up(&mut self) {
        let now = self.time();
        if self.tree.layers.read().time() >= now {
            return;
        }
        self.tree.layers.advance(now);
        self.scope.run(|| self.tree.publish_motions());
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn pin_clock(&mut self, now: f64) {
        self.set_pinned(Some(now));
    }

    fn step(&mut self, now: f64) -> bool {
        let _update = trace_span!("update").entered();
        let _turn = self.pin(now);
        let animating = self.tree.layers.read().is_animating();
        self.timed(|t| &mut t.advance, |ui| ui.advance(now));
        self.timed(|t| &mut t.flush, Ui::flush);
        self.timed(|t| &mut t.publish, Ui::publish);
        self.timed(|t| &mut t.flush, Ui::flush);
        self.settle_layout();
        self.mutate(Tree::sync_links);
        self.mutate(Tree::demote_settled);
        let changed = self.timed(|t| &mut t.paint, Ui::paint);
        self.timed(
            |t| &mut t.surfaces,
            |ui| ui.tree.place_surfaces(ui.cache.scale),
        );
        animating || changed
    }

    fn advance(&mut self, now: f64) {
        let drag_scroll = self.drag_scroll_at(now);
        self.with_text(|tree, text| {
            tree.layers.advance(now);
            tree.tick_caret(now);
            tree.tick_selection(now, text);
            if let Some((layer, by)) = drag_scroll {
                tree.scroll_by(layer, Point::new(0.0, by));
            }
        });
        if let Gesture::Dragging(drag) | Gesture::Pending(drag) = &mut self.gesture {
            drag.ticked = now;
        }
    }

    fn timed<T>(
        &mut self,
        phase: fn(&mut FrameTiming) -> &mut Duration,
        run: impl FnOnce(&mut Ui) -> T,
    ) -> T {
        let started = Instant::now();
        let value = run(self);
        *phase(&mut self.measuring) += started.elapsed();
        value
    }

    fn settle_layout(&mut self) {
        for pass in 0..=MAX_RELAYOUTS {
            if !self.timed(|t| &mut t.layout, Ui::layout) {
                break;
            }
            self.tree.stats.relayouts += u64::from(pass > 0);
            self.timed(|t| &mut t.publish, Ui::publish);
            self.timed(|t| &mut t.flush, Ui::flush);
            if pass == MAX_RELAYOUTS && self.tree.dirty().needs_layout() {
                warn!(
                    passes = MAX_RELAYOUTS,
                    "layout did not settle: a container's size depends on how its content responds to that size"
                );
            }
        }
        self.tree.clear_pending_scroll();
    }

    pub fn flush(&mut self) {
        let _turn = self.turn();
        self.catch_up();
        poll_tasks();
        loop {
            let tree = &mut self.tree;
            self.scope.run(|| {
                batch(|| {
                    while let Some((patch, origin)) = self.queue.pop() {
                        let theme = tree.theme().map(|theme| (theme, None));
                        let parent = tree.content();
                        let traced = self.explaining.as_ref().map(|_| {
                            tree.probe();
                            (patch.target(), tree.stats.elements_created)
                        });
                        patch.apply(&mut BuildCx {
                            parent,
                            tree,
                            queue: &self.queue,
                            text: &mut self.text_system,
                            theme,
                        });
                        tree.stats.patches += 1;
                        if let Some(((element, change), created)) = traced {
                            let target = element.map_or_else(
                                || "window".to_owned(),
                                |element| tree.describe(element),
                            );
                            self.explained.push(PatchEvent {
                                origin,
                                target,
                                change,
                                created: tree.stats.elements_created - created,
                                invalidated: tree.take_probe(),
                            });
                        }
                    }
                    tree.settle_focus();
                });
            });
            self.apply_zoom();
            self.apply_appearance();
            if self.queue.is_empty() {
                break;
            }
        }
        self.mutate(Tree::resolve_styles);
        if self.mutate(Tree::claim_pending_autofocus) {
            return self.flush();
        }
        self.scope.run(|| self.tree.publish_bindings());
    }

    fn publish(&mut self) {
        let _publish = trace_span!("publish").entered();
        self.scope.run(|| self.tree.publish());
    }

    fn layout(&mut self) -> bool {
        self.laid_out = Some(self.pixel_size());
        let measured = self.with_text(|tree, text| {
            tree.layout(text)?
                .into_iter()
                .for_each(MeasuredRows::deliver);
            Some(())
        });
        if measured.is_none() {
            return false;
        }
        if self.pointer.is_some() {
            let _hover = trace_span!("hover").entered();
            let pointer = self.pointer;
            self.mutate(|tree| tree.set_pointer(pointer));
        }
        true
    }

    fn paint(&mut self) -> bool {
        self.scope
            .run(|| batch(|| self.tree.paint(&mut self.cache, &mut self.text_system)))
    }

    pub fn reset_compositor(&mut self) {
        self.committed_size = None;
        self.committed_scale = None;
        self.committed_clear = None;
        self.tree.layers.write().invalidate();
        self.repaint_all();
    }

    pub fn repaint_all(&mut self) {
        self.cache.restart();
        self.tree.invalidate_paint();
    }

    pub fn set_visible(&mut self, visible: bool) {
        let scale = self.cache.scale;
        self.mutate(|tree| {
            tree.set_window_visible(visible);
            tree.place_surfaces(scale);
        });
    }

    pub fn has_surfaces(&self) -> bool {
        self.tree.layers.read().has_surfaces()
    }

    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.system_appearance = appearance;
        self.apply_appearance();
    }

    fn apply_appearance(&mut self) {
        let mode = self.window_handle.appearance_mode.get_untracked();
        let appearance = mode.resolve(self.system_appearance);
        let scheme = self.window_handle.scheme.get_untracked();
        let (before, worn) = (self.worn, (scheme, appearance));
        if before == worn {
            return;
        }
        self.worn = worn;
        self.window_handle.appearance.set_if_changed(appearance);
        if self.theme.get_untracked() == before.0.palette(before.1).map(Color::from) {
            self.theme.set(scheme.palette(appearance));
        }
    }

    pub fn set_route(&mut self, route: impl Into<String>) {
        self.window_handle.route.set_if_changed(route.into());
    }

    pub fn set_locale(&mut self, locale: impl Into<Locale>) {
        self.window_handle.set_locale(locale);
    }

    pub fn set_focused(&mut self, focused: bool) {
        if !focused {
            self.pointer_cancel();
            self.scroll_release();
        }
        if self.window_handle.focused.set_if_changed(focused)
            && focused
            && self.tree.focused().is_none()
        {
            self.mutate(Tree::activate_view);
        }
    }

    pub fn take_window_commands(&mut self) -> Vec<WindowCommand> {
        let mut commands = Vec::new();
        for sent in self.queue.take_sent() {
            match sent {
                Sent::Window(command) => commands.push(command),
                Sent::Copy(text) => self.tree.copy_text(&text),
            }
        }
        commands
    }

    pub fn add_font(&mut self, font: impl Into<Font>) -> Vec<String> {
        self.text_system.add_font(font)
    }

    fn drag_scroll_at(&self, now: f64) -> Option<(LayerId, f32)> {
        let (Gesture::Dragging(drag), false) = (&self.gesture, self.outside) else {
            return None;
        };
        let seconds = (now - drag.ticked).clamp(0.0, 0.05) as f32;
        self.tree.drag_scroll_step(drag.element, drag.last, seconds)
    }

    pub fn next_frame(&self) -> Wake {
        let now = self.time();
        let drag_scroll = if let Gesture::Dragging(drag) = &self.gesture {
            let at = drag.ticked + DRAG_SCROLL_FRAME;
            self.drag_scroll_at(at).map_or(Wake::Idle, |_| Wake::At(at))
        } else {
            Wake::Idle
        };
        let tree = &self.tree;
        self.pending_in(tree)
            .sooner(drag_scroll)
            .sooner(tree.caret_wake(now))
            .sooner(tree.selection_wake(now))
    }

    pub fn activity(&self) -> Wake {
        let tree = &self.tree;
        let rests = tree.layers.read().rests_at().map_or(Wake::Idle, Wake::At);
        self.pending_in(tree).sooner(rests)
    }

    fn pending_in(&self, tree: &Tree) -> Wake {
        if !self.queue.is_empty() || tree.dirty() != Dirty::None || tree.following() {
            return Wake::Now;
        }
        let deadline = tree.layers.completion_deadline().into_iter();
        let crossing = tree.fence_crossing(self.time());
        deadline
            .chain(crossing)
            .chain(tree.settle_deadline(self.time()))
            .reduce(f64::min)
            .map_or(Wake::Idle, Wake::At)
    }

    pub fn is_animating(&self) -> bool {
        self.tree.layers.read().is_animating()
    }

    pub fn set_size(&mut self, size: Size) {
        self.viewport = size;
        self.pixels = None;
        self.rescale();
    }

    pub fn resize(&mut self, pixels: (u32, u32), scale: f32) {
        self.device_scale.set_if_changed(scale);
        let viewport = Size::new(pixels.0 as f32 / scale, pixels.1 as f32 / scale);
        if viewport != self.viewport {
            self.lift(Input::Size(viewport));
        }
        self.viewport = viewport;
        self.pixels = Some(pixels);
        self.rescale();
    }

    pub fn pixel_size(&self) -> (u32, u32) {
        let scale = self.device_scale.get_untracked();
        self.pixels.unwrap_or((
            (self.viewport.width * scale).round() as u32,
            (self.viewport.height * scale).round() as u32,
        ))
    }

    pub fn set_safe_area(&mut self, insets: Edges) {
        self.insets = insets;
        self.rescale();
    }

    pub fn set_keyboard_inset(&mut self, inset: f32) {
        self.keyboard = inset.max(0.0);
        self.rescale();
    }

    pub fn convention(&self) -> KeyConvention {
        self.convention
    }

    pub fn set_input(&mut self, input: InputKind) {
        self.input.set_if_changed(input);
        self.mutate(Tree::sync_inputs);
    }

    pub fn input_kind(&self) -> InputKind {
        self.input.get_untracked()
    }

    pub fn set_device_scale(&mut self, scale: f32) {
        self.device_scale.set_if_changed(scale);
        self.rescale();
    }

    fn apply_zoom(&mut self) {
        let zoom = self.zoom.get_untracked();
        let zoom = if zoom.is_finite() && zoom > 0.0 {
            zoom
        } else {
            1.0
        };
        if zoom == self.zoomed {
            return;
        }
        let ratio = self.zoomed / zoom;
        self.pointer = self
            .pointer
            .map(|pointer| Point::new(pointer.x * ratio, pointer.y * ratio));
        self.zoomed = zoom;
        self.rescale();
    }

    fn rescale(&mut self) {
        let scale = self.device_scale.get_untracked() * self.zoomed;
        if self.cache.scale != scale {
            self.cache.scale = scale;
            self.tree.invalidate_paint();
        }
        let size = Size::new(
            self.viewport.width / self.zoomed,
            self.viewport.height / self.zoomed,
        );
        self.size.set_if_changed(size);
        self.tree.set_size(size);
        self.safe_area.set_if_changed(Edges {
            top: self.insets.top / self.zoomed,
            right: self.insets.right / self.zoomed,
            bottom: self.insets.bottom / self.zoomed,
            left: self.insets.left / self.zoomed,
        });
        self.keyboard_inset
            .set_if_changed(self.keyboard / self.zoomed);
    }

    pub fn clear_color(&self) -> Color {
        self.tree.root_background().unwrap_or_else(|| {
            self.scope
                .run(|| Theme::current().with_untracked(|palette| palette.canvas))
        })
    }

    pub fn scale(&self) -> f32 {
        self.cache.scale
    }

    pub fn time(&self) -> f64 {
        self.clock.get().now()
    }

    pub fn set_epoch(&mut self, epoch: Instant) {
        let current = self.clock.get();
        self.clock.set(Clock { epoch, ..current });
    }

    pub fn commit(&mut self) -> Commit {
        let _commit = trace_span!("commit").entered();
        let started = Instant::now();
        let clear = self.clear_color();
        let scale = self.cache.scale;
        let size = self.laid_out.unwrap_or_else(|| self.pixel_size());
        let (surfaces, layers) = {
            let tree = &mut self.tree;
            (tree.take_surface_ops(), tree.layers.commit())
        };
        let commit = Commit {
            size: (self.committed_size.replace(size) != Some(size)).then_some(size),
            scale: (self.committed_scale.replace(scale) != Some(scale)).then_some(scale),
            clear: (self.committed_clear.replace(clear) != Some(clear)).then_some(clear),
            atlas: self.cache.atlas.take_uploads(),
            surfaces,
            ..layers
        };
        self.measuring.commit += started.elapsed();
        self.committed_timing.absorb(take(&mut self.measuring));
        commit
    }

    pub fn handle(&mut self, event: CompositorEvent) {
        match event {
            CompositorEvent::Surface(id, status) => {
                self.mutate(|tree| tree.surface_status(id, status));
            }
            CompositorEvent::Presented(frame) => {
                let ui = take(&mut self.committed_timing);
                let Some(composite) = frame.composite else {
                    return;
                };
                self.frame_timing = FrameTiming { composite, ..ui };
                let (observers, timing) = (self.frame_observers, self.frame_timing);
                self.scope
                    .run(|| batch(|| untrack(|| observers.notify(timing))));
            }
            CompositorEvent::Handed | CompositorEvent::Closed => {}
        }
    }

    pub fn frame_timing(&self) -> FrameTiming {
        self.frame_timing
    }

    pub fn stats(&self) -> FrameStats {
        FrameStats {
            text: self.text_system.stats(),
            reactive: stats(),
            ..self.tree.stats()
        }
    }

    pub fn outline(&self) -> Outline {
        self.tree.outline()
    }

    pub fn inspect_at(&self, position: Point) -> Option<String> {
        self.tree.inspect_at(position)
    }

    pub fn pointer(&self) -> Option<Point> {
        self.pointer
    }

    pub fn size(&self) -> Size {
        self.viewport
    }

    pub fn since_press(&self) -> Option<f64> {
        self.clicks.map(|(at, _, _)| self.time() - at)
    }

    pub fn target_at(&self, position: Point) -> Target {
        self.tree.target_at(position)
    }

    pub fn record(&mut self, journal: Journal) {
        self.journal = Some(Box::new(journal));
    }

    pub fn lift_input(&mut self, lifting: bool) {
        if let Some(journal) = &mut self.journal {
            journal.lifting = lifting;
        }
    }

    pub fn journal(&self) -> Option<&Journal> {
        self.journal.as_deref()
    }

    pub fn journal_mut(&mut self) -> Option<&mut Journal> {
        self.journal.as_deref_mut()
    }

    pub fn journaled<T>(&mut self, act: impl FnOnce(&mut Journal, &Ui) -> T) -> Option<T> {
        let mut journal = self.journal.take()?;
        let done = act(&mut journal, self);
        self.journal = Some(journal);
        Some(done)
    }

    fn lift(&mut self, input: Input<'_>) {
        self.journaled(|journal, ui| journal.input(ui, input));
    }

    pub(crate) fn snapshot(&self) -> Snapshot {
        (self.outline(), self.stats())
    }

    pub fn texts(&self) -> Vec<String> {
        self.tree.texts()
    }

    pub fn busy(&self) -> Vec<String> {
        let mut reasons = Vec::new();
        if !self.queue.is_empty() {
            reasons.push("patches are queued".to_owned());
        }
        let tree = &self.tree;
        match tree.dirty() {
            Dirty::None => {}
            Dirty::Composite => reasons.push("a layer changed".to_owned()),
            Dirty::Paint => reasons.push("a paint is pending".to_owned()),
            Dirty::Layout => reasons.push("a layout is pending".to_owned()),
        }
        if tree.following() {
            reasons.push("a view follows a moving layer".to_owned());
        }
        let animating = tree.animating();
        if !animating.is_empty() {
            let shown: Vec<&str> = animating
                .iter()
                .take(BUSY_SHOWN)
                .map(String::as_str)
                .collect();
            let more = animating.len().saturating_sub(BUSY_SHOWN);
            let rest = if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            };
            reasons.push(format!("animating: {}{rest}", shown.join(", ")));
        } else if tree.layers.read().is_animating() {
            reasons.push("a motion value is animating".to_owned());
        }
        reasons
    }

    pub fn start_explaining(&mut self) {
        self.explained.clear();
        self.explaining = Some(self.stats());
        self.queue.trace(true);
        take_stale_reads();
        start_trace();
    }

    pub fn take_explanation(&mut self) -> Explanation {
        self.queue.trace(false);
        let before = self.explaining.take().unwrap_or_else(|| self.stats());
        Explanation {
            reactive: take_trace(),
            patches: take(&mut self.explained),
            stale_reads: take_stale_reads(),
            work: self.stats() - before,
        }
    }

    pub fn bounds_of(&self, name: &str) -> Option<Rect> {
        self.bounds_of_all(name).into_iter().next()
    }

    pub fn bounds_of_all(&self, name: &str) -> Vec<Rect> {
        self.tree.bounds_of_all(name)
    }

    pub fn named_bounds(&self) -> Vec<(String, Rect)> {
        self.tree.named_bounds()
    }

    pub fn text_of(&self, name: &str) -> Option<String> {
        self.tree.text_of(name)
    }

    pub fn text_bounds(&self, needle: &str) -> Option<Rect> {
        self.tree.text_bounds(needle)
    }

    pub fn text_index_at(&self, position: Point) -> Option<usize> {
        let tree = &self.tree;
        tree.hit_test(position)
            .iter()
            .rev()
            .find_map(|id| tree.text_hit(*id, position))
            .map(|hit| hit.index)
    }

    pub fn bounds_at(&self, position: Point) -> Option<Rect> {
        let tree = &self.tree;
        let hit = tree.hit_test(position);
        hit.last().map(|id| tree.window_bounds(*id))
    }

    pub fn text_cursor_area(&self) -> Option<Rect> {
        self.tree.caret_area()
    }

    pub fn editor(&self) -> Option<Editor<'_>> {
        self.tree.editor()
    }

    pub fn touch_editor(&self) -> Option<Editor<'_>> {
        self.input_kind()
            .is_touch()
            .then(|| self.tree.touch_editor())
            .flatten()
    }

    pub fn focus_touch_editor(&mut self) {
        if let Some(editor) = self.touch_editor() {
            let id = editor.id().0;
            self.mutate(|tree| tree.set_focus(Some(id), false));
            self.flush();
        }
    }

    pub fn edit_text(&mut self, transaction: EditTransaction) -> bool {
        let _turn = self.turn();
        self.flush();
        self.tree
            .focused()
            .is_some_and(|id| self.edit(id, [EditOp::Transact(transaction)]))
    }

    pub fn cursor(&self) -> Cursor {
        self.tree.cursor()
    }

    pub fn has_focus(&self) -> bool {
        self.tree.focused().is_some()
    }

    pub fn accepts_text(&self) -> bool {
        let tree = &self.tree;
        self.has_focus() && !tree.listeners(&tree.key_path(), On::Ime).is_empty()
    }

    pub fn accessibility_tree(&mut self) -> TreeUpdate {
        self.tree.access_tree(self.cache.scale)
    }

    pub fn accessibility_update(&mut self) -> Option<TreeUpdate> {
        self.tree.access_update(self.cache.scale)
    }

    pub fn stop_accessibility(&mut self) {
        self.tree.stop_access();
    }

    pub fn accessibility_action(&mut self, request: ActionRequest) -> bool {
        let _turn = self.turn();
        if request.target_tree != TreeId::ROOT {
            return false;
        }
        self.flush();
        let Some((id, path)) = self.tree.access_target(request.target_node) else {
            return false;
        };
        match (request.action, request.data) {
            (Action::Focus, _) => {
                self.invoke_tree(|tree| tree.set_focus(Some(id), true));
                self.tree.focused() == Some(id)
            }
            (Action::Blur, _) => {
                self.clear_focus();
                true
            }
            (Action::Click, _) => {
                let clicked = !self.tree.listeners(&path, On::Click).is_empty();
                let position = self.tree.window_bounds(id).center();
                self.clicks = None;
                self.dispatch(&path, On::Click, position, PointerButton::Primary);
                clicked
            }
            (Action::Increment, _) => self.invoke_on(&path, &Increment),
            (Action::Decrement, _) => self.invoke_on(&path, &Decrement),
            (Action::SetTextSelection, Some(ActionData::SetTextSelection(selection))) => {
                let Some(selection) =
                    self.tree
                        .resolve_selection(id, request.target_node, selection)
                else {
                    return false;
                };
                self.edit(id, [EditOp::SetSelection(selection)])
            }
            (Action::SetValue, Some(ActionData::Value(value))) => {
                self.edit(id, [EditOp::SelectAll, EditOp::Insert(value.into())])
            }
            (Action::ReplaceSelectedText, Some(ActionData::Value(value))) => {
                self.edit(id, [EditOp::Insert(value.into())])
            }
            (Action::ScrollIntoView, _) => {
                self.invoke_tree(|tree| tree.reveal(id));
                true
            }
            _ => false,
        }
    }

    fn invoke_tree<T>(&mut self, f: impl FnOnce(&mut Tree) -> T) -> T {
        let result = self.mutate(f);
        self.flush();
        result
    }

    fn invoke_on(&mut self, path: &[ElementId], action: &dyn Any) -> bool {
        let handlers = self.tree.action_handlers(path, action.type_id());
        self.invoke_action(action, &handlers)
    }

    fn edit<const N: usize>(&mut self, id: ElementId, ops: [EditOp; N]) -> bool {
        if !self.tree.accepts_value(id) {
            return false;
        }
        for op in ops {
            self.queue.push(Patch::Edit(id, op));
        }
        self.flush();
        true
    }

    fn emit(&mut self, listeners: &Listeners, event: Event<'_>) {
        self.scope.run(|| emit(listeners, event, |_| {}));
        self.flush();
    }

    pub fn set_clipboard(&mut self, clipboard: impl Clipboard + 'static) {
        self.tree.set_clipboard(Box::new(clipboard));
    }

    pub fn clear_focus(&mut self) {
        let _turn = self.turn();
        self.flush();
        if self.tree.is_composing() {
            self.ime(ImeEvent::Preedit {
                text: String::new(),
                cursor: None,
            });
        }
        self.invoke_tree(|tree| tree.set_focus(None, false));
    }

    pub fn set_modifiers(&mut self, modifiers: Modifiers) {
        let _turn = self.turn();
        let modifiers = self.convention.resolve(modifiers);
        if self.modifiers.get_untracked() != modifiers {
            self.modifiers.set(modifiers);
            self.refresh_pointer();
        }
    }

    pub fn focus_next(&mut self, reverse: bool) -> bool {
        let _turn = self.turn();
        self.flush();
        self.invoke_tree(|tree| tree.focus_next(reverse))
    }

    pub fn dispatch_action<T: Any>(&mut self, action: T) -> bool {
        self.dispatch_action_ref(&action)
    }

    pub(crate) fn dispatch_action_ref(&mut self, action: &dyn Any) -> bool {
        let _turn = self.turn();
        self.flush();
        let path = self.tree.focus_path();
        let handlers = self.tree.action_handlers(&path, action.type_id());
        if handlers.is_empty()
            && let Some(action) = action.downcast_ref::<EditAction>()
            && self.mutate(|tree| tree.select_edit(&path, *action))
        {
            self.flush();
            return true;
        }
        self.invoke_action(action, &handlers)
    }

    fn invoke_action(&mut self, action: &dyn Any, handlers: &[ActionHandler]) -> bool {
        self.invoke(|| handlers.iter().for_each(|handler| handler(action)));
        !handlers.is_empty()
    }

    pub(crate) fn invoke(&mut self, f: impl FnOnce()) {
        let _turn = self.turn();
        self.scope.run(|| batch(f));
        self.flush();
    }

    pub fn key_down(&mut self, event: KeyEvent) -> bool {
        let _turn = self.turn();
        let event = event.with_convention(self.convention);
        self.lift(Input::Key(&event));
        if event.key == Key::Escape && matches!(self.gesture, Gesture::Dragging(_)) {
            self.finish(Finish::Cancel);
            return true;
        }
        self.flush();
        if event.key == Key::Enter && self.tree.is_composing() {
            return true;
        }
        if self.key_event(&event, On::KeyDown) {
            return true;
        }
        let path = self.tree.binding_path();
        if let Some((action, handlers)) = self.tree.binding(&path, &event) {
            return self.invoke_action(&*action, &handlers);
        }
        let selected = if event.key == Key::Escape {
            self.mutate(|tree| tree.escape_selection(&path))
        } else {
            EditAction::from_key(&event)
                .is_some_and(|action| self.mutate(|tree| tree.select_edit(&path, action)))
        };
        if selected {
            self.flush();
            return true;
        }
        if !self.tree.in_modal(&path) {
            let shortcut = self
                .shortcuts
                .iter()
                .find(|(chord, _)| chord.matches(&event))
                .map(|(_, item)| item.clone());
            if let Some(item) = shortcut {
                return item.dispatch(self);
            }
            if event.key == Key::Escape && self.go_back() {
                return true;
            }
        }
        let Modifiers {
            shift,
            ctrl,
            alt,
            meta,
            ..
        } = event.modifiers;
        event.key == Key::Tab && !(ctrl || alt || meta) && self.focus_next(shift)
    }

    pub fn go_back(&mut self) -> bool {
        let _turn = self.turn();
        let back = self.back;
        let handled = self.scope.run(|| back.go_back());
        if handled {
            self.flush();
        }
        handled
    }

    pub fn bind_menus(&mut self, menus: &[Menu]) {
        self.shortcuts = MenuItem::shortcuts(menus);
    }

    #[track_caller]
    pub fn press_chord(&mut self, chord: impl IntoChord) -> bool {
        let Chord { key, modifiers } = chord.into_chord();
        let modifiers = self.convention.resolve(modifiers);
        let typed = match &key {
            Key::Character(text) if modifiers.shift => Some(text.to_uppercase()),
            Key::Character(text) => Some(text.clone()),
            Key::Space => Some(" ".to_owned()),
            _ => None,
        };
        let mut down = KeyEvent::new(key.clone()).with_modifiers(modifiers);
        if let Some(typed) = typed.filter(|_| !(modifiers.ctrl || modifiers.alt || modifiers.meta))
        {
            down = down.with_text(typed);
        }
        let handled = self.key_down(down);
        self.key_up(KeyEvent::new(key).with_modifiers(modifiers));
        handled
    }

    pub fn key_up(&mut self, event: KeyEvent) -> bool {
        let _turn = self.turn();
        let event = event.with_convention(self.convention);
        self.key_event(&event, On::KeyUp)
    }

    fn key_event(&mut self, event: &KeyEvent, on: On) -> bool {
        self.set_modifiers(event.modifiers);
        self.bubble(on, Event::Key(event));
        event.stopped.get()
    }

    pub fn ime(&mut self, event: ImeEvent) {
        let _turn = self.turn();
        if let ImeEvent::Commit(text) = &event {
            self.lift(Input::Text(text));
        }
        self.bubble(On::Ime, Event::Ime(&event));
    }

    fn bubble(&mut self, on: On, event: Event<'_>) {
        self.flush();
        let tree = &self.tree;
        let listeners = match on {
            On::KeyDown | On::KeyUp | On::Ime => tree.listeners(&tree.key_path(), on),
            On::FileDrop if self.pointer.is_none() => tree.listeners(&tree.focus_path(), on),
            _ => tree.listeners(tree.hover_path(), on),
        };
        self.emit(&listeners, event);
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        self.scope.dispose();
    }
}
