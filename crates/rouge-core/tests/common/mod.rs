#![allow(dead_code)]

use rouge_core::access::Role;
use rouge_core::testing::{TestUi, Work, WorkError};
use rouge_core::{
    Animation, AnyEffect, AnyView, BlendMode, Color, CompositorActor, CompositorEvent, Corners,
    Credit, Div, Frame, FrameStats, ImeEvent, Keyframes, Mask, Message, Pacing, Placed, Placement,
    Point, Rect, ShaderEffect, Size, Styled, SurfaceSource, SurfaceStatus, Timing, Ui, View,
    Warmup, WindowConfig, WindowId, div, editable, show, surface, text,
};
use rouge_reactive::{Signal, signal};
use rouge_render::headless::{Image, headless_gpu};
use rouge_render::testing::RecordingPresenter;
use rouge_render::{
    Command, GpuError, Handoff, Presenting, RenderMemory, RenderStats, Surfaces, Target,
};
use std::cell::Cell;
use std::error::Error;
use std::future::Future;
use std::mem::take;
use std::pin::Pin;
use std::sync::mpsc::{Receiver, channel};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

pub(crate) const WINDOW: WindowId = WindowId(0);

const SIZE: (u32, u32) = (100, 100);

pub(crate) const CONFIG: WindowConfig = WindowConfig {
    interval: Duration::from_millis(10),
    visible: true,
    pacing: Pacing::Compositor,
};

type ViewFactory = Box<dyn FnOnce() -> AnyView>;

enum ChildKind {
    None,
    Empty,
    Square,
    View(ViewFactory),
    Surface(SurfaceSource),
}

pub(crate) struct StageBuilder {
    root: Option<ViewFactory>,
    child: ChildKind,
    origin: Point,
    size: Size,
    rasterize: bool,
    transition: Option<Timing>,
    keyframes: Option<Keyframes>,
    warmup: Warmup,
    handoff: Handoff,
    pacing: Pacing,
}

impl Default for StageBuilder {
    fn default() -> Self {
        StageBuilder {
            root: None,
            child: ChildKind::None,
            origin: Point::ZERO,
            size: Size::new(20.0, 20.0),
            rasterize: false,
            transition: None,
            keyframes: None,
            warmup: Warmup::default(),
            handoff: Handoff::Shown,
            pacing: Pacing::Compositor,
        }
    }
}

impl StageBuilder {
    pub(crate) fn root<T: View>(mut self, view: impl FnOnce() -> T + 'static) -> Self {
        self.root = Some(Box::new(move || view().into_any()));
        self
    }

    pub(crate) fn square(mut self) -> Self {
        self.child = ChildKind::Square;
        self
    }

    pub(crate) fn empty_child(mut self) -> Self {
        self.child = ChildKind::Empty;
        self
    }

    pub(crate) fn child<T: View>(mut self, view: impl FnOnce() -> T + 'static) -> Self {
        self.child = ChildKind::View(Box::new(move || view().into_any()));
        self
    }

    pub(crate) fn at(mut self, x: f32, y: f32) -> Self {
        self.origin = Point::new(x, y);
        self
    }

    pub(crate) fn sized(mut self, width: f32, height: f32) -> Self {
        self.size = Size::new(width, height);
        self
    }

    pub(crate) fn rasterize(mut self) -> Self {
        self.rasterize = true;
        self
    }

    pub(crate) fn transition(mut self, timing: impl Into<Timing>) -> Self {
        self.transition = Some(timing.into());
        self
    }

    pub(crate) fn animate(mut self, keyframes: Keyframes) -> Self {
        self.keyframes = Some(keyframes);
        self
    }

    pub(crate) fn surface(mut self, source: SurfaceSource) -> Self {
        self.child = ChildKind::Surface(source);
        self
    }

    pub(crate) fn warm(mut self, warmup: Warmup) -> Self {
        self.warmup = warmup;
        self
    }

    pub(crate) fn paced(mut self, pacing: Pacing) -> Self {
        self.pacing = pacing;
        self
    }

    pub(crate) fn handing_off(mut self) -> Self {
        self.handoff = Handoff::Pending;
        self
    }

    pub(crate) fn shown(self) -> Result<Stage, GpuError> {
        let mut stage = self.build()?;
        stage.frame(0.0);
        stage.frames();
        stage.handed();
        Ok(stage)
    }

