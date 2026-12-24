use crate::AppError;
use crate::compositing::Compositing;
use crate::platform::{Current, Platform, PrimaryTouch, haptics, locale::refresh_on_focus, warn};
use crate::profile::Profile;
use crate::shell::Shell;
use rouge_core::access::TreeUpdate;
use rouge_core::text::TextSystem;
use rouge_core::{
    AnyView, Appearance, Clipboard, Commit, CompositorEvent, Credit, InputKind, KeyConvention,
    Message, Pacing, TouchPhase, Ui, Wake, WindowCommand, WindowConfig, WindowId,
};
use rouge_reactive::take_stale_reads;
use rouge_render::{Gpu, Point, Size, Target, Warmup};
use std::sync::mpsc::Sender;
use std::time::Duration;
use web_time::Instant;
use wgpu::{Instance, PresentMode, Surface, SurfaceTarget, TextureFormat};

pub(crate) async fn connect(
    shared: &mut Option<(Instance, Gpu)>,
    instance: impl Future<Output = Instance>,
    target: impl Into<SurfaceTarget<'static>>,
    warmup: &Warmup,
) -> Result<(Gpu, Surface<'static>), AppError> {
    let instance = match shared.as_ref() {
        Some((instance, _)) => instance.clone(),
        None => instance.await,
    };
    let surface = instance.create_surface(target)?;
    let gpu = match shared.as_ref() {
        Some((_, gpu)) if gpu.adapter.is_surface_supported(&surface) => gpu.clone(),
        Some(_) if cfg!(not(target_arch = "wasm32")) => return Err(AppError::UnsupportedSurface),
        _ => {
            let gpu = Gpu::new(instance.clone(), Some(&surface)).await?;
            let gpu = gpu.with_warmup(warmup.clone());
            shared.get_or_insert((instance, gpu.clone()));
            gpu
        }
    };
    Ok((gpu, surface))
}

pub(crate) struct Output {
    pub(crate) target: Target,
    pub(crate) limit: u32,
    pub(crate) environment: String,
}

impl Output {
    pub(crate) fn new(
        gpu: &Gpu,
        surface: Surface<'static>,
        pixels: (u32, u32),
        present_mode: Option<PresentMode>,
        format: Option<TextureFormat>,
    ) -> Result<Self, AppError> {
        let capabilities = surface.get_capabilities(&gpu.adapter);
        let mut config = gpu
            .surface_config(&surface, pixels)
            .ok_or(AppError::UnsupportedSurface)?;
        if let Some(format) = format {
            if !capabilities.formats.contains(&format) {
                return Err(AppError::UnsupportedSurface);
            }
            config.format = format;
        }
        config.present_mode = PresentMode::AutoVsync;
        if let Some(mode) = present_mode {
            if capabilities.present_modes.contains(&mode)
                || matches!(mode, PresentMode::AutoVsync | PresentMode::AutoNoVsync)
            {
                config.present_mode = mode;
            } else {
                warn(&format!(
                    "present mode {mode:?} is not supported here ({:?})",
                    capabilities.present_modes
                ));
            }
        }
        Ok(Output {
            limit: gpu.device.limits().max_texture_dimension_2d,
            environment: format!("{:?}\n{:?}", gpu.adapter.get_info(), config.present_mode),
            target: Target::swapchain(gpu, surface, config),
        })
    }
}

pub(crate) struct Setup {
    pub(crate) pixels: (u32, u32),
    pub(crate) limit: u32,
    pub(crate) environment: String,
    pub(crate) scale: f32,
    pub(crate) interval: Duration,
    pub(crate) pacing: Pacing,
    pub(crate) appearance: Appearance,
    pub(crate) input: InputKind,
    pub(crate) convention: KeyConvention,
}

