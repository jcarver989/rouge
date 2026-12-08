use super::layers::Slot;
use super::{ElementId, Tree, Walk};
use crate::anchor::{Anchor, Frame};
use crate::canvas::{PaintOp, TextHit};
use crate::compositor::LayerModel;
use crate::event::DragAxis;
use crate::scroll::ScrollHandle;
use rouge_reactive::batch;
use rouge_render::{Affine, Corners, Point, Rect, Size};
use std::borrow::Cow;
use std::cmp::Ordering;
use std::iter::successors;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaintRegion {
    pub frame: Rect,
    pub corners: Corners,
    pub bounds: Rect,
    pub order: u32,
}

impl Tree {
    pub(crate) fn publish(&self) {
        if self.motions.is_empty() && self.observers.is_empty() {
            return;
        }
        batch(|| {
            self.publish_motions();
            for &id in &self.observers {
                self.publish_observers(id);
            }
        });
    }

    pub(crate) fn now(&self) -> f64 {
        self.clock.get().now()
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(super) fn relaid_out(&mut self) {
        self.revision += 1;
    }

    pub(crate) fn following(&self) -> bool {
        let layers = self.layers.read();
        layers.is_animating()
            && ((self.motions.iter()).any(|(id, motion)| motion.follows() && layers.is_moving(*id))
                || self.observers.iter().any(|id| self.follows(*id)))
    }

    pub(crate) fn publish_motions(&self) {
        if self.motions.is_empty() {
            return;
        }
        batch(|| {
            let (layers, at) = (self.layers.read(), self.now());
            for motion in self.motions.values() {
                motion.publish(&layers, at);
            }
        });
    }

    fn with_chain<T>(&self, id: ElementId, f: impl FnOnce(&[ElementId]) -> T) -> T {
        let mut stack = [id; 64];
        let mut len = 0;
        let mut current = Some(id);
        while let Some(node) = current {
            if len == stack.len() {
                let chain = self.chain(id);
                return f(&chain);
            }
            stack[len] = node;
            len += 1;
            current = self.elements.get(node).and_then(|element| element.parent);
        }
        stack[..len].reverse();
        f(&stack[..len])
    }

    pub(crate) fn fill_frame(&self, id: ElementId, frame: &mut Frame) {
        let window = Rect::new(0.0, 0.0, self.size.width, self.size.height);
        frame.element = id;
        frame.revision = self.revision;
        frame.window = window;
        frame.hidden = false;
        frame.occluded = false;
        frame.steps.clear();
        frame.clips.clear();
        let Some(target) = self.elements.get(id) else {
            frame.bounds = Rect::ZERO;
            frame.corners = Corners::ZERO;
            frame.order = 0;
            return;
        };
        frame.bounds = target.bounds;
        frame.corners = target.effective_style().corner_radii;
        frame.order = target.order;
        self.with_chain(id, |chain| {
            for (index, &node) in chain.iter().enumerate() {
                let element = &self.elements[node];
                let last = index + 1 == chain.len();
                if let Some(layer) = element.layer(Slot::Own) {
                    frame.steps.push((layer.id, element.bounds));
                }
                let depth = frame.steps.len();
                if !last && let Some(layer) = element.layer(Slot::Content) {
                    frame.steps.push((layer.id, element.bounds));
                }
                frame.hidden |= element.hidden();
                frame.occluded |= element.unseen();
                if !last && element.clips_children() {
                    let (r, b) = (element.bounds, element.border);
                    frame.clips.push((
                        depth,
                        Rect::new(
                            r.origin.x + b.left,
                            r.origin.y + b.top,
                            r.size.width - b.left - b.right,
                            r.size.height - b.top - b.bottom,
                        ),
                    ));
                }
            }
        });
    }

    fn with_frame<T>(&self, id: ElementId, read: impl FnOnce(&Frame, &LayerModel, f64) -> T) -> T {
        let mut frame = Frame::default();
        self.fill_frame(id, &mut frame);
        read(&frame, &self.layers.read(), self.now())
    }

    pub(crate) fn named_bounds(&self) -> Vec<(String, Rect)> {
        self.visible_preorder(self.root)
            .filter_map(|id| Some((self.test_id(id)?.into_owned(), self.window_bounds(id))))
            .collect()
    }

    pub(crate) fn bounds_of_all(&self, name: &str) -> Vec<Rect> {
        self.named_rects(name)
            .map(|(id, rect)| self.to_window(id, rect))
            .collect()
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn visible_bounds_of(&self, name: &str) -> Option<Rect> {
        let (id, rect) = self.named_rects(name).next()?;
        let clipped = |frame: &Frame, layers: &LayerModel, at| {
            frame.clip(frame.to_window(rect, layers, at), layers, at)
        };
        Some(self.with_frame(id, clipped).bounds)
    }

    pub(crate) fn test_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self
            .visible_preorder(self.root)
            .flat_map(|id| {
                let regions = self.elements[id]
                    .kind
                    .canvas()
                    .into_iter()
                    .flat_map(|canvas| &canvas.ops)
                    .filter_map(|op| match op {
                        PaintOp::Region { name, .. } => Some(name.clone()),
                        PaintOp::Text(run) => run.run.name.clone(),
                        _ => None,
                    });
                let own = self.test_id(id).map(Cow::into_owned);
                own.into_iter().chain(regions)
            })
            .collect();
        ids.sort();
        ids.dedup();
        ids
    }

    pub(crate) fn texts(&self) -> Vec<String> {
        self.visible_preorder(self.root)
            .filter_map(|id| self.elements[id].kind.text())
            .map(|text| text.content.clone())
            .filter(|text| !text.trim().is_empty())
            .collect()
    }

    pub(crate) fn blocker(&self, name: &str, index: usize, point: Point) -> Option<String> {
        let (target, _) = self.named_rects(name).nth(index)?;
        let path = self.hit_test(point);
        if path.contains(&target) {
            return None;
        }
        Some(match path.last() {
            Some(hit) => self.describe(*hit),
            None if self.paint_region(target).bounds.is_empty() => {
                "nothing: it is clipped or outside the window".into()
            }
            None => "nothing: no element accepts the pointer there".into(),
        })
    }

    pub(super) fn named_rects<'a>(
        &'a self,
        name: &'a str,
    ) -> impl Iterator<Item = (ElementId, Rect)> + 'a {
        self.visible_preorder(self.root).flat_map(move |id| {
            let element = &self.elements[id];
            let own = (self.test_id(id).as_deref() == Some(name)).then_some(element.bounds);
            let canvas = element
                .kind
                .canvas()
                .into_iter()
                .flat_map(|canvas| &canvas.ops)
                .filter_map(move |op| {
                    let rect = match op {
                        PaintOp::Region { name: region, rect } if region == name => *rect,
                        PaintOp::Text(run) if run.run.name.as_deref() == Some(name) => run.bounds(),
                        _ => return None,
                    };
                    Some(rect.translate(element.bounds.origin))
                });
            own.into_iter().chain(canvas).map(move |rect| (id, rect))
        })
    }

    pub(crate) fn text_of(&self, name: &str) -> Option<String> {
        let found = self
            .visible_preorder(self.root)
            .find(|id| self.test_id(*id).as_deref() == Some(name))?;
        Some(
            self.visible_preorder(found)
                .filter_map(|id| self.elements[id].kind.text())
                .map(|data| data.content.as_str())
                .collect(),
        )
    }

    pub(crate) fn text_bounds(&self, needle: &str) -> Option<Rect> {
        self.visible_preorder(self.root).find_map(|id| {
            let element = &self.elements[id];
            let text = element.kind.text()?;
            let start = text.content.find(needle)?;
            let layout = text.layout.as_ref()?;
            let rect = layout
                .selection_rects(layout.select(start, start + needle.len()))
                .into_iter()
                .next()?;
            let origin = element.bounds.origin + text.inset;
            let local = Rect::new(
                origin.x + rect.x,
                origin.y + rect.y,
                rect.width,
                rect.height,
            );
            Some(self.to_window(id, local))
        })
    }

    pub(crate) fn text_hit(&self, id: ElementId, point: Point) -> Option<TextHit> {
        let kind = &self.elements.get(id)?.kind;
        let local = self.to_local(id, point);
        if let Some(text) = kind.text() {
            let point = local - text.inset;
            let index = text.layout.as_ref()?.index_at(point.x, point.y)?;
            return Some(TextHit { tag: 0, index });
        }
        kind.canvas()?.ops.iter().rev().find_map(|op| match op {
            PaintOp::Text(run) => run.hit(local),
            _ => None,
        })
    }

    pub(crate) fn to_local(&self, id: ElementId, point: Point) -> Point {
        self.with_frame(id, |frame, layers, at| frame.to_local(point, layers, at))
    }

    pub(crate) fn drag_axis(&self, id: ElementId) -> Option<DragAxis> {
        self.elements.get(id)?.flags.drag_axis
    }

    pub(crate) fn size_of(&self, id: ElementId) -> Size {
        self.elements
            .get(id)
            .map_or(Size::ZERO, |element| element.bounds.size)
    }

    pub(crate) fn window_bounds(&self, id: ElementId) -> Rect {
        self.with_frame(id, Frame::window_bounds)
    }

    pub(crate) fn shown_bounds(&self, id: ElementId) -> Rect {
        self.with_frame(id, Frame::shown_bounds)
    }

    pub(crate) fn paint_region(&self, id: ElementId) -> PaintRegion {
        self.with_frame(id, Frame::paint_region)
    }

    pub(super) fn to_window(&self, id: ElementId, rect: Rect) -> Rect {
        self.with_frame(id, |frame, layers, at| frame.to_window(rect, layers, at))
    }

    pub(super) fn test_id(&self, id: ElementId) -> Option<Cow<'_, str>> {
        let own = self.elements[id].extras()?.test_id.as_deref()?;
        let mut parts: Vec<&str> =
            successors(self.elements[id].parent, |id| self.elements[*id].parent)
                .filter_map(|id| {
                    self.elements[id]
                        .extras()
                        .filter(|extras| extras.test_scope)
                })
                .filter_map(|extras| extras.test_id.as_deref())
                .collect();
        if parts.is_empty() {
            return Some(Cow::Borrowed(own));
        }
        parts.reverse();
        parts.push(own);
        Some(Cow::Owned(parts.join("-")))
    }

    pub(super) fn enter(&self, id: ElementId, slot: Slot) -> Option<Affine> {
        let element = &self.elements[id];
        let pose = (self.layers.read()).pose(element.layer(slot)?.id, self.now())?;
        Some(pose.transform(element.bounds))
    }

    pub(super) fn nearest<T>(
        &self,
        candidates: impl Iterator<Item = (ElementId, T)>,
        position: Point,
        target: Option<ElementId>,
    ) -> Option<T> {
        let gap = |value: f32, low: f32, high: f32| (low - value).max(value - high).max(0.0);
        let scored = candidates.map(|(id, item)| {
            let rect = self.window_bounds(id);
            let vertical = gap(position.y, rect.origin.y, rect.max().y);
            let horizontal = gap(position.x, rect.origin.x, rect.max().x);
            ((target != Some(id), vertical, horizontal), item)
        });
        let nearest = scored.min_by(|(a, _), (b, _)| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        nearest.map(|(_, item)| item)
    }

    pub(super) fn scroll_ancestor(&self, id: ElementId) -> Option<ElementId> {
        let mut chain = self.chain(id).into_iter().rev();
        chain.find(|id| self.elements[*id].scroll().is_some())
    }

    pub(super) fn visible_preorder(&self, from: ElementId) -> impl Iterator<Item = ElementId> + '_ {
        self.walk([from], |_, element| {
            if element.hidden() {
                Walk::Prune
            } else {
                Walk::Both
            }
        })
    }

    fn follows(&self, id: ElementId) -> bool {
        successors(Some(id), |id| self.elements.get(*id)?.parent)
            .take(self.reach(id))
            .filter_map(|id| self.elements.get(id))
            .flat_map(|element| element.layers.iter().flatten())
            .any(|layer| self.layers.read().is_layer_moving(layer.id))
    }

    fn reach(&self, id: ElementId) -> usize {
        let Some(element) = self.elements.get(id) else {
            return 0;
        };
        let bounds = element
            .extras()
            .is_some_and(|extras| extras.anchors.iter().any(Anchor::follows));
        let tracked_text = element.kind.canvas().is_some_and(|canvas| {
            canvas.ops.iter().any(|op| {
                matches!(op, PaintOp::Text(shaped) if shaped.run.track.as_ref().is_some_and(|(_, anchor)| anchor.follows()))
            })
        });
        let scroll = element
            .scroll()
            .is_some_and(|scroll| scroll.handles.iter().any(ScrollHandle::follows));
        if bounds || tracked_text {
            usize::MAX
        } else {
            usize::from(scroll)
        }
    }

    fn publish_observers(&self, id: ElementId) {
        let Some(element) = self.elements.get(id) else {
            return;
        };
        if let Some(extras) = element.extras() {
            for anchor in &extras.anchors {
                anchor.publish(self, id, None);
            }
        }
        if let Some(canvas) = element.kind.canvas() {
            for op in &canvas.ops {
                if let PaintOp::Text(shaped) = op
                    && let Some((anchor, rect)) = shaped.tracked()
                {
                    anchor.publish(self, id, Some(rect.translate(element.bounds.origin)));
                }
            }
        }
        if let Some(scope) = element.edit_scope()
            && let Some(observer) = scope.selection_signal.filter(|o| o.is_alive())
        {
            observer.set_if_changed(scope.selection_range());
        }
        self.publish_scroll(id);
    }
}
