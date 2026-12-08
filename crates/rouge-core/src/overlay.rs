use crate::animation::{RectFence, SpanFence};
use crate::compositor::Link;
use rouge_render::{Point, Rect, Size};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Placement {
    #[default]
    Below,
    Above,
    Right,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub side: Placement,
    pub offset: Point,
    pub within: Rect,
    pub max_size: Size,
    pub safe: RectFence,
}

impl Placed {
    pub fn origin(&self, target: Rect) -> Point {
        self.link().origin(target, Size::ZERO)
    }

    pub fn link(&self) -> Link {
        Link::Offset {
            x: self.offset.x,
            y: self.offset.y,
            within: Some(self.within),
        }
    }
}

impl Placement {
    pub fn solve(
        self,
        target: Rect,
        measured: Size,
        within: Size,
        gap: f32,
        avoid: &[Rect],
    ) -> Placed {
        let space = Space::new(self, target, within, gap);
        let preferred = space.placed(measured, space.prefers_after(measured));
        let clear = |placed: &Placed| {
            let panel = Rect {
                origin: placed.origin(target),
                size: measured,
            };
            avoid.iter().all(|page| panel.intersect(page).is_empty())
        };
        if clear(&preferred) {
            let panel = preferred.origin(target);
            let safe = avoid.iter().fold(preferred.safe, |safe, page| {
                keep_clear(safe, target.origin, panel, measured, page)
            });
            return Placed { safe, ..preferred };
        }
        let inside = |placed: &Placed| {
            let origin = placed.origin(target);
            origin.x >= 0.0
                && origin.y >= 0.0
                && origin.x + measured.width <= within.width
                && origin.y + measured.height <= within.height
        };
        let sides = self.fallbacks().into_iter().map(|side| {
            let space = Space::new(side, target, within, gap);
            space.placed(measured, space.after_first)
        });
        let stepped = sides
            .into_iter()
            .find(|placed| inside(placed) && clear(placed));
        Placed {
            max_size: preferred.max_size,
            safe: RectFence::at(target.origin),
            ..stepped.unwrap_or(preferred)
        }
    }

    fn fallbacks(self) -> [Placement; 4] {
        match self {
            Placement::Below => [Self::Below, Self::Above, Self::Right, Self::Left],
            Placement::Above => [Self::Above, Self::Below, Self::Right, Self::Left],
            Placement::Right => [Self::Right, Self::Left, Self::Below, Self::Above],
            Placement::Left => [Self::Left, Self::Right, Self::Below, Self::Above],
        }
    }
}

fn keep_clear(safe: RectFence, target: Point, panel: Point, size: Size, page: &Rect) -> RectFence {
    let gaps = [
        page.origin.x - (panel.x + size.width),
        panel.x - page.max().x,
        page.origin.y - (panel.y + size.height),
        panel.y - page.max().y,
    ];
    let widest = (0..4).fold(0, |widest, side| {
        if gaps[side] > gaps[widest] {
            side
        } else {
            widest
        }
    });
    let room = gaps[widest].max(0.0);
    let limit = match widest {
        0 => RectFence::horizontal(SpanFence::below(target.x + room)),
        1 => RectFence::horizontal(SpanFence::above(target.x - room)),
        2 => RectFence::vertical(SpanFence::below(target.y + room)),
        _ => RectFence::vertical(SpanFence::above(target.y - room)),
    };
    safe.intersect(limit)
}

#[derive(Clone, Copy, PartialEq)]
struct Space {
    horizontal: bool,
    after_first: bool,
    main_extent: f32,
    cross_extent: f32,
    start: f32,
    length: f32,
    gap: f32,
}

impl Space {
    fn new(placement: Placement, anchor: Rect, window: Size, gap: f32) -> Self {
        let horizontal = matches!(placement, Placement::Left | Placement::Right);
        let (start, length, main_extent, cross_extent) = if horizontal {
            (
                anchor.origin.x,
                anchor.size.width,
                window.width,
                window.height,
            )
        } else {
            (
                anchor.origin.y,
                anchor.size.height,
                window.height,
                window.width,
            )
        };
        Self {
            horizontal,
            after_first: matches!(placement, Placement::Below | Placement::Right),
            main_extent,
            cross_extent,
            start,
            length,
            gap,
        }
    }

    fn before(self) -> f32 {
        (self.start - self.gap).clamp(0.0, self.main_extent)
    }

    fn after(self) -> f32 {
        (self.start + self.length + self.gap).clamp(0.0, self.main_extent)
    }

    fn split(self, size: Size) -> (f32, f32) {
        if self.horizontal {
            (size.width, size.height)
        } else {
            (size.height, size.width)
        }
    }

    fn join<T>(self, main: T, cross: T) -> (T, T) {
        if self.horizontal {
            (main, cross)
        } else {
            (cross, main)
        }
    }

    fn limit(self) -> f32 {
        self.before().max(self.main_extent - self.after()).floor()
    }

    fn prefers_after(self, size: Size) -> bool {
        let (main_size, _) = self.split(size);
        let (before, after_space) = (self.before(), self.main_extent - self.after());
        if self.after_first {
            main_size <= after_space || after_space >= before
        } else {
            main_size > before && after_space > before
        }
    }

    fn placed(self, panel: Size, after: bool) -> Placed {
        let (main_size, cross_size) = self.split(panel);
        let (shift, low) = if after {
            (self.length + self.gap, 0.0)
        } else {
            (-self.gap - main_size, -main_size)
        };
        let (x, y) = self.join(shift, 0.0);
        let (left, top) = self.join(low, 0.0);
        let (width, height) =
            self.join(self.main_extent, (self.cross_extent - cross_size).max(0.0));
        let side = match (self.horizontal, after) {
            (false, true) => Placement::Below,
            (false, false) => Placement::Above,
            (true, true) => Placement::Right,
            (true, false) => Placement::Left,
        };
        let (max_w, max_h) = self.join(self.limit(), self.cross_extent.floor());
        let (safe_x, safe_y) = self.join(self.settled(main_size, after), SpanFence::OPEN);
        Placed {
            side,
            offset: Point::new(x, y),
            within: Rect::new(left, top, width, height),
            max_size: Size::new(max_w, max_h),
            safe: RectFence {
                x: safe_x,
                y: safe_y,
            },
        }
    }

    fn settled(self, main_size: f32, after: bool) -> SpanFence {
        let still = SpanFence::between(self.start, self.start);
        if main_size >= self.limit() {
            return still;
        }
        let (fits, room) = (main_size.ceil(), self.main_extent - self.length - self.gap);
        let span = match (after, self.after_first) {
            (true, true) => SpanFence::below(room - fits),
            (true, false) => {
                SpanFence::below((room - fits).min((main_size + self.gap).next_down()))
            }
            (false, false) => SpanFence::above(fits + self.gap),
            (false, true) => SpanFence::above((fits + self.gap).max((room - main_size).next_up())),
        };
        if span.contains(self.start) {
            span
        } else {
            still
        }
    }
}