pub(crate) struct Driver {
    id: WindowId,
    pub(crate) messages: Sender<Message>,
    config: WindowConfig,
    ui: Ui,
    pub(crate) credit: Credit,
    fingers: PrimaryTouch,
    pub(crate) pixels: (u32, u32),
    scale: f32,
    pub(crate) limit: u32,
    pub(crate) frames: u64,
    exit_after_frames: Option<u64>,
    pub(crate) finished: bool,
    pub(crate) profile: Option<Profile>,
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.tell(Message::Close);
    }
}

impl Driver {
    pub(crate) fn new(
        id: WindowId,
        shell: &Shell,
        compositor: &Compositing,
        setup: Setup,
        clipboard: impl Clipboard + 'static,
        root: impl FnOnce() -> AnyView + 'static,
    ) -> Self {
        let Setup {
            pixels,
            limit,
            environment,
            scale,
            interval,
            pacing,
            appearance,
            input,
            convention,
        } = setup;
        let (width, height) = pixels;
        let logical = Size::new(width as f32 / scale, height as f32 / scale);
        let mut text = TextSystem::with_system_fonts(shell.system_fonts);
        for font in &shell.fonts {
            text.add_font(font.clone());
        }
        Current::configure_text(&mut text);
        let mut ui = Ui::with_input(logical, input, convention, appearance, text, root);
        ui.set_epoch(compositor.epoch);
        ui.resize(pixels, scale);
        ui.set_clipboard(clipboard);
        ui.bind_menus(&shell.menus);
        let environment = || format!("{environment} {width}x{height} at scale {}", ui.scale());
        let profile = Profile::new(ui.stats(), &shell.profile, environment);
        let profile = profile.unwrap_or_else(|error| {
            warn(&error);
            None
        });
        Driver {
            id,
            messages: compositor.messages.clone(),
            config: WindowConfig {
                interval,
                visible: true,
                pacing,
            },
            ui,
            credit: Credit::default(),
            fingers: PrimaryTouch::default(),
            pixels,
            scale,
            limit,
            frames: 0,
            exit_after_frames: shell.profile.exit_after_frames,
            finished: false,
            profile,
        }
    }

    pub(crate) fn attach(&self, target: Target) {
        self.tell(|id| Message::Open(id, target, self.config));
    }

    pub(crate) fn tell(&self, message: impl FnOnce(WindowId) -> Message) {
        let _ = self.messages.send(message(self.id));
    }

    pub(crate) fn configure(&mut self, change: impl FnOnce(&mut WindowConfig)) {
        let before = self.config;
        change(&mut self.config);
        if self.config != before {
            self.tell(|id| Message::Configure(id, self.config));
        }
    }

    pub(crate) fn ui(&mut self) -> &mut Ui {
        &mut self.ui
    }

    pub(crate) fn visible(&self) -> bool {
        self.config.visible
    }

    pub(crate) fn show(&mut self, visible: bool) {
        if !visible {
            self.cancel_touch();
        }
        self.ui.set_visible(visible);
        self.configure(|config| config.visible = visible);
    }

    pub(crate) fn focus(&mut self, focused: bool) {
        if focused {
            refresh_on_focus(&mut self.ui);
        } else {
            self.fingers = PrimaryTouch::default();
        }
        self.ui.set_focused(focused);
    }

    pub(crate) fn touching(&self) -> bool {
        self.fingers != PrimaryTouch::default()
    }

    pub(crate) fn cancel_touch(&mut self) {
        if self.touching() {
            self.fingers = PrimaryTouch::default();
            self.ui.touch(TouchPhase::Cancel, Point::ZERO);
        }
    }

    pub(crate) fn touch(
        &mut self,
        id: u64,
        phase: TouchPhase,
        position: Point,
    ) -> Option<TouchPhase> {
        let phase = self.fingers.input(id, phase)?;
        self.ui.touch(phase, position);
        Some(phase)
    }

