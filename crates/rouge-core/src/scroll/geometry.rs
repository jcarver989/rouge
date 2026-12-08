use super::ScrollHandle;
use super::heights::Heights;
use super::source::VirtualSource;
use crate::animation::SpanFence;
use crate::prop::Prop;
use rouge_reactive::{Memo, Signal, batch, effect, signal, untrack};
use rouge_render::{Point, Size};
use rustc_hash::FxHashMap;
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

const EDGE_SLACK: f32 = 0.5;

#[derive(Clone)]
pub(super) struct Rows {
    heights: Rc<RefCell<Heights>>,
    pub(super) version: Signal<u64>,
}

impl Rows {
    pub(super) fn new() -> Self {
        Self {
            heights: Rc::new(RefCell::new(Heights::new(0, 0.0, |_| None))),
            version: signal(0),
        }
    }

    pub(super) fn with<T>(&self, read: impl FnOnce(&Heights) -> T) -> T {
        self.version.get();
        read(&self.heights.borrow())
    }

    fn update(
        &self,
        scroll: ScrollHandle,
        anchor: impl FnOnce(usize) -> Option<usize>,
        change: impl FnOnce(&mut Heights) -> bool,
    ) {
        let current = untrack(|| scroll.offset());
        let y = current.y;
        let (index, within) = {
            let heights = self.heights.borrow();
            let index = heights.item_at(y);
            (index, (y - heights.top(index)).max(0.0))
        };
        let anchor = anchor(index);
        let mut heights = self.heights.borrow_mut();
        let was_empty = heights.count() == 0;
        if !change(&mut heights) {
            return;
        }
        let offset = if heights.count() == 0 {
            0.0
        } else if was_empty || y < 0.0 {
            y
        } else {
            let index = anchor.unwrap_or(index).min(heights.count() - 1);
            let within = within.min(heights.height(index));
            heights.top(index) + within
        };
        drop(heights);
        batch(|| {
            if y != offset {
                scroll.anchor_to(Point::new(current.x, offset));
            }
            self.version.update(|version| *version += 1);
        });
    }
}

pub(super) type Entry<T> = (<T as VirtualSource>::Key, u64);
pub(super) type Items<T> = Memo<Vec<(usize, Entry<T>)>>;

pub(super) struct Source<T: VirtualSource> {
    pub(super) data: Rc<T>,
    pub(super) count: Memo<usize>,
    pub(super) items: Items<T>,
    rows: Rows,
    scroll: ScrollHandle,
    measured: RefCell<FxHashMap<usize, Entry<T>>>,
    live: RefCell<FxHashMap<Entry<T>, f32>>,
    reports: Option<Signal<u64>>,
    minimum: f32,
    width: Cell<f32>,
}

impl<T: VirtualSource> Source<T> {
    pub(super) fn new(
        data: Rc<T>,
        count: Memo<usize>,
        items: Items<T>,
        rows: Rows,
        scroll: ScrollHandle,
        measuring: bool,
    ) -> Self {
        Self {
            data,
            count,
            items,
            rows,
            scroll,
            measured: RefCell::default(),
            live: RefCell::default(),
            reports: measuring.then(|| signal(0)),
            minimum: if measuring { 1.0 } else { 0.0 },
            width: Cell::new(0.0),
        }
    }

    pub(super) fn key(&self, index: usize) -> Option<Entry<T>> {
        (index < self.count.get_untracked())
            .then(|| self.data.entry(index))
            .flatten()
    }

    pub(super) fn is_laid_out(&self, index: usize) -> bool {
        if let Some(reports) = self.reports {
            reports.get();
        }
        self.items.with(|items| {
            let at = items.binary_search_by_key(&index, |(at, _)| *at);
            at.is_ok_and(|at| self.live.borrow().contains_key(&items[at].1))
        })
    }

    pub(super) fn laid_out(&self, width: f32, reported: &[(usize, f32)]) {
        if !self.count.is_alive() || width <= 0.0 {
            return;
        }
        let resized = self.width.replace(width) != width;
        let news = self.items.with_untracked(|items| {
            let live = self.live.borrow();
            reported.iter().any(|&(index, height)| {
                let at = items.binary_search_by_key(&index, |(at, _)| *at);
                height >= 1.0 && at.is_ok_and(|at| live.get(&items[at].1) != Some(&height))
            })
        });
        if resized || news {
            self.apply(resized, reported);
        }
    }

