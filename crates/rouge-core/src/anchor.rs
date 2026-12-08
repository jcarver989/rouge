use crate::animation::RectFence;
use crate::compositor::{LayerId, LayerModel};
use crate::handle::{Bound, Demand, FenceWatch, Fenced, HandleCore, Hosted, Watches, wake};
use crate::motion::UiContext;
use crate::prop::PropFrom;
use crate::scroll::ScrollHandle;
use crate::tree::{ElementId, PaintRegion, Tree};
use rouge_reactive::{Memo, Stored, memo, stored, use_context};
use rouge_render::{Corners, Point, Rect, Size};
use std::cell::{Cell, RefCell};

/// Everything about an element's placement that only a layout pass can change.
///
/// The animated half of a world transform lives in [`LayerModel`], which the
/// compositor replica keeps current on its own, so a snapshot taken at layout
/// time stays accurate for as long as the layout does and an anchor can answer
/// a read between passes without reaching for the tree.
#[derive(Default)]
pub(crate) struct Frame {
    pub(crate) element: ElementId,
    pub(crate) revision: u64,
    pub(crate) bounds: Rect,
    pub(crate) window: Rect,
    pub(crate) corners: Corners,
    pub(crate) hidden: bool,
    pub(crate) occluded: bool,
    pub(crate) order: u32,
    pub(crate) steps: Vec<(LayerId, Rect)>,
    pub(crate) clips: Vec<(usize, Rect)>,
}

impl Frame {
    fn lift(&self, depth: usize, rect: Rect, layers: &LayerModel, at: f64) -> Rect {
        layers.transform_rect(&self.steps[..depth], rect, at)
    }

    pub(crate) fn to_window(&self, rect: Rect, layers: &LayerModel, at: f64) -> Rect {
        self.lift(self.steps.len(), rect, layers, at)
    }

    pub(crate) fn to_local(&self, point: Point, layers: &LayerModel, at: f64) -> Point {
        let inverses = self
            .steps
            .iter()
            .filter_map(|&(layer, pivot)| layers.pose(layer, at)?.transform(pivot).inverse());
        inverses.fold(point, |point, inverse| inverse.apply(point)) - self.bounds.origin
    }

    pub(crate) fn window_bounds(&self, layers: &LayerModel, at: f64) -> Rect {
        self.to_window(self.bounds, layers, at)
    }

    fn size(&self, _: &LayerModel, _: f64) -> Size {
        self.bounds.size
    }

    fn layout(&self, _: &LayerModel, _: f64) -> Rect {
        if self.hidden { Rect::ZERO } else { self.bounds }
    }

    pub(crate) fn shown_bounds(&self, layers: &LayerModel, at: f64) -> Rect {
        if self.hidden {
            Rect::ZERO
        } else {
            self.window_bounds(layers, at)
        }
    }

    pub(crate) fn paint_region(&self, layers: &LayerModel, at: f64) -> PaintRegion {
        self.clip(self.window_bounds(layers, at), layers, at)
    }

    pub(crate) fn clip(&self, frame: Rect, layers: &LayerModel, at: f64) -> PaintRegion {
        let region = PaintRegion {
            frame,
            corners: self.corners,
            ..PaintRegion::default()
        };
        let bounds =
            (self.clips.iter()).fold(frame.intersect(&self.window), |bounds, (depth, clip)| {
                if bounds.is_empty() {
                    bounds
                } else {
                    bounds.intersect(&self.lift(*depth, *clip, layers, at))
                }
            });
        if self.occluded || bounds.is_empty() {
            return region;
        }
        PaintRegion {
            bounds,
            order: self.order,
            ..region
        }
    }
}

#[derive(Default)]
struct Shared {
    bound: Bound,
    element: Cell<Option<ElementId>>,
    frame: RefCell<Option<Frame>>,
    size: Demand<Size>,
    layout: Demand<Rect>,
    bounds: Demand<Rect>,
    region: Demand<PaintRegion>,
    watches: Watches,
}

impl Hosted for Shared {
    fn bound(&self) -> &Bound {
        &self.bound
    }
}

impl Fenced for Shared {
    fn watches(&self) -> &Watches {
        &self.watches
    }

    fn seen(&self) -> Rect {
        self.sample(Frame::shown_bounds)
    }
}

