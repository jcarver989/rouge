use super::{Area, Drawn, Reads, Redraw, Scissor};
use crate::Rect;
use rustc_hash::{FxBuildHasher, FxHashMap};

const MAX_DAMAGE_RECTS: usize = 6;
pub(super) const DIRECT_DAMAGE: f64 = 0.7;
const DAMAGE_SLACK: f32 = 2.0;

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
        let Some(previous) = previous.filter(|previous| {
            previous.key == self.key && previous.readers().count() == self.readers().count()
        }) else {
            return Redraw::Full;
        };
        let Some(rects) = changed(&previous.drawn, &self.drawn) else {
            return Redraw::Full;
        };
        let before: Vec<_> = previous.readers().collect();
        let after: Vec<_> = self.readers().collect();
        let clips: Vec<Scissor> = settle(rects, &before, &after, area.rect())
            .iter()
            .filter_map(|rect| area.cover(rect))
            .map(|cover| {
                [
                    cover.origin.0 as u32,
                    cover.origin.1 as u32,
                    cover.size.0,
                    cover.size.1,
                ]
            })
            .collect();
        if clips.is_empty() {
            Redraw::Unchanged
        } else if clips == [[0, 0, area.size.0, area.size.1]] {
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
    let same = |(was, is): &(&Drawn, &Drawn)| was.fingerprint == is.fingerprint;
    let start = before.iter().zip(after).take_while(same).count();
    let (rest_before, rest_after) = (&before[start..], &after[start..]);
    let end = (rest_before.iter().rev())
        .zip(rest_after.iter().rev())
        .take_while(same)
        .count();
    let (mut was, mut is) = (
        counts(&rest_before[..rest_before.len() - end]),
        counts(&rest_after[..rest_after.len() - end]),
    );
    let tail = &rest_before[rest_before.len() - end..];
    let (start, end) = if tail
        .iter()
        .all(|drawn| was.get(&drawn.fingerprint) == is.get(&drawn.fingerprint))
    {
        (start, end)
    } else {
        (was, is) = (counts(before), counts(after));
        (0, 0)
    };
    let mut rects = Vec::new();
    let kept_before = unmatched(
        &before[start..before.len() - end],
        is,
        start,
        Depth::Was,
        &mut rects,
    );
    let kept_after = unmatched(
        &after[start..after.len() - end],
        was,
        start,
        Depth::Is,
        &mut rects,
    );
    (kept_before == kept_after).then_some(rects)
}

fn counts(drawn: &[Drawn]) -> FxHashMap<u64, usize> {
    let mut counts = FxHashMap::with_capacity_and_hasher(drawn.len(), FxBuildHasher);
    for drawn in drawn {
        *counts.entry(drawn.fingerprint).or_default() += 1;
    }
    counts
}

fn unmatched(
    from: &[Drawn],
    mut counts: FxHashMap<u64, usize>,
    start: usize,
    depth: fn(usize) -> Depth,
    rects: &mut Vec<(Rect, Depth)>,
) -> Vec<u64> {
    let mut kept = Vec::new();
    for (index, drawn) in from.iter().enumerate() {
        match counts.get_mut(&drawn.fingerprint) {
            Some(count) if *count > 0 => {
                *count -= 1;
                kept.push(drawn.fingerprint);
            }
            _ => rects.push((drawn.extent, depth(start + index))),
        }
    }
    kept
}

fn settle(
    mut rects: Vec<(Rect, Depth)>,
    before: &[(usize, Reads)],
    after: &[(usize, Reads)],
    full: Rect,
) -> Vec<Rect> {
    let readers: Vec<((usize, usize), Reads)> = (before.iter().zip(after))
        .map(|((was, _), (is, reads))| ((*was, *is), *reads))
        .collect();
    for ((_, was), (_, reads)) in before.iter().zip(after) {
        if was.region != reads.region {
            rects.extend([(was.region, Depth::Under), (reads.region, Depth::Under)]);
        }
    }
    let mut owners = vec![None; rects.len()];
    let mut seen = vec![0; readers.len()];
    let mut pieces = vec![0; readers.len()];
    let mut grew = true;
    while grew {
        grew = false;
        for (reader, (at, reads)) in readers.iter().enumerate() {
            while seen[reader] < rects.len() && pieces[reader] <= MAX_DAMAGE_RECTS {
                let ((rect, depth), owner) = (rects[seen[reader]], owners[seen[reader]]);
                seen[reader] += 1;
                if owner == Some(reader)
                    || !depth.behind(*at)
                    || rect.intersect(&reads.region).is_empty()
                {
                    continue;
                }
                let piece = if reads.reach.is_finite() {
                    rect.inflate(reads.reach).intersect(&reads.region)
                } else {
                    reads.region
                };
                let covered = (rects.iter())
                    .any(|(other, depth)| *depth == Depth::Under && other.union(&piece) == *other);
                if !covered {
                    pieces[reader] += 1;
                    let piece = if pieces[reader] > MAX_DAMAGE_RECTS {
                        reads.region
                    } else {
                        piece
                    };
                    rects.push((piece, Depth::Under));
                    owners.push(Some(reader));
                    grew = true;
                }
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
