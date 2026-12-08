use super::commit::Debt;
use super::pacing::{FramePacing, Pacing};
use super::{Commit, Compositor, CompositorEvent, SurfaceOp};
use crate::timing::CompositeTiming;
#[cfg(not(target_arch = "wasm32"))]
use rouge_render::GpuError;
#[cfg(not(target_arch = "wasm32"))]
use rouge_render::headless::{Image, read_texture};
use rouge_render::{
    Acquire, Color, Command, Gpu, Pipelines, Presenting, Rect, RenderMemory, RenderStats, Renderer,
    SurfaceId, SurfaceStatus, Surfaces, Target, TextureFormat, Trim, Viewport,
};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
use tracing::{trace, trace_span};
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowConfig {
    pub interval: Duration,
    pub visible: bool,
    pub pacing: Pacing,
}

pub enum Message {
    Open(WindowId, Target, WindowConfig),
    Configure(WindowId, WindowConfig),
    Commit(WindowId, Commit),
    Close(WindowId),
    Detach(WindowId, Sender<()>),
    Attach(WindowId, Target),
    Reconnect(Gpu),
    Trim(WindowId),
    Applied(WindowId),
    Resizing(WindowId),
    #[cfg(not(target_arch = "wasm32"))]
    Capture(WindowId, f64, Captured),
    Wake,
    Shutdown,
}

#[cfg(not(target_arch = "wasm32"))]
pub type Captured = Box<dyn FnOnce(Option<Result<Image, GpuError>>) + Send>;

struct Window {
    id: WindowId,
    compositor: Compositor,
    renderer: Renderer,
    target: Option<Target>,
    config: WindowConfig,
    pacing: FramePacing,
    clear: Color,
    scale: f32,
    size: (u32, u32),
    debt: Debt,
    surfaced: bool,
}

impl Window {
    fn ready(&self) -> bool {
        let target = self.target.as_ref();
        self.config.visible && !self.debt.held() && target.is_some_and(|target| !target.pending())
    }

    fn wake_at(&self, now: f64) -> Option<f64> {
        if !self.ready() {
            return None;
        }
        let want = if self.debt.due() || self.surfaced {
            now
        } else {
            self.compositor.next_change()?
        };
        let settled = self.debt.settled();
        Some(if settled {
            want.max(self.pacing.due_at())
        } else {
            want
        })
    }

    fn answer(
        &mut self,
        composite: Option<CompositeTiming>,
    ) -> Option<(WindowId, CompositorEvent)> {
        let size = self.target.as_ref().map_or(self.size, Target::size);
        let frame = self.debt.answer(size, composite)?;
        Some((self.id, CompositorEvent::Presented(frame)))
    }

    fn unseen(&mut self) -> Option<(WindowId, CompositorEvent)> {
        let blind = !self.config.visible || self.target.is_none();
        blind.then(|| self.answer(None)).flatten()
    }

    fn fit(&mut self, gpu: &Gpu) {
        let (id, (width, height)) = (self.id, self.size);
        let Some(target) = self.target.as_mut().filter(|target| !target.pending()) else {
            return;
        };
        if target.size() != (width, height) {
            target.resize(gpu, width, height);
            trace!(target: "rouge::resize", window = ?id, width, height, "target resized");
        }
    }
}

type Status = (WindowId, SurfaceId, SurfaceStatus);

pub struct CompositorActor {
    gpu: Gpu,
    surfaces: Surfaces,
    windows: Vec<Window>,
    pipelines: Vec<(TextureFormat, Rc<Pipelines>)>,
    events: Vec<(WindowId, CompositorEvent)>,
    status: Sender<Status>,
    statuses: Receiver<Status>,
    stats: RenderStats,
}

impl CompositorActor {
    pub fn new(gpu: Gpu, surfaces: Surfaces) -> Self {
        let (status, statuses) = channel();
        CompositorActor {
            gpu,
            surfaces,
            windows: Vec::new(),
            pipelines: Vec::new(),
            events: Vec::new(),
            status,
            statuses,
            stats: RenderStats::default(),
        }
    }

