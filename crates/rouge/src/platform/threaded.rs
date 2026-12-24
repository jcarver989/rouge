use crate::AppError;
use crate::compositing::{Compositing, Inline};
use crate::driver::Driver;
use rouge_core::access::{ActionRequest, TreeUpdate};
use rouge_core::{Message, ThreadError, mailbox, spawn};
use rouge_render::{Gpu, Target};
use std::env::var;
use std::thread::JoinHandle;
use std::time::Instant;

pub(crate) enum Transport {
    Inline(Box<Inline>),
    Thread(JoinHandle<Vec<Target>>),
}

impl Compositing {
    pub(crate) fn open(
        gpu: &Gpu,
        wake: impl Fn() + Clone + Send + Sync + 'static,
    ) -> Result<Self, AppError> {
        let (messages, mailbox, events) = mailbox();
        let epoch = Instant::now();
        let transport = if var("ROUGE_COMPOSITOR").is_ok_and(|mode| mode == "inline") {
            Transport::Inline(Box::new(Inline::new(gpu, mailbox, epoch, wake)))
        } else {
            Transport::Thread(spawn(gpu.clone(), messages.clone(), mailbox, epoch, wake)?)
        };
        Ok(Compositing {
            messages,
            events,
            epoch,
            transport,
        })
    }

    pub(crate) fn turn(&mut self, at: Instant) -> Option<Instant> {
        match &mut self.transport {
            Transport::Inline(inline) => inline.turn(at),
            Transport::Thread(_) => None,
        }
    }

    pub(crate) fn close(self) -> Result<(), AppError> {
        if let Transport::Thread(thread) = self.transport {
            let _ = self.messages.send(Message::Shutdown);
            drop(thread.join().map_err(|_| ThreadError::Panicked)?);
        }
        Ok(())
    }
}

pub(crate) enum Assist {
    Tree,
    Action(ActionRequest),
}

impl Driver {
    pub(crate) fn assist(&mut self, request: Assist, publish: &mut dyn FnMut(TreeUpdate)) {
        match request {
            Assist::Tree => publish(self.ui().accessibility_tree()),
            Assist::Action(request) => {
                self.ui().accessibility_action(request);
            }
        }
        if !self.visible() {
            self.refresh().into_iter().for_each(publish);
        }
    }
}