    pub(crate) fn build(self) -> Result<Stage, GpuError> {
        let gpu = headless_gpu()?.with_warmup(self.warmup);
        let mut actor = CompositorActor::new(gpu.clone(), Surfaces::new(&gpu));
        let (presenter, handed) = RecordingPresenter::new(self.handoff);
        let target = Target::offscreen(&gpu, SIZE.0, SIZE.1).with_presenter(presenter);
        let config = WindowConfig {
            pacing: self.pacing,
            ..CONFIG
        };
        actor.handle(Message::Open(WINDOW, target, config));

        let root_opacity = signal(1.0_f32);
        let child_x = signal(0.0_f32);
        let child_y = signal(0.0_f32);
        let child_scale = signal(1.0_f32);
        let child_opacity = signal(1.0_f32);
        let child_radii = signal(Corners::ZERO);
        let child_mounted = signal(true);
        let child_effect = [signal(AnyEffect::none()), signal(AnyEffect::none())];
        let child_mask = signal(None::<Mask>);
        let child_blend = signal(None::<BlendMode>);
        let child_backdrop = signal(AnyEffect::none());

        let size = Size::new(SIZE.0 as f32, SIZE.1 as f32);
        let ui = if let Some(root) = self.root {
            Ui::new(size, root)
        } else {
            let (origin, child_size) = (self.origin, self.size);
            let (rasterize, transition, keyframes) =
                (self.rasterize, self.transition, self.keyframes);
            let child = self.child;
            Ui::new(size, move || {
                let styled = |node: Div| {
                    let node = node
                        .test_id("child")
                        .absolute()
                        .left(origin.x)
                        .top(origin.y)
                        .w(child_size.width)
                        .h(child_size.height)
                        .layer()
                        .translate_x(move || child_x.get())
                        .translate_y(move || child_y.get())
                        .scale(move || child_scale.get())
                        .opacity(move || child_opacity.get())
                        .rounded(move || child_radii.get())
                        .effect(child_effect[0])
                        .effect(child_effect[1])
                        .mask(child_mask)
                        .blend(child_blend)
                        .backdrop(child_backdrop);
                    let node = if rasterize { node.rasterize() } else { node };
                    let node = match transition {
                        Some(timing) => node.transition(timing),
                        None => node,
                    };
                    match keyframes {
                        Some(keyframes) => node.animate(keyframes),
                        None => node,
                    }
                };
                let body: Option<AnyView> = match child {
                    ChildKind::None => None,
                    ChildKind::Empty => Some(styled(div()).into_any()),
                    ChildKind::Square => Some(styled(div().bg(Color::RED)).into_any()),
                    ChildKind::View(make) => Some(styled(div().child(make())).into_any()),
                    ChildKind::Surface(source) => {
                        let source = Cell::new(Some(source));
                        Some(
                            show(
                                move || child_mounted.get(),
                                move || {
                                    source.take().map(|source| {
                                        let inner = surface(source)
                                            .size_full()
                                            .rounded(move || child_radii.get())
                                            .scale(move || child_scale.get())
                                            .opacity(move || child_opacity.get());
                                        div()
                                            .test_id("child")
                                            .absolute()
                                            .left(origin.x)
                                            .top(origin.y)
                                            .w(child_size.width)
                                            .h(child_size.height)
                                            .layer()
                                            .translate_x(move || child_x.get())
                                            .translate_y(move || child_y.get())
                                            .effect(child_effect[0])
                                            .effect(child_effect[1])
                                            .mask(child_mask)
                                            .blend(child_blend)
                                            .backdrop(child_backdrop)
                                            .child(inner)
                                    })
                                },
                            )
                            .into_any(),
                        )
                    }
                };
                div()
                    .size_full()
                    .bg(Color::WHITE)
                    .layer()
                    .opacity(move || root_opacity.get())
                    .child(body)
            })
        };

        let mut stage = Stage {
            ui,
            actor,
            credit: Credit::default(),
            root_opacity,
            child_x,
            child_y,
            child_scale,
            child_opacity,
            child_radii,
            child_mounted,
            child_effect,
            child_mask,
            child_blend,
            child_backdrop,
            status: SurfaceStatus::Waiting,
            frames: Vec::new(),
            announced: 0,
            handed,
            time: 0.0,
            config,
        };
        stage.sync();
        Ok(stage)
    }
}

pub(crate) struct Stage {
    pub(crate) ui: Ui,
    pub(crate) actor: CompositorActor,
    pub(crate) credit: Credit,
    root_opacity: Signal<f32>,
    child_x: Signal<f32>,
    child_y: Signal<f32>,
    child_scale: Signal<f32>,
    child_opacity: Signal<f32>,
    child_radii: Signal<Corners>,
    child_mounted: Signal<bool>,
    child_effect: [Signal<AnyEffect>; 2],
    child_mask: Signal<Option<Mask>>,
    child_blend: Signal<Option<BlendMode>>,
    child_backdrop: Signal<AnyEffect>,
    status: SurfaceStatus,
    frames: Vec<Frame>,
    announced: usize,
    handed: Receiver<Presenting>,
    time: f64,
    config: WindowConfig,
}