    pub(crate) fn resize(&mut self, (width, height): (u32, u32), scale: f32) -> Option<(u32, u32)> {
        let (width, height) = (width.min(self.limit), height.min(self.limit));
        if width == 0 || height == 0 {
            return None;
        }
        if (width, height) != self.pixels || scale != self.scale {
            self.credit.require();
            self.tell(Message::Resizing);
        }
        (self.pixels, self.scale) = ((width, height), scale);
        self.ui.resize(self.pixels, scale);
        Some(self.pixels)
    }

    pub(crate) fn frame_due(&mut self, now: Instant) -> Option<Instant> {
        self.ui.flush();
        if !self.credit.available() {
            return None;
        }
        if self.counts_frames() || self.credit.due() {
            return Some(now);
        }
        match self.ui.next_frame() {
            Wake::Idle => None,
            Wake::Now => Some(now),
            Wake::At(at) => Some(now + Duration::from_secs_f64((at - self.ui.time()).max(0.0))),
        }
    }

    pub(crate) fn step(&mut self) -> Option<TreeUpdate> {
        if self.credit.available() {
            let commit = self.advance();
            if self.credit.due()
                || !commit.is_empty()
                || self.counts_frames()
                || self.ui.next_frame() == Wake::Now
            {
                let commit = self.credit.send(commit);
                self.tell(|id| Message::Commit(id, commit));
            }
        }
        self.ui.accessibility_update()
    }

    pub(crate) fn refresh(&mut self) -> Option<TreeUpdate> {
        self.ui.update();
        self.credit.require();
        self.ui.accessibility_update()
    }

    pub(crate) fn advance(&mut self) -> Commit {
        if let Some(profile) = &mut self.profile {
            let ((width, height), scale) = (self.pixels, self.ui.scale());
            let center = Point::new(width as f32 / scale / 2.0, height as f32 / scale / 2.0);
            profile.before_update(&mut self.ui, center);
        }
        self.ui.update();
        if cfg!(debug_assertions) {
            for at in take_stale_reads() {
                warn(&format!(
                    "a signal was read at {}:{} while a view was built, so that view will not \
                     update; read it inside a closure or use get_untracked",
                    at.file(),
                    at.line()
                ));
                if let Some(journal) = self.ui.journal_mut() {
                    journal.note(format!("stale read ({}:{})", at.file(), at.line()));
                }
            }
        }
        self.ui.commit()
    }

    fn counts_frames(&self) -> bool {
        !self.finished
            && (self.exit_after_frames.is_some()
                || self.profile.as_ref().is_some_and(Profile::wants_frames))
    }

    pub(crate) fn handle(&mut self, event: CompositorEvent) {
        let presented = matches!(event, CompositorEvent::Presented(_));
        if let CompositorEvent::Presented(frame) = &event {
            self.credit.acknowledge(frame);
        }
        self.ui.handle(event);
        if !presented {
            return;
        }
        if let Some(profile) = &mut self.profile {
            profile.after_frame(&mut self.ui);
        }
        self.frames += 1;
        if self.profile.as_ref().is_some_and(Profile::finished)
            || self.exit_after_frames.is_some_and(|n| self.frames >= n)
        {
            self.finished = true;
            self.profile = None;
        }
    }

    pub(crate) fn commands(&mut self, pending: &mut Vec<WindowCommand>) {
        self.ui.flush();
        loop {
            let commands = self.ui.take_window_commands();
            if commands.is_empty() {
                return;
            }
            for command in commands {
                match command {
                    WindowCommand::Menu(item) => {
                        item.dispatch(&mut self.ui);
                    }
                    WindowCommand::ImpactHaptic => haptics::impact(),
                    WindowCommand::SelectionHaptic => haptics::selection(),
                    WindowCommand::ThresholdHaptic => haptics::threshold(),
                    WindowCommand::LongPressHaptic => haptics::long_press(),
                    WindowCommand::ToggleHaptic(checked) => haptics::toggle(checked),
                    command => pending.push(command),
                }
            }
        }
    }
}
