use crate::animation::RectFence;
use crate::compositor::LayerModel;
use crate::motion::{Clock, UiContext};
use crate::view::{Patch, Queue};
use rouge_reactive::{Signal, Stored, observer, on_cleanup, signal};
use rouge_render::{Rect, Size};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

pub(crate) struct Host {
    layers: Weak<RefCell<LayerModel>>,
    clock: Rc<Cell<Clock>>,
    pub(crate) queue: Queue,
}

impl Host {
    fn of(context: &UiContext) -> Self {
        Host {
            layers: context.layers(),
            clock: context.clock(),
            queue: context.queue(),
        }
    }
}

#[derive(Default)]
pub(crate) struct Bound(RefCell<Option<Host>>);

impl Bound {
    pub(crate) fn attach(&self, context: &UiContext) {
        *self.0.borrow_mut() = Some(Host::of(context));
    }

    pub(crate) fn of(context: Option<&UiContext>) -> Self {
        Bound(RefCell::new(context.map(Host::of)))
    }

    pub(crate) fn with<T>(&self, f: impl FnOnce(&Host) -> T) -> Option<T> {
        self.0.borrow().as_ref().map(f)
    }

    pub(crate) fn sample<T>(&self, read: impl FnOnce(&LayerModel, f64) -> T) -> Option<T> {
        self.with(|host| {
            Some(read(
                &host.layers.upgrade()?.borrow(),
                host.clock.get().now(),
            ))
        })?
    }
}

pub(crate) trait Hosted: 'static {
    fn bound(&self) -> &Bound;
}

pub(crate) trait HandleCore<T> {
    fn attach(&self, context: &UiContext);

    fn push(&self, patch: Patch);

    fn observes(&self, observed: impl FnOnce(&T) -> bool) -> bool;

    #[track_caller]
    fn read<U: Clone + Default + PartialEq + 'static>(
        &self,
        slot: impl FnOnce(&T) -> &Demand<U>,
        live: impl FnOnce(&T) -> U,
    ) -> U;
}

impl<T: Hosted> HandleCore<T> for Stored<T> {
    fn attach(&self, context: &UiContext) {
        self.try_with(|shared| shared.bound().attach(context));
    }

    fn push(&self, patch: Patch) {
        self.try_with(|shared| shared.bound().with(|host| host.queue.push(patch)));
    }

    fn observes(&self, observed: impl FnOnce(&T) -> bool) -> bool {
        self.try_with(observed).unwrap_or(false)
    }

    #[track_caller]
    fn read<U: Clone + Default + PartialEq + 'static>(
        &self,
        slot: impl FnOnce(&T) -> &Demand<U>,
        live: impl FnOnce(&T) -> U,
    ) -> U {
        let owner = *self;
        (owner.try_with(|shared| slot(shared).read(owner, live(shared)))).unwrap_or_default()
    }
}

struct Watch {
    crossed: Signal<u64>,
    fence: Option<(RectFence, Size)>,
}

#[derive(Default)]
pub(crate) struct Watches(RefCell<Vec<Watch>>);

impl Watches {
    pub(crate) fn fence(&self) -> Option<(RectFence, Option<Size>)> {
        let watches = self.0.borrow();
        let observed = watches.iter().filter(|watch| watch.crossed.is_observed());
        observed
            .filter_map(|watch| watch.fence)
            .map(|(fence, size)| (fence, Some(size)))
            .reduce(|(fence, size), (other, other_size)| {
                (
                    fence.intersect(other),
                    if size == other_size { size } else { None },
                )
            })
    }

    pub(crate) fn cross(&self, at: impl FnOnce() -> Rect) -> Vec<Signal<u64>> {
        let mut watches = self.0.borrow_mut();
        if watches.iter().all(|watch| watch.fence.is_none()) {
            return Vec::new();
        }
        let at = at();
        let outside = |watch: &&mut Watch| {
            watch
                .fence
                .is_some_and(|(fence, size)| !fence.contains(at.origin) || size != at.size)
        };
        let crossed = watches.iter_mut().filter(outside).map(|watch| {
            watch.fence = None;
            watch.crossed
        });
        crossed.collect()
    }
}