impl Stage {
    pub(crate) fn set_root_opacity(&self, opacity: f32) {
        self.root_opacity.set(opacity);
    }

    pub(crate) fn set_x(&self, x: f32) {
        self.child_x.set(x);
    }

    pub(crate) fn set_y(&self, y: f32) {
        self.child_y.set(y);
    }

    pub(crate) fn set_scale(&self, scale: f32) {
        self.child_scale.set(scale);
    }

    pub(crate) fn set_opacity(&self, opacity: f32) {
        self.child_opacity.set(opacity);
    }

    pub(crate) fn set_radii(&self, radii: Corners) {
        self.child_radii.set(radii);
    }

    pub(crate) fn unmount_child(&self) {
        self.child_mounted.set(false);
    }

    pub(crate) fn set_effect(&self, slot: usize, effect: impl ShaderEffect) {
        self.child_effect[slot].set(AnyEffect::new(effect));
    }

    pub(crate) fn clear_effect(&self, slot: usize) {
        self.child_effect[slot].set(AnyEffect::none());
    }

    pub(crate) fn set_mask(&self, mask: Option<Mask>) {
        self.child_mask.set(mask);
    }

    pub(crate) fn set_blend(&self, mode: Option<BlendMode>) {
        self.child_blend.set(mode);
    }

    pub(crate) fn set_backdrop(&self, effect: impl ShaderEffect) {
        self.child_backdrop.set(AnyEffect::new(effect));
    }

    pub(crate) fn clear_backdrop(&self) {
        self.child_backdrop.set(AnyEffect::none());
    }

    pub(crate) fn run(&mut self, seconds: f32) {
        let frames = (seconds * 100.0).round() as usize;
        for _ in 0..frames {
            self.time += 0.01;
            self.ui.update_at(self.time);
        }
    }

    pub(crate) fn update(&mut self) {
        self.ui.update_at(self.time);
    }

    pub(crate) fn sync(&mut self) {
        self.ui.update_at(self.time);
        let commit = self.credit.send(self.ui.commit());
        self.actor.handle(Message::Commit(WINDOW, commit));
        self.collect();
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        self.ui.resize((width, height), self.ui.scale());
        self.sync();
    }

    pub(crate) fn rescale(&mut self, scale: f32) {
        self.ui.resize(self.ui.pixel_size(), scale);
        self.sync();
    }

    pub(crate) fn resizing(&mut self) {
        self.actor.handle(Message::Resizing(WINDOW));
        self.collect();
    }

    pub(crate) fn applied(&mut self) {
        self.actor.handle(Message::Applied(WINDOW));
        self.collect();
    }

    pub(crate) fn show(&mut self, visible: bool) {
        let config = WindowConfig {
            visible,
            ..self.config
        };
        self.actor.handle(Message::Configure(WINDOW, config));
        self.collect();
    }

    pub(crate) fn detach(&mut self) -> bool {
        let (reply, detached) = channel();
        self.actor.handle(Message::Detach(WINDOW, reply));
        self.collect();
        detached.try_recv().is_ok()
    }

    pub(crate) fn redraw(&mut self, now: f64) -> bool {
        let (reply, drawn) = channel();
        self.ui.update_at(self.time);
        let commit = self.credit.send(self.ui.commit());
        self.actor
            .handle(Message::Redraw(WINDOW, commit, now, reply));
        self.collect();
        drawn.try_recv().is_ok()
    }

    pub(crate) fn attach(&mut self) {
        let target = Target::offscreen(self.actor.gpu(), SIZE.0, SIZE.1);
        self.actor.handle(Message::Attach(WINDOW, target));
        self.collect();
    }

    pub(crate) fn reconnect(&mut self) -> Result<(), GpuError> {
        self.ui.repaint_all();
        self.actor.handle(Message::Reconnect(headless_gpu()?));
        self.collect();
        Ok(())
    }

    pub(crate) fn capture(&mut self, now: f64) -> Result<Image, Box<dyn Error>> {
        let (reply, captured) = channel();
        let respond = move |image| {
            let _ = reply.send(image);
        };
        self.actor
            .handle(Message::Capture(WINDOW, now, Box::new(respond)));
        self.collect();
        Ok(captured.try_recv()?.ok_or("the stage window is closed")??)
    }

    pub(crate) fn frame(&mut self, now: f64) {
        self.actor.frame(now);
        self.collect();
    }

    pub(crate) fn commands(&mut self) -> Vec<Command> {
        self.sync();
        self.actor.commands(WINDOW, self.time).unwrap_or_default()
    }

    pub(crate) fn draw(&mut self) -> RenderStats {
        self.sync();
        self.actor.draw(WINDOW, self.time);
        self.collect();
        self.actor.stats()
    }

