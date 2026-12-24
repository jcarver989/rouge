use super::Worker;
use crate::compositing::{Compositing, Inline};
use crate::driver::Output;
use crate::platform::solo::Solo;
use rouge_core::{Message, mailbox};
use rouge_render::Gpu;
use web_time::Instant;

pub(crate) enum Transport {
    Inline(Box<Inline>),
    Worker(Box<Worker>),
}

impl Compositing {
    pub(super) fn inline(
        gpu: &Gpu,
        epoch: Instant,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let (messages, mailbox, events) = mailbox();
        Compositing {
            messages,
            events,
            epoch,
            transport: Transport::Inline(Box::new(Inline::new(gpu, mailbox, epoch, wake))),
        }
    }

    pub(crate) fn turn(&mut self, at: Instant) -> Option<Instant> {
        match &mut self.transport {
            Transport::Inline(inline) => inline.turn(at),
            Transport::Worker(worker) => {
                worker.flush();
                None
            }
        }
    }

    fn next_wake(&mut self) -> Option<Instant> {
        match &mut self.transport {
            Transport::Inline(inline) => inline.next_wake(),
            Transport::Worker(_) => None,
        }
    }

    pub(super) fn finish_warmup(&mut self) {
        if let Transport::Inline(inline) = &mut self.transport {
            inline.actor.finish_warmup();
        }
    }
}

impl Solo {
    pub(super) fn next_wake(&mut self, now: Instant) -> Option<Instant> {
        self.pump();
        [self.compositor.next_wake(), self.driver.frame_due(now)]
            .into_iter()
            .flatten()
            .min()
    }

    pub(super) fn reconnect(
        &mut self,
        gpu: &Gpu,
        output: Output,
        wake: impl Fn() + Send + Sync + 'static,
    ) {
        let (driver, compositor) = (&mut self.driver, &mut self.compositor);
        if let Transport::Worker(worker) = &mut compositor.transport {
            let surfaces = worker.surfaces.take();
            *compositor = Compositing::inline(gpu, compositor.epoch, wake);
            driver.messages = compositor.messages.clone();
            driver.attach(output.target);
            if let Some(surfaces) = surfaces {
                driver.tell(|_| surfaces);
            }
            driver.ui().reset_compositor();
        } else {
            driver.tell(|_| Message::Reconnect(gpu.clone()));
            driver.tell(|id| Message::Attach(id, output.target));
            driver.ui().repaint_all();
        }
        driver.limit = output.limit;
        driver.credit.require();
    }
}