    fn relocate(&self, index: usize, key: &Entry<T>) -> Option<usize> {
        if self.key(index).as_ref() == Some(key) {
            return Some(index);
        }
        let found = self.data.index_of(&key.0)?;
        (self.key(found).as_ref() == Some(key)).then_some(found)
    }

    fn anchor(&self, index: usize, resized: bool) -> Option<usize> {
        let window = self.items.get_untracked();
        let split = window.partition_point(|(at, _)| *at < index);
        let (before, after) = window.split_at(split);
        if let Some((at, key)) = after.first().filter(|(at, _)| *at == index) {
            let found = self.relocate(*at, key);
            if found.is_some() || !resized {
                return found.or(Some(index));
            }
        }
        let mut candidates = after.iter().chain(before.iter().rev());
        candidates.find_map(|(at, key)| self.relocate(*at, key))
    }

    fn rebuild(&self, count: usize, base: f32, resized: bool) {
        let carried: Vec<_> = {
            let heights = self.rows.heights.borrow();
            let measured = self.measured.borrow();
            let entries = measured
                .iter()
                .filter_map(|(index, key)| Some((*index, key.clone(), heights.measured(*index)?)));
            entries.collect()
        };
        let estimate = |index| Some(fit(self.data.estimate_height(index)?, self.minimum));
        let mut next = untrack(|| Heights::new(count, base, estimate));
        let mut keys = FxHashMap::default();
        for (index, key, height) in carried {
            if let Some(target) = self.relocate(index, &key) {
                next.measure(target, height);
                keys.insert(target, key);
            }
        }
        *self.measured.borrow_mut() = keys;
        self.rows.update(
            self.scroll,
            |index| self.anchor(index, resized),
            |current| {
                *current = next;
                true
            },
        );
    }

    fn prune_live(items: &[(usize, Entry<T>)], live: &mut FxHashMap<Entry<T>, f32>) {
        if live.is_empty() {
            return;
        }
        let mut kept = FxHashMap::default();
        for (_, key) in items {
            kept.extend(live.remove_entry(key));
        }
        *live = kept;
    }

    fn estimate(&self, estimates: &[(usize, f32)]) {
        self.items
            .with_untracked(|items| Self::prune_live(items, &mut self.live.borrow_mut()));
        if estimates.is_empty() {
            return;
        }
        self.rows.update(
            self.scroll,
            |_| None,
            |heights| {
                let mut changed = false;
                for &(index, height) in estimates {
                    if index < heights.count() {
                        changed |= heights.set_estimate(index, fit(height, self.minimum));
                    }
                }
                changed
            },
        );
    }

    fn apply(&self, forget: bool, reported: &[(usize, f32)]) {
        let mut fresh = false;
        let mounted: Vec<(usize, Entry<T>, f32)> = self.items.with_untracked(|items| {
            let mut live = self.live.borrow_mut();
            Self::prune_live(items, &mut live);
            for &(index, height) in reported.iter().filter(|(_, height)| *height >= 1.0) {
                if let Ok(at) = items.binary_search_by_key(&index, |(at, _)| *at) {
                    fresh |= live.insert(items[at].1.clone(), height).is_none();
                }
            }
            let heights = items
                .iter()
                .filter_map(|(index, key)| Some((*index, key.clone(), *live.get(key)?)));
            heights.collect()
        });
        if !forget && mounted.is_empty() {
            return;
        }
        self.rows.update(
            self.scroll,
            |_| None,
            |heights| {
                let mut placed = self.measured.borrow_mut();
                let mut changed = forget && heights.clear_measurements();
                if forget {
                    placed.clear();
                }
                for (index, key, height) in mounted {
                    if index < heights.count() {
                        changed |= heights.measure(index, height);
                        placed.insert(index, key);
                    }
                }
                changed
            },
        );
        if let Some(reports) = self.reports.filter(|_| fresh) {
            reports.update(|reports| *reports += 1);
        }
    }
}

