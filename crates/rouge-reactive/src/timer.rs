use crate::runtime::{try_with_rt, with_rt};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::{Duration, Instant};

type Entry = (Instant, Waker);

static TIMER: OnceLock<Sender<Entry>> = OnceLock::new();

fn timer() -> &'static Sender<Entry> {
    TIMER.get_or_init(|| {
        let (tx, rx) = channel();
        thread::spawn(move || run(rx));
        tx
    })
}

fn run(rx: Receiver<Entry>) {
    let mut queue = BTreeMap::<(Instant, u64), Waker>::new();
    let mut sequence = 0u64;
    loop {
        let now = Instant::now();
        while let Some(entry) = queue.first_entry().filter(|e| e.key().0 <= now) {
            entry.remove().wake();
        }
        let received = match queue.first_key_value() {
            Some(((deadline, _), _)) => rx.recv_timeout(deadline.saturating_duration_since(now)),
            None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match received {
            Ok((deadline, waker)) => {
                queue.insert((deadline, sequence), waker);
                sequence += 1;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[derive(Default)]
pub(crate) struct PausedClock {
    now: Cell<Duration>,
    sleepers: RefCell<Vec<(Duration, Waker)>>,
}

impl PausedClock {
    fn poll(&self, deadline: Duration, waker: &Waker) -> Poll<()> {
        if self.now.get() >= deadline {
            return Poll::Ready(());
        }
        self.sleepers.borrow_mut().push((deadline, waker.clone()));
        Poll::Pending
    }

    pub(crate) fn advance(&self, by: Duration) {
        let now = self.now.get() + by;
        self.now.set(now);
        let due: Vec<_> = {
            let mut sleepers = self.sleepers.borrow_mut();
            sleepers.sort_by_key(|(deadline, _)| *deadline);
            let due = sleepers.partition_point(|(deadline, _)| *deadline <= now);
            sleepers.drain(..due).collect()
        };
        for (_, waker) in due {
            waker.wake();
        }
    }
}

enum Deadline {
    Real(Instant),
    Paused(Duration),
}

#[must_use = "futures do nothing unless awaited"]
pub struct Sleep {
    deadline: Deadline,
}

pub fn sleep(duration: Duration) -> Sleep {
    let paused = try_with_rt(|rt| rt.paused.get().map(|clock| clock.now.get())).flatten();
    let deadline = match paused {
        Some(now) => Deadline::Paused(now + duration),
        None => Deadline::Real(Instant::now() + duration),
    };
    Sleep { deadline }
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        match self.deadline {
            Deadline::Real(deadline) => {
                if Instant::now() >= deadline {
                    return Poll::Ready(());
                }
                assert!(
                    timer().send((deadline, cx.waker().clone())).is_ok(),
                    "rouge-reactive: the timer thread stopped unexpectedly"
                );
                Poll::Pending
            }
            Deadline::Paused(deadline) => with_rt(|rt| {
                rt.paused
                    .get()
                    .expect("rouge-reactive: a sleep started while time was paused must be polled in the same runtime")
                    .poll(deadline, cx.waker())
            }),
        }
    }
}