    fn collect(&mut self) {
        for (_, event) in self.actor.events() {
            match event {
                CompositorEvent::Presented(frame) => {
                    self.credit.acknowledge(&frame);
                    self.frames.push(frame);
                }
                CompositorEvent::Surface(_, status) => self.status = status,
                CompositorEvent::Handed => self.announced += 1,
                CompositorEvent::Closed => {}
            }
        }
    }

    pub(crate) fn memory(&self) -> Result<RenderMemory, &'static str> {
        self.actor
            .memory(WINDOW)
            .ok_or("the stage window is closed")
    }

    pub(crate) fn presented(&mut self) -> usize {
        self.frames().len()
    }

    pub(crate) fn frames(&mut self) -> Vec<Frame> {
        take(&mut self.frames)
    }

    pub(crate) fn announced(&mut self) -> usize {
        take(&mut self.announced)
    }

    pub(crate) fn handed(&mut self) -> Vec<bool> {
        let handed = self.handed.try_iter();
        handed.map(|presenting| presenting.geometry).collect()
    }

    pub(crate) fn surfaces(&mut self) -> &mut Surfaces {
        self.actor.surfaces()
    }

    pub(crate) fn status(&self) -> SurfaceStatus {
        self.status.clone()
    }

    pub(crate) fn wait(&self) -> Result<(), GpuError> {
        self.actor.gpu().wait()
    }

    pub(crate) fn image(&self) -> Result<Image, Box<dyn Error>> {
        Ok(self
            .actor
            .image(WINDOW)
            .ok_or("the stage window is closed")??)
    }

    pub(crate) fn pixel(&self, x: u32, y: u32) -> Result<[u8; 4], Box<dyn Error>> {
        Ok(self.image()?.pixel(x, y))
    }
}

pub(crate) fn settled(animation: &mut Animation) -> Option<bool> {
    match Pin::new(animation).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(completed) => Some(completed),
        Poll::Pending => None,
    }
}

pub(crate) fn empty_field() -> TestUi {
    let value = signal(String::new());
    TestUi::new(move || {
        let field = editable(value).w_full().h(20.0).test_id("field");
        div().size_full().child(field)
    })
}

pub(crate) fn lifting(mut ui: TestUi) -> TestUi {
    ui.record();
    ui.lift_input(true);
    ui
}

pub(crate) fn settle(ui: &mut TestUi, flush: bool) -> bool {
    ui.journaled(|journal, ui| journal.settle(ui, flush)) == Some(true)
}

pub(crate) fn counter() -> TestUi {
    TestUi::new(|| {
        let count = signal(0);
        let add = div()
            .role(Role::Button)
            .h(30.0)
            .test_id("add")
            .on_click(move |_| count.update(|count| *count += 1))
            .child(text("+ 1").h(20.0));
        let lots = || text("That is a lot.").h(20.0).test_id("lots");
        div()
            .size_full()
            .flex()
            .col()
            .test_id("page")
            .child(
                text(move || format!("Count: {}", count.get()))
                    .h(20.0)
                    .test_id("count"),
            )
            .child(add)
            .child(show(move || count.get() >= 2, lots))
    })
}

pub(crate) fn row_widths(ui: &mut TestUi) -> Vec<f32> {
    let mut widths = Vec::new();
    let mut x = 0.5;
    while let Some(b) = ui
        .bounds_at(Point::new(x, 5.0))
        .filter(|b| b.size.height == 10.0)
    {
        widths.push(b.size.width);
        x = b.origin.x + b.size.width + 0.5;
    }
    widths
}

pub(crate) fn only_composited(frame: FrameStats) -> Result<(), WorkError> {
    let work = Work {
        frame,
        ..Work::default()
    };
    work.at_most(&[("layouts", 0), ("paints", 0), ("layer_paints", 0)])
}

pub(crate) fn preedit(text: &str, cursor: Option<(usize, usize)>) -> ImeEvent {
    ImeEvent::Preedit {
        text: text.to_owned(),
        cursor,
    }
}

pub(crate) fn focused(text: &str) -> (Signal<String>, TestUi) {
    let value = signal(text.to_owned());
    let mut ui = field(value);
    ui.click(Point::new(20.0, 15.0));
    (value, ui)
}

pub(crate) fn field(value: Signal<String>) -> TestUi {
    TestUi::new(move || div().size_full().p(10.0).child(editable(value).w_full()))
}

pub(crate) fn spin() -> Keyframes {
    Keyframes::new()
        .at(0.0, |pose| pose.rotate(0.0))
        .at(1.0, |pose| pose.rotate(360.0))
}

pub(crate) fn below(target: Rect) -> Placed {
    Placement::Below.solve(
        target,
        Size::new(80.0, 60.0),
        Size::new(200.0, 300.0),
        4.0,
        &[],
    )
}
