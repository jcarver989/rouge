use crate::compositor::LayerId;
use crate::event::{DragAxis, PointerButton};
use crate::tree::{ElementId, On, Tree};
use rouge_reactive::ReadSignal;
use rouge_render::Point;
use std::collections::VecDeque;

pub(super) const DRAG_SLOP: f32 = 3.0;
const HELD_DRAG_SLOP: f32 = 5.0;
const TOUCH_SLOP: f32 = 8.0;
const VELOCITY_WINDOW: f64 = 0.1;

#[derive(Default)]
pub(super) enum Gesture {
    #[default]
    Idle,
    Pressed(PointerButton),
    Tap(Point),
    Pending(Drag),
    Dragging(Drag),
    Panning(Point, ScrollDrag),
}

pub(super) struct Drag {
    pub element: ElementId,
    pub start: Point,
    pub local_start: Point,
    pub last: Point,
    pub ticked: f64,
    pub samples: Samples,
    pub ready: Option<ReadSignal<bool>>,
    axis: Option<DragAxis>,
    touch: bool,
}

impl Gesture {
    fn press_without_drag(touch: bool, start: Point) -> Self {
        if touch {
            Self::Tap(start)
        } else {
            Self::Pressed(PointerButton::Primary)
        }
    }

    pub(super) fn press(tree: &Tree, path: &[ElementId], start: Point, touch: bool) -> Self {
        let Some((element, local_start)) =
            tree.listeners(path, On::Drag)
                .into_iter()
                .find_map(|(element, _)| {
                    tree.drag_start(element, start)
                        .map(|local| (element, local))
                })
        else {
            return Self::press_without_drag(touch, start);
        };
        let now = tree.now();
        Self::Pending(Drag {
            element,
            start,
            touch,
            local_start,
            last: start,
            ticked: now,
            samples: Samples(VecDeque::from([(now, start)])),
            axis: tree.drag_axis(element),
            ready: touch.then(|| tree.touch_drag_when(element)).flatten(),
        })
    }

    pub(super) fn button(&self) -> Option<PointerButton> {
        match self {
            Self::Idle | Self::Panning(..) => None,
            Self::Pressed(button) => Some(*button),
            _ => Some(PointerButton::Primary),
        }
    }

    pub(super) fn touch(&self) -> bool {
        match self {
            Self::Idle | Self::Pressed(_) => false,
            Self::Pending(drag) | Self::Dragging(drag) => drag.touch,
            Self::Tap(_) | Self::Panning(..) => true,
        }
    }

    pub(super) fn movement(&mut self, tree: &Tree, position: Point, pan: bool) -> Movement {
        let start = match self {
            Self::Tap(start) => *start,
            Self::Pending(drag) => drag.start,
            _ => return Movement::Continue,
        };
        let travel = position - start;
        let panning = pan && travel.x.hypot(travel.y) >= TOUCH_SLOP;
        if let Self::Pending(drag) = self {
            let delta = position - drag.last;
            let gated = drag.ready.is_some();
            let slop = if gated { HELD_DRAG_SLOP } else { DRAG_SLOP };
            if gated && !drag.armed() {
                drag.last = position;
            } else if delta.x.hypot(delta.y) < slop {
                return Movement::Continue;
            } else if drag.axis.is_some_and(|axis| {
                !axis.follows(travel)
                    || (pan && !gated && tree.scroll_target(Point::ZERO - travel, false).is_some())
            }) {
                *self = Self::press_without_drag(drag.touch, start);
            } else {
                return Movement::StartDrag;
            }
        }
        if panning {
            Movement::StartPan(start)
        } else {
            Movement::Continue
        }
    }
}

pub(super) enum Movement {
    Continue,
    StartDrag,
    StartPan(Point),
}

impl Drag {
    pub(super) fn armed(&self) -> bool {
        self.ready.is_some_and(|gate| gate.try_get() == Some(true))
    }
}

#[derive(Default)]
pub(super) struct ScrollDrag {
    layer: Option<LayerId>,
    travel: Point,
    samples: Samples,
}

impl ScrollDrag {
    pub(super) fn push(&mut self, tree: &Tree, by: Point) -> Option<LayerId> {
        self.layer = self.layer.or_else(|| tree.scroll_target(by, true));
        self.travel = self.travel + by;
        self.samples.push(tree.now(), self.travel);
        self.layer
    }

    pub(super) fn release(self, now: f64) -> Option<(LayerId, Point)> {
        Some((self.layer?, self.samples.velocity(now)))
    }
}

#[derive(Default)]
pub(super) struct Samples(VecDeque<(f64, Point)>);

impl Samples {
    pub(super) fn push(&mut self, at: f64, position: Point) {
        self.0.push_back((at, position));
        while let Some((from, _)) = self.0.front()
            && at - from > VELOCITY_WINDOW
        {
            self.0.pop_front();
        }
    }

    pub(super) fn velocity(&self, now: f64) -> Point {
        let (Some((from, first)), Some((to, last))) = (self.0.front(), self.0.back()) else {
            return Point::ZERO;
        };
        let elapsed = (to - from) as f32;
        if elapsed <= 1.0e-4 || now - to > VELOCITY_WINDOW {
            return Point::ZERO;
        }
        Point::new((last.x - first.x) / elapsed, (last.y - first.y) / elapsed)
    }
}
