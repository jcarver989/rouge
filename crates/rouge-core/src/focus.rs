use crate::handle::{Bound, Demand, HandleCore, Hosted};
use crate::motion::UiContext;
use crate::view::Patch;
use rouge_reactive::{Stored, expect_context, stored};
use std::cell::Cell;

struct Shared {
    bound: Bound,
    focused: Cell<bool>,
    seen: Demand<bool>,
}

impl Hosted for Shared {
    fn bound(&self) -> &Bound {
        &self.bound
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusHandle {
    shared: Stored<Shared>,
}

#[track_caller]
pub fn focus_handle() -> FocusHandle {
    FocusHandle {
        shared: stored(Shared {
            bound: Bound::of(Some(&expect_context::<UiContext>())),
            focused: Cell::new(false),
            seen: Demand::default(),
        }),
    }
}

impl FocusHandle {
    pub(crate) fn id(&self) -> u64 {
        self.shared.id()
    }

    pub(crate) fn publish(&self, focused: bool) {
        self.shared.try_with(|shared| {
            shared.focused.set(focused);
            shared.seen.publish(|| focused);
        });
    }

    pub fn focus(&self) {
        self.shared.push(Patch::Focus(self.id(), true));
    }

    pub fn blur(&self) {
        self.shared.push(Patch::Focus(self.id(), false));
    }

    #[track_caller]
    pub fn is_focused(&self) -> bool {
        self.shared
            .read(|shared| &shared.seen, |shared| shared.focused.get())
    }
}