    /// A renderer for `format`, sharing this device's layouts, samplers and
    /// compiled shaders with every window that already uses that format.
    fn renderer(&mut self, format: TextureFormat) -> Renderer {
        let shared = (self.pipelines.iter())
            .find(|(known, _)| *known == format)
            .map(|(_, pipelines)| pipelines.clone());
        let pipelines = shared.unwrap_or_else(|| {
            let pipelines = Rc::new(Pipelines::new(&self.gpu, format));
            self.pipelines.push((format, pipelines.clone()));
            pipelines
        });
        Renderer::sharing(&self.gpu, pipelines)
    }

    pub fn into_targets(self) -> Vec<Target> {
        self.windows
            .into_iter()
            .filter_map(|window| window.target)
            .collect()
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    pub fn surfaces(&mut self) -> &mut Surfaces {
        &mut self.surfaces
    }

    pub fn stats(&self) -> RenderStats {
        self.stats
    }

    pub fn memory(&self, window: WindowId) -> Option<RenderMemory> {
        let open = self.windows.iter().find(|open| open.id == window)?;
        Some(open.renderer.memory())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn image(&self, window: WindowId) -> Option<Result<Image, GpuError>> {
        let open = self.windows.iter().find(|open| open.id == window)?;
        Some(read_texture(&self.gpu, open.target.as_ref()?.texture()?))
    }

    pub fn commands(&mut self, window: WindowId, now: f64) -> Option<Vec<Command>> {
        let open = find(&mut self.windows, window)?;
        let scene = (open.compositor).scene(None, open.scale, now);
        Some(scene.commands.to_vec())
    }

    pub fn handle(&mut self, message: Message) {
        match message {
            Message::Open(id, target, config) => {
                let renderer = self.renderer(target.format());
                let size = target.size();
                self.windows.retain(|open| open.id != id);
                self.windows.push(Window {
                    id,
                    compositor: Compositor::default(),
                    renderer,
                    target: Some(target),
                    config,
                    pacing: FramePacing::new(config.interval, config.pacing),
                    clear: Color::TRANSPARENT,
                    scale: 1.0,
                    size,
                    debt: Debt::default(),
                    surfaced: false,
                });
            }
            Message::Configure(id, config) => {
                let Some(window) = find(&mut self.windows, id) else {
                    return;
                };
                window.config = config;
                window.pacing.set(config.interval, config.pacing);
                self.events.extend(window.unseen());
            }
            Message::Commit(id, commit) => self.commit(id, commit),
            Message::Close(id) => {
                self.windows.retain(|open| open.id != id);
                self.events.push((id, CompositorEvent::Closed));
            }
            Message::Detach(id, reply) => {
                let Some(window) = find(&mut self.windows, id) else {
                    return;
                };
                drop(window.target.take());
                window.renderer.trim(Trim::LowMemory);
                self.events.extend(window.unseen());
                let _ = reply.send(());
            }
            Message::Attach(id, target) => {
                let format = target.format();
                let known = (self.windows.iter()).find(|open| open.id == id);
                let Some(stale) = known.map(|open| open.renderer.format() != format) else {
                    return;
                };
                // A replacement surface may have negotiated a different format
                // than the one this window's pipelines were built for.
                let replacement = stale.then(|| self.renderer(format));
                let gpu = self.gpu.clone();
                let Some(window) = find(&mut self.windows, id) else {
                    return;
                };
                if let Some(renderer) = replacement {
                    window.renderer = renderer;
                }
                window.target = Some(target);
                window.fit(&gpu);
                window.pacing.reset();
                window.debt.lose();
            }
            Message::Reconnect(gpu) => self.reconnect(gpu),
            Message::Trim(id) => {
                if let Some(window) = find(&mut self.windows, id) {
                    window.renderer.trim(Trim::LowMemory);
                }
            }
            Message::Applied(id) => {
                if let Some(window) = find(&mut self.windows, id)
                    && let Some(target) = &mut window.target
                {
                    target.applied();
                    window.fit(&self.gpu);
                }
            }
            Message::Resizing(id) => {
                if let Some(window) = find(&mut self.windows, id) {
                    window.debt.require();
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            Message::Capture(id, now, reply) => reply(self.capture(id, now)),
            Message::Wake | Message::Shutdown => {}
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn capture(&mut self, id: WindowId, now: f64) -> Option<Result<Image, GpuError>> {
        self.latch();
        let window = find(&mut self.windows, id)?;
        let shot = window.target.as_ref()?.offscreen_like(&self.gpu);
        let (texture, view) = (shot.texture()?, shot.view());
        let (width, height) = shot.size();
        let viewport = Viewport::new(width, height, window.scale);
        let bounds = Rect::new(0.0, 0.0, width as f32, height as f32);
        let scene = (window.compositor).scene(Some(bounds), window.scale, now);
        let (renderer, clear) = (&mut window.renderer, window.clear);
        renderer.draw(now, viewport, clear, scene, &self.surfaces, |_| view);
        window.debt.lose();
        Some(read_texture(&self.gpu, texture))
    }

    /// Moves every window onto a replacement device.
    ///
    /// The renderers are rebuilt here so nothing holds resources from the lost
    /// device. Each window keeps its old format for now; the `Attach` that
    /// follows rebuilds the renderer again if the replacement surface
    /// negotiated a different one.
    fn reconnect(&mut self, gpu: Gpu) {
        self.surfaces.reconnect(&gpu);
        self.gpu = gpu;
        // The cached pipelines, layouts and samplers belong to the device that
        // was lost, so none of them can be reused.
        self.pipelines.clear();
        let formats: Vec<_> = (self.windows.iter())
            .map(|window| window.renderer.format())
            .collect();
        for (index, format) in formats.into_iter().enumerate() {
            let renderer = self.renderer(format);
            let window = &mut self.windows[index];
            drop(window.target.take());
            window.renderer = renderer;
            let unseen = window.unseen();
            self.events.extend(unseen);
        }
    }

    fn commit(&mut self, id: WindowId, commit: Commit) {
        let Some(window) = find(&mut self.windows, id) else {
            return;
        };
        window.renderer.upload_atlas(&commit.atlas);
        for op in commit.surfaces {
            match op {
                SurfaceOp::Attach(source) => {
                    let (surface, status) = (source.id(), self.status.clone());
                    self.surfaces.attach(source, move |update| {
                        let _ = status.send((id, surface, update));
                    });
                }
                SurfaceOp::Place(surface, placement) => self.surfaces.place(surface, placement),
                SurfaceOp::Detach(surface) => self.surfaces.detach(surface),
            }
        }
        (window.compositor).apply(commit.layers, commit.content, &mut self.surfaces);
        window.renderer.release_lists(&window.compositor.retired());
        window.clear = commit.clear.unwrap_or(window.clear);
        let (size, scale) = (
            commit.size.unwrap_or(window.size),
            commit.scale.unwrap_or(window.scale),
        );
        if size != window.size || scale != window.scale {
            (window.size, window.scale) = (size, scale);
            window.fit(&self.gpu);
            window.debt.require();
        }
        window.debt.receive(commit.seq);
        self.events.extend(window.unseen());
    }

    pub fn next_wake(&mut self, now: f64) -> Option<f64> {
        self.latch();
        let maintain = self.surfaces.next_deadline().map(|deadline| {
            now + deadline
                .saturating_duration_since(Instant::now())
                .as_secs_f64()
        });
        let wanting = self.windows.iter().filter_map(|window| window.wake_at(now));
        let expiring = self
            .windows
            .iter()
            .filter_map(|open| open.renderer.next_expiry());
        let warming = self.windows.iter().any(|open| open.renderer.is_warming());
        let wakes = wanting.chain(expiring).chain(maintain);
        wakes.chain(warming.then_some(now)).reduce(f64::min)
    }

    pub fn frame(&mut self, now: f64) -> bool {
        self.latch();
        let mut idle = true;
        for index in 0..self.windows.len() {
            if self.windows[index].wake_at(now).is_some_and(|at| at <= now) {
                self.present(index, now);
                idle = false;
            }
        }
        for window in &mut self.windows {
            if window.renderer.next_expiry().is_some_and(|at| at <= now) {
                window.renderer.trim(Trim::Expired(now));
            }
        }
        if idle {
            let _warm = trace_span!("warm").entered();
            let mut renderers = self.windows.iter_mut().map(|open| &mut open.renderer);
            renderers.any(Renderer::warm_next);
        }
        self.finish();
        !idle
    }

    pub fn finish_warmup(&mut self) {
        for window in &mut self.windows {
            while window.renderer.warm_next() {}
        }
    }

    pub fn draw(&mut self, window: WindowId, now: f64) {
        self.latch();
        if let Some(index) = self.windows.iter().position(|open| open.id == window) {
            self.present(index, now);
        }
        self.finish();
    }

    fn latch(&mut self) {
        let changed = self.surfaces.latch();
        let surfaced = changed || self.surfaces.needs_frame();
        for window in &mut self.windows {
            window.surfaced |= surfaced && window.compositor.model().has_surfaces();
        }
    }

    fn finish(&mut self) {
        self.surfaces.maintain();
        let statuses = self.statuses.try_iter();
        self.events.extend(
            statuses.map(|(window, id, status)| (window, CompositorEvent::Surface(id, status))),
        );
    }

    fn present(&mut self, index: usize, now: f64) {
        let _frame = trace_span!("composite").entered();
        let window = &mut self.windows[index];
        if !window.ready() {
            return;
        }
        let Some(target) = window.target.as_mut() else {
            return;
        };
        let started = Instant::now();
        let (width, height) = target.size();
        let viewport = Viewport::new(width, height, window.scale);
        let bounds = Rect::new(0.0, 0.0, width as f32, height as f32);
        let scene = (window.compositor).scene(Some(bounds), window.scale, now);
        let (gpu, lost, resizing) = (&self.gpu, window.debt.lost(), !window.debt.settled());
        let presenting = Presenting {
            geometry: resizing || window.pacing.geometric(now),
            clear: window.clear,
        };
        let (mut frame, mut retry, mut missed) = (None, false, false);
        let mut acquiring = Duration::ZERO;
        {
            let _encode = trace_span!("encode").entered();
            let acquire = |changed: bool| {
                if !changed && !lost {
                    return None;
                }
                let _acquire = trace_span!("acquire").entered();
                let began = Instant::now();
                let acquired = match target.acquire(gpu, presenting) {
                    Acquire::Frame(acquired) => Some(frame.insert(acquired).view.clone()),
                    Acquire::Retry => {
                        retry = true;
                        None
                    }
                    Acquire::Skip => None,
                };
                missed = acquired.is_none();
                acquiring += began.elapsed();
                acquired
            };
            let (renderer, clear) = (&mut window.renderer, window.clear);
            renderer.draw(now, viewport, clear, scene, &self.surfaces, acquire);
        }
        let encode = started.elapsed().saturating_sub(acquiring);
        let mut present = Duration::ZERO;
        let shown = frame.is_some();
        if let Some(frame) = frame {
            let _present = trace_span!("present").entered();
            let began = Instant::now();
            target.present(&self.gpu, frame, presenting);
            present = began.elapsed();
        }
        let pending = target.pending();
        let presented = now + (acquiring + present).as_secs_f64();
        self.stats = RenderStats {
            emitted: window.compositor.emitted() as u32,
            ..window.renderer.stats()
        };
        trace!(target: "rouge::render", stats = ?self.stats, memory = ?window.renderer.memory());
        if missed {
            window.debt.lose();
        } else {
            window.debt.show();
        }
        if retry {
            return;
        }
        window.pacing.record(presented, encode, resizing && shown);
        window.surfaced = false;
        (self.surfaces).presented(Instant::now(), window.config.interval);
        let composited = CompositeTiming {
            encode,
            acquire: acquiring,
            present,
        };
        let answered = window.answer(Some(composited));
        if answered.is_none() && pending {
            self.events.push((window.id, CompositorEvent::Handed));
        }
        self.events.extend(answered);
    }

    pub fn events(&mut self) -> impl Iterator<Item = (WindowId, CompositorEvent)> + '_ {
        self.events.drain(..)
    }
}

fn find(windows: &mut [Window], id: WindowId) -> Option<&mut Window> {
    windows.iter_mut().find(|window| window.id == id)
}
