use crate::{Anchor, Div, PaintRegion, anchor};
use rouge_reactive::{Memo, Signal, expect_context, memo, on_cleanup, signal};
use rouge_render::Rect;

#[derive(Clone, Copy)]
pub(crate) struct Occlusions {
    regions: Signal<Vec<Memo<Rect>>>,
    overlays: Signal<Vec<(Anchor, bool)>>,
}

impl Occlusions {
    pub(crate) fn new() -> Self {
        Self {
            regions: signal(Vec::new()),
            overlays: signal(Vec::new()),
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

impl Div {
    pub fn occlude_surfaces(self) -> Self {
        let overlay = anchor();
        let modal = self.spec.flags.modal_focus_scope;
        register(expect_context::<Occlusions>().overlays, (overlay, modal));
        self.anchor(overlay)
    }
}

impl PaintRegion {
    pub fn behind_overlay(&self) -> bool {
        expect_context::<Occlusions>().overlays.with(|overlays| {
            overlays.iter().any(|&(anchor, modal)| {
                let above = anchor.paint_region();
                above.order > self.order
                    && (modal || !above.bounds.intersect(&self.bounds).is_empty())
            })
        })
    }
}
