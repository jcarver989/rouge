use crate::{Anchor, PaintRegion, anchor};
use rouge_reactive::{Memo, Signal, expect_context, memo, on_cleanup, signal};
use rouge_render::Rect;

#[derive(Clone, Copy)]
pub(crate) struct Occlusions {
    regions: Signal<Vec<Memo<Rect>>>,
    modals: Signal<Vec<Anchor>>,
}

impl Occlusions {
    pub(crate) fn new() -> Self {
        Self {
            regions: signal(Vec::new()),
            modals: signal(Vec::new()),
        }
    }
}

fn register<T: Copy + PartialEq + 'static>(entries: Signal<Vec<T>>, entry: T) {
    entries.update(|items| items.push(entry));
    on_cleanup(move || {
        entries.try_update(|items| items.retain(|held| *held != entry));
    });
}

#[track_caller]
pub fn occlude(region: impl Fn() -> Rect + 'static) {
    register(expect_context::<Occlusions>().regions, memo(region));
}

pub fn occlusions() -> Vec<Rect> {
    expect_context::<Occlusions>().regions.with(|regions| {
        regions
            .iter()
            .filter_map(Memo::try_get)
            .filter(|rect| !rect.is_empty())
            .collect()
    })
}

pub(crate) fn modal_anchor() -> Anchor {
    let modal = anchor();
    register(expect_context::<Occlusions>().modals, modal);
    modal
}

impl PaintRegion {
    pub fn behind_modal(&self) -> bool {
        expect_context::<Occlusions>().modals.with(|anchors| {
            anchors
                .iter()
                .any(|modal| modal.paint_region().order > self.order)
        })
    }
}