pub(super) fn follow_structure<T: VirtualSource>(source: Rc<Source<T>>, row_height: Prop<f32>) {
    let structure = signal(0_u64);
    follow_keys(source.clone(), structure);
    let mut previous = None;
    effect(move || {
        let count = source.count.get();
        let base = fit(row_height.get(), source.minimum);
        structure.get();
        let resized = previous
            .replace(count)
            .is_some_and(|before| before != count);
        source.rebuild(count, base, resized);
    });
}

fn follow_keys<T: VirtualSource>(source: Rc<Source<T>>, structure: Signal<u64>) {
    let mut previous = None;
    effect(move || {
        let items = source.items.get();
        let moved = items
            .iter()
            .filter(|(index, key)| source.key(*index).as_ref() != Some(key))
            .count();
        let remounted = previous.replace(items.clone()) != Some(items);
        if moved > 0 || !remounted {
            untrack(|| structure.update(|version| *version += 1));
        }
    });
}

pub(super) fn follow_mounted<T: VirtualSource>(source: Rc<Source<T>>) {
    effect(move || {
        let estimates: Vec<_> = source.items.with(|items| {
            let sampled = items
                .iter()
                .filter_map(|(index, _)| Some((*index, source.data.estimate_height(*index)?)));
            sampled.collect()
        });
        untrack(|| source.estimate(&estimates));
    });
}

pub(super) fn top_row(heights: &Heights, y: f32) -> (usize, SpanFence) {
    let last = heights.count().saturating_sub(1);
    let index = heights.starting_before(y, false).min(last);
    let lo = match index {
        0 => f32::NEG_INFINITY,
        _ => heights.top(index - 1).next_up(),
    };
    let hi = if index >= last {
        f32::INFINITY
    } else {
        heights.top(index)
    };
    (index, SpanFence::between(lo, hi))
}

pub(super) fn visible(heights: &Heights, y: f32, viewport: Size) -> (Range<usize>, SpanFence) {
    if viewport.height <= 0.0 || viewport.width <= 0.0 {
        return (0..0, SpanFence::OPEN);
    }
    let count = heights.count();
    let first = heights.item_at(y);
    let last = heights.starting_before(y + viewport.height, false);
    let leading = SpanFence::between(
        if first == 0 {
            f32::NEG_INFINITY
        } else {
            heights.top(first)
        },
        if first + 1 >= count {
            f32::INFINITY
        } else {
            heights.top(first + 1).next_down()
        },
    );
    let trailing = SpanFence::between(
        if last == 0 {
            f32::NEG_INFINITY
        } else {
            heights.top(last - 1) - viewport.height + EDGE_SLACK
        },
        if last >= count {
            f32::INFINITY
        } else {
            heights.top(last) - viewport.height - EDGE_SLACK
        },
    );
    (first.min(last)..last, leading.intersect(trailing))
}

pub(super) fn window(
    heights: &Heights,
    y: f32,
    viewport: Size,
    overscan: usize,
    kept: (usize, usize),
) -> ((usize, usize), SpanFence) {
    let (visible, _) = visible(heights, y, viewport);
    let count = heights.count();
    if visible.is_empty() {
        let fence = if count == 0 || viewport.height <= 0.0 || viewport.width <= 0.0 {
            SpanFence::OPEN
        } else {
            SpanFence::below(-viewport.height)
        };
        return ((0, 0), fence);
    }
    let start = (visible.start / overscan * overscan).saturating_sub(overscan);
    let end = visible
        .end
        .div_ceil(overscan)
        .saturating_add(1)
        .saturating_mul(overscan)
        .min(count);
    let (start, end) = if kept.0 <= start && end <= kept.1 && kept.1 <= count {
        kept
    } else {
        (start, end)
    };
    let lo = if start == 0 {
        f32::NEG_INFINITY
    } else {
        heights.top(start + overscan)
    };
    let hi = if end >= count {
        f32::INFINITY
    } else {
        heights.top((end / overscan * overscan).saturating_sub(overscan)) - viewport.height
    };
    ((start, end), SpanFence::between(lo, hi))
}

fn fit(height: f32, minimum: f32) -> f32 {
    if height.is_finite() {
        height.max(minimum)
    } else {
        minimum
    }
}