impl Shared {
    fn sample<T: Default>(&self, live: impl FnOnce(&Frame, &LayerModel, f64) -> T) -> T {
        let frame = self.frame.borrow();
        frame
            .as_ref()
            .and_then(|frame| self.bound.sample(|layers, at| live(frame, layers, at)))
            .unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Anchor {
    shared: Stored<Shared>,
}

#[track_caller]
pub fn anchor() -> Anchor {
    Anchor {
        shared: stored(Shared {
            bound: Bound::of(use_context::<UiContext>().as_ref()),
            ..Shared::default()
        }),
    }
}

impl Anchor {
    #[track_caller]
    pub fn size(&self) -> Size {
        self.get(|shared| &shared.size, Frame::size)
    }

    #[track_caller]
    pub fn layout(&self) -> Rect {
        self.get(|shared| &shared.layout, Frame::layout)
    }

    #[track_caller]
    pub fn bounds(&self) -> Rect {
        self.get(|shared| &shared.bounds, Frame::shown_bounds)
    }

    #[track_caller]
    pub fn paint_region(&self) -> PaintRegion {
        self.get(|shared| &shared.region, Frame::paint_region)
    }

    #[track_caller]
    pub fn fenced_memo<T: PartialEq + 'static>(
        &self,
        compute: impl Fn(Rect) -> (T, RectFence) + 'static,
    ) -> Memo<T> {
        let watch = FenceWatch::new(self.shared);
        memo(move || watch.read(&compute))
    }

    pub(crate) fn crossing(&self, layers: &LayerModel, at: f64) -> Option<f64> {
        let crossing = self.shared.try_with(|shared| {
            let (fence, size) = shared.watches.fence()?;
            let frame = shared.frame.borrow();
            let frame = frame.as_ref()?;
            let bounds = frame.shown_bounds(layers, at);
            if size != Some(bounds.size) || !fence.contains(bounds.origin) {
                return Some(at);
            }
            if frame.hidden {
                return None;
            }
            layers.origin_crossing(&frame.steps, bounds.origin, fence, at)
        });
        crossing.flatten()
    }

    #[track_caller]
    fn get<T: Clone + Default + PartialEq + 'static>(
        &self,
        slot: impl FnOnce(&Shared) -> &Demand<T>,
        live: impl FnOnce(&Frame, &LayerModel, f64) -> T,
    ) -> T {
        self.shared.read(slot, |shared| shared.sample(live))
    }

    pub(crate) fn attach(&self, context: &UiContext) {
        self.shared.attach(context);
    }

    pub(crate) fn bind(&self, id: ElementId) {
        self.shared.try_with(|shared| shared.element.set(Some(id)));
    }

    pub(crate) fn element(&self) -> Option<ElementId> {
        self.shared
            .try_with(|shared| shared.element.get())
            .flatten()
    }

    pub(crate) fn unbind(&self, id: ElementId) {
        self.shared.try_with(|shared| {
            if shared.element.get() == Some(id) {
                shared.element.set(None);
            }
            let bound = shared.frame.borrow().as_ref().map(|frame| frame.element);
            if bound == Some(id) {
                shared.frame.replace(None);
            }
        });
    }

    pub(crate) fn follows(&self) -> bool {
        self.shared.observes(|shared| {
            shared.bounds.observed().is_some() || shared.region.observed().is_some()
        })
    }

    /// Refreshes the layout snapshot when it is older than the tree, then
    /// forwards each value that still has a live subscriber.
    pub(crate) fn publish(&self, tree: &Tree, id: ElementId, within: Option<Rect>) {
        let crossed = self.shared.try_with(|shared| {
            {
                let mut slot = shared.frame.borrow_mut();
                let stale = (slot.as_ref())
                    .is_none_or(|frame| frame.element != id || frame.revision != tree.revision());
                let frame = slot.get_or_insert_with(Frame::default);
                if stale {
                    tree.fill_frame(id, frame);
                }
                if let Some(rect) = within {
                    frame.bounds = rect;
                }
            }
            shared.size.publish(|| shared.sample(Frame::size));
            shared.layout.publish(|| shared.sample(Frame::layout));
            shared.bounds.publish(|| shared.seen());
            shared.region.publish(|| shared.sample(Frame::paint_region));
            shared.watches.cross(|| shared.seen())
        });
        wake(crossed);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leader {
    Scroll(ScrollHandle),
    Anchor(Anchor),
    Rect(Rect),
}

impl PropFrom<ScrollHandle> for Leader {
    fn prop_from(handle: ScrollHandle) -> Self {
        Leader::Scroll(handle)
    }
}

impl PropFrom<Anchor> for Leader {
    fn prop_from(anchor: Anchor) -> Self {
        Leader::Anchor(anchor)
    }
}

impl PropFrom<Rect> for Leader {
    fn prop_from(rect: Rect) -> Self {
        Leader::Rect(rect)
    }
}
