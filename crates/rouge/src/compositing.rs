use crate::platform::Transport;
use rouge_core::{CompositorActor, Events, Mailbox, Message};
use rouge_render::{Gpu, Surfaces};
use std::sync::mpsc::Sender;
use std::time::Duration;
use web_time::Instant;

pub(crate) struct Compositing {
    pub(crate) messages: Sender<Message>,
    pub(crate) events: Events,
    pub(crate) epoch: Instant,
    pub(crate) transport: Transport,
}

pub(crate) struct Inline {
    pub(crate) actor: CompositorActor,
    mailbox: Mailbox,
    epoch: Instant,
}

impl Inline {
    pub(crate) fn new(
        gpu: &Gpu,
        mailbox: Mailbox,
        epoch: Instant,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let surfaces = Surfaces::new(gpu).with_waker(wake);
        Inline {
            actor: CompositorActor::new(gpu.clone(), surfaces),
            mailbox,
            epoch,
        }
    }

    pub(crate) fn turn(&mut self, at: Instant) -> Option<Instant> {
        let now = at.saturating_duration_since(self.epoch).as_secs_f64();
        let _ = self.mailbox.turn(&mut self.actor, now);
        self.next_wake()
    }

    pub(crate) fn next_wake(&mut self) -> Option<Instant> {
        let now = self.epoch.elapsed().as_secs_f64();
        let due = self.actor.next_wake(now)?;
        Some(Instant::now() + Duration::from_secs_f64((due - now).max(0.0)))
    }
}