pub(crate) fn wake(crossed: Option<Vec<Signal<u64>>>) {
    for crossed in crossed.into_iter().flatten() {
        crossed.try_update(|count| *count += 1);
    }
}

pub(crate) trait Fenced: Hosted {
    fn watches(&self) -> &Watches;

    fn seen(&self) -> Rect;
}

pub(crate) struct FenceWatch<T> {
    owner: Stored<T>,
    crossed: Signal<u64>,
}

impl<T> Clone for FenceWatch<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for FenceWatch<T> {}

impl<T: Fenced> FenceWatch<T> {
    #[track_caller]
    pub(crate) fn new(owner: Stored<T>) -> Self {
        let crossed = signal(0);
        owner.try_with(|shared| {
            let watch = Watch {
                crossed,
                fence: None,
            };
            shared.watches().0.borrow_mut().push(watch);
        });
        on_cleanup(move || {
            owner.try_with(|shared| {
                let mut watches = shared.watches().0.borrow_mut();
                watches.retain(|watch| watch.crossed != crossed);
            });
        });
        FenceWatch { owner, crossed }
    }

    pub(crate) fn read<U>(&self, compute: impl FnOnce(Rect) -> (U, RectFence)) -> U {
        self.crossed.get();
        let seen = self.owner.try_with(T::seen).unwrap_or_default();
        let (value, fence) = compute(seen);
        self.owner.try_with(|shared| {
            let mut watches = shared.watches().0.borrow_mut();
            let held = watches
                .iter_mut()
                .find(|watch| watch.crossed == self.crossed);
            if let Some(watch) = held {
                watch.fence = Some((fence.around(seen.origin), seen.size));
            }
        });
        value
    }
}

#[derive(Default)]
pub(crate) struct Optimistic<T> {
    seq: Cell<u64>,
    pending: Cell<Option<(u64, T)>>,
}

impl<T: Copy> Optimistic<T> {
    pub(crate) fn propose(&self, value: T) -> u64 {
        let seq = self.seq.get() + 1;
        self.seq.set(seq);
        self.pending.set(Some((seq, value)));
        seq
    }

    pub(crate) fn ack(&self, seq: u64) {
        if self.pending.get().is_some_and(|(at, _)| at == seq) {
            self.pending.set(None);
        }
    }

    pub(crate) fn pending(&self) -> Option<T> {
        self.pending.get().map(|(_, value)| value)
    }

    pub(crate) fn take(&self) -> Option<T> {
        self.pending.take().map(|(_, value)| value)
    }

    pub(crate) fn hold(&self, value: T) {
        if self.pending.get().is_none() {
            self.pending.set(Some((0, value)));
        }
    }
}

/// Mirrors a value that the compositor replica owns into a signal so that a
/// read inside an `Effect` or `Memo` subscribes to it, and returns the live
/// value unchanged for a read outside one.
///
/// `observed` is what tells the publish side whether anyone is still
/// listening, so no subscription bookkeeping is needed here.
pub(crate) struct Demand<T>(Cell<Option<Signal<T>>>);

impl<T> Default for Demand<T> {
    fn default() -> Self {
        Demand(Cell::new(None))
    }
}

impl<T: Clone + PartialEq + 'static> Demand<T> {
    #[track_caller]
    pub(crate) fn read<U: 'static>(&self, owner: Stored<U>, live: T) -> T {
        if observer().is_none() {
            return live;
        }
        if let Some(slot) = self.0.get().filter(|slot| slot.is_alive()) {
            slot.set_if_changed(live);
            return slot.get();
        }
        let Some(slot) = owner.try_run(|| signal(live.clone())) else {
            return live;
        };
        self.0.set(Some(slot));
        slot.get()
    }

    pub(crate) fn observed(&self) -> Option<Signal<T>> {
        self.0
            .get()
            .filter(|slot| slot.is_alive() && slot.is_observed())
    }

    pub(crate) fn publish(&self, live: impl FnOnce() -> T) {
        if let Some(slot) = self.observed() {
            slot.set_if_changed(live());
        }
    }
}
