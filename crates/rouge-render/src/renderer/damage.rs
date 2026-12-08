use super::Area;
use crate::Rect;
use rustc_hash::FxHashSet;

const MAX_DAMAGE_RECTS: usize = 6;
pub(super) const DIRECT_DAMAGE: f64 = 0.7;
const DAMAGE_SLACK: f32 = 2.0;

#[derive(Clone, Copy)]
pub(super) struct Summary {
    pub(super) fingerprint: u64,
    pub(super) extent: Rect,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Reads {
    pub(super) region: Rect,
    pub(super) reach: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Drawn {
    pub(super) summary: Summary,
    pub(super) reads: Option<Reads>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Scissor {
    pub(super) x: u32,
    pub(super) y: u32,
    pub(super) width: u32,
    pub(super) height: u32,
}

impl Scissor {
    pub(super) fn full((width, height): (u32, u32)) -> Self {
        Scissor {
            x: 0,
            y: 0,
            width,
            height,
        }
    }

    pub(super) fn intersect(self, other: Scissor) -> Option<Scissor> {
        let (x, y) = (self.x.max(other.x), self.y.max(other.y));
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);
        (right > x && bottom > y).then(|| Scissor {
            x,
            y,
            width: right - x,
            height: bottom - y,
        })
    }

    pub(super) fn contains(self, other: Scissor) -> bool {
        self.x <= other.x
            && self.y <= other.y
            && self.x + self.width >= other.x + other.width
            && self.y + self.height >= other.y + other.height
    }

    pub(super) fn pixels(self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }

    pub(super) fn shifted(self, (ox, oy): (f32, f32), (w, h): (u32, u32)) -> Option<Scissor> {
        let (ox, oy) = (ox as i64, oy as i64);
        let (sx, sy) = (i64::from(w), i64::from(h));
        let x = (i64::from(self.x) - ox).clamp(0, sx) as u32;
        let y = (i64::from(self.y) - oy).clamp(0, sy) as u32;
        let right = (i64::from(self.x + self.width) - ox).clamp(0, sx) as u32;
        let bottom = (i64::from(self.y + self.height) - oy).clamp(0, sy) as u32;
        (right > x && bottom > y).then(|| Scissor {
            x,
            y,
            width: right - x,
            height: bottom - y,
        })
    }
}

pub(super) enum Redraw {
    Unchanged,
    Full,
    Partial(Vec<Scissor>),
}

impl Redraw {
    pub(super) fn pixels(&self, area: Area) -> u64 {
        match self {
            Redraw::Unchanged => 0,
            Redraw::Full => Scissor::full(area.size).pixels(),
            Redraw::Partial(clips) => clips.iter().copied().map(Scissor::pixels).sum(),
        }
    }

    pub(super) fn covers(&self, area: Area, region: &Rect) -> bool {
        match self {
            Redraw::Unchanged => false,
            Redraw::Full => true,
            Redraw::Partial(clips) => area
                .cover_scissor(region)
                .is_some_and(|need| clips.iter().any(|clip| clip.contains(need))),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Hash)]
pub(super) struct DamageKey {
    pub(super) size: (u32, u32),
    pub(super) scale: u32,
    pub(super) clear: [u32; 4],
}

pub(super) struct Damage {
    pub(super) key: DamageKey,
    pub(super) drawn: Vec<Drawn>,
}

impl Damage {
    pub(super) fn readers(&self) -> impl Iterator<Item = (usize, Reads)> + '_ {
        (self.drawn.iter().enumerate()).filter_map(|(index, drawn)| Some((index, drawn.reads?)))
    }

    pub(super) fn since(&self, previous: Option<&Damage>, area: Area) -> Redraw {
        let Some(previous) = previous.filter(|previous| previous.key == self.key) else {
            return Redraw::Full;
        };
        let before: Vec<_> = previous.readers().collect();
        let after: Vec<_> = self.readers().collect();
        if before.len() != after.len() {
            return Redraw::Full;
        }
        let Some(rects) = changed(&previous.drawn, &self.drawn) else {
            return Redraw::Full;
        };
        let clips: Vec<Scissor> = settle(rects, &before, &after, area.rect())
            .iter()
            .filter_map(|rect| area.cover_scissor(rect))
            .collect();
        if clips.is_empty() {
            Redraw::Unchanged
        } else if clips == [Scissor::full(area.size)] {
            Redraw::Full
        } else {
            Redraw::Partial(clips)
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Depth {
    Under,
    Was(usize),
    Is(usize),
}

impl Depth {
    fn behind(self, (was, is): (usize, usize)) -> bool {
        match self {
            Depth::Under => true,
            Depth::Was(index) => index < was,
            Depth::Is(index) => index < is,
        }
    }
}

fn changed(before: &[Drawn], after: &[Drawn]) -> Option<Vec<(Rect, Depth)>> {
    let print = |drawn: &Drawn| drawn.summary.fingerprint;
    let same = |(was, is): &(&Drawn, &Drawn)| print(was) == print(is);
    let start = before.iter().zip(after).take_while(same).count();
    let tails = before[start..]
        .iter()
        .rev()
        .zip(after[start..].iter().rev());
    let end = tails.take_while(same).count();
    let (was, is) = (
        &before[start..before.len() - end],
        &after[start..after.len() - end],
    );
    let mut rects = Vec::new();
    let mut unmatched = |from: &[Drawn], other: &[Drawn], depth: fn(usize) -> Depth| {
        let other: FxHashSet<u64> = other.iter().map(print).collect();
        let (kept, gone): (Vec<_>, Vec<_>) =
            (from.iter().enumerate()).partition(|(_, drawn)| other.contains(&print(drawn)));
        rects.extend(
            gone.iter()
                .map(|(index, drawn)| (drawn.summary.extent, depth(start + index))),
        );
        kept.into_iter()
            .map(|(_, drawn)| print(drawn))
            .collect::<Vec<_>>()
    };
    (unmatched(was, is, Depth::Was) == unmatched(is, was, Depth::Is)).then_some(rects)
}

fn settle(
    mut rects: Vec<(Rect, Depth)>,
    before: &[(usize, Reads)],
    after: &[(usize, Reads)],
    full: Rect,
) -> Vec<Rect> {
    for ((_, was), (_, reads)) in before.iter().zip(after) {
        if was.region != reads.region {
            rects.extend([(was.region, Depth::Under), (reads.region, Depth::Under)]);
        }
    }
    for ((was, _), (is, reads)) in before.iter().zip(after) {
        let (at, own) = ((*was, *is), Depth::Is(*is));
        let (mut seen, mut pieces) = (0, 0);
        while seen < rects.len() && pieces <= MAX_DAMAGE_RECTS {
            let (rect, depth) = rects[seen];
            seen += 1;
            if !depth.behind(at) || rect.intersect(&reads.region).is_empty() {
                continue;
            }
            let piece = if reads.reach.is_finite() {
                rect.inflate(reads.reach).intersect(&reads.region)
            } else {
                reads.region
            };
            let below = |depth: &Depth| depth.behind(at) || *depth == own;
            if !(rects.iter()).any(|(other, depth)| below(depth) && other.covers(&piece)) {
                pieces += 1;
                let piece = if pieces > MAX_DAMAGE_RECTS {
                    reads.region
                } else {
                    piece
                };
                rects.push((piece, own));
            }
        }
    }
    let mut merged: Vec<Rect> = Vec::new();
    for rect in rects.iter().map(|(rect, _)| rect.intersect(&full)) {
        if rect.is_empty() {
            continue;
        }
        let mut rect = rect;
        while let Some(index) = (merged.iter())
            .position(|other| !other.inflate(DAMAGE_SLACK).intersect(&rect).is_empty())
        {
            rect = rect.union(&merged.swap_remove(index));
        }
        merged.push(rect);
    }
    if merged.len() > MAX_DAMAGE_RECTS {
        let bounds = merged
            .iter()
            .copied()
            .reduce(|bounds, rect| bounds.union(&rect));
        merged = bounds.into_iter().collect();
    }
    merged
}
