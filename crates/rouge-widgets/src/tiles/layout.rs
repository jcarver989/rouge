use super::TileId;
use crate::Side;
use rouge_core::{Point, Rect, Size};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::mem::take;
use thiserror::Error;

const RATIOS: [f32; 2] = [0.05, 0.95];
const MIN_PANE: f32 = 120.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Branch {
    First,
    Second,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    #[default]
    Empty,
    Pane {
        tabs: Vec<TileId>,
        selected: TileId,
    },
    Split {
        axis: Axis,
        ratio: f32,
        first: Box<Layout>,
        second: Box<Layout>,
    },
}

#[derive(Clone, Debug, PartialEq, Error)]
pub enum LayoutError {
    #[error("{0} is not in the layout")]
    Unknown(TileId),
    #[error("{0} is placed more than once")]
    Duplicate(TileId),
    #[error("{0} is open but has no place")]
    Unplaced(TileId),
    #[error("{0} is selected in a pane that does not hold it")]
    BadSelection(TileId),
    #[error("a split ratio of {0} is not between 0.05 and 0.95")]
    BadRatio(f32),
    #[error("{0} cannot be placed against itself")]
    AgainstItself(TileId),
    #[error("there is no split there")]
    NoSplit,
    #[error("the tile container is closed")]
    Closed,
    #[error("tile identities exhausted")]
    Exhausted,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaneFrame {
    pub tabs: Vec<TileId>,
    pub selected: TileId,
    pub bounds: Rect,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DividerFrame {
    pub path: Vec<Branch>,
    pub axis: Axis,
    pub bounds: Rect,
    pub at: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frames {
    pub panes: Vec<PaneFrame>,
    pub dividers: Vec<DividerFrame>,
}

impl Layout {
    pub fn pane(tile: TileId) -> Layout {
        Layout::Pane {
            tabs: vec![tile],
            selected: tile,
        }
    }

    pub fn tiles(&self) -> Vec<TileId> {
        let mut tiles = Vec::new();
        self.collect_tiles(&mut tiles);
        tiles
    }

    fn collect_tiles(&self, tiles: &mut Vec<TileId>) {
        match self {
            Layout::Empty => {}
            Layout::Pane { tabs, .. } => tiles.extend_from_slice(tabs),
            Layout::Split { first, second, .. } => {
                first.collect_tiles(tiles);
                second.collect_tiles(tiles);
            }
        }
    }

    pub fn pane_of(&self, tile: TileId) -> Option<&Layout> {
        match self {
            Layout::Empty => None,
            Layout::Pane { tabs, .. } => tabs.contains(&tile).then_some(self),
            Layout::Split { first, second, .. } => {
                first.pane_of(tile).or_else(|| second.pane_of(tile))
            }
        }
    }

    pub fn first_selected(&self) -> Option<TileId> {
        match self {
            Layout::Empty => None,
            Layout::Pane { selected, .. } => Some(*selected),
            Layout::Split { first, second, .. } => {
                first.first_selected().or_else(|| second.first_selected())
            }
        }
    }

    pub fn normalized(mut self) -> Result<Layout, LayoutError> {
        self.validate()?;
        Ok(self)
    }

    pub(crate) fn validate(&mut self) -> Result<HashSet<TileId>, LayoutError> {
        let mut placed = HashSet::new();
        self.collapse();
        self.check(&mut placed)?;
        Ok(placed)
    }

    fn edit(
        &self,
        change: impl FnOnce(&mut Self) -> Result<(), LayoutError>,
    ) -> Result<Self, LayoutError> {
        let mut next = self.clone();
        change(&mut next)?;
        next.normalized()
    }

    fn relocate(
        &self,
        tile: TileId,
        beside: Option<TileId>,
        change: impl FnOnce(&mut Layout, TileId),
    ) -> Result<Self, LayoutError> {
        if beside == Some(tile) {
            return Err(LayoutError::AgainstItself(tile));
        }
        self.edit(|layout| {
            let _ = layout.take_out(tile);
            if let Some(anchor) = beside.or_else(|| layout.first_selected()) {
                change(layout.pane_mut(anchor)?, anchor);
            } else {
                *layout = Layout::pane(tile);
            }
            Ok(())
        })
    }

    pub fn with_tab(&self, tile: TileId, beside: Option<TileId>) -> Result<Self, LayoutError> {
        self.relocate(tile, beside, |pane, anchor| {
            if let Layout::Pane { tabs, selected } = pane {
                let at = tabs.iter().position(|tab| *tab == anchor);
                tabs.insert(at.map_or(tabs.len(), |at| at + 1), tile);
                *selected = tile;
            }
        })
    }

    pub fn with_split(
        &self,
        anchor: TileId,
        tile: TileId,
        side: Side,
    ) -> Result<Self, LayoutError> {
        self.relocate(tile, Some(anchor), |pane, _| {
            let (held, added) = (Box::new(take(pane)), Box::new(Layout::pane(tile)));
            let axis = match side {
                Side::Left | Side::Right => Axis::Horizontal,
                Side::Top | Side::Bottom => Axis::Vertical,
            };
            let (first, second) = match side {
                Side::Left | Side::Top => (added, held),
                Side::Right | Side::Bottom => (held, added),
            };
            *pane = Layout::Split {
                axis,
                ratio: 0.5,
                first,
                second,
            };
        })
    }

    pub fn without(&self, tile: TileId) -> Result<Layout, LayoutError> {
        Ok(self.removing(tile)?.0)
    }

    pub(crate) fn removing(&self, tile: TileId) -> Result<(Layout, Option<TileId>), LayoutError> {
        let mut next = self.clone();
        let neighbour = next.take_out(tile)?;
        Ok((next.normalized()?, neighbour))
    }

    pub fn selecting(&self, tile: TileId) -> Result<Layout, LayoutError> {
        let mut next = self.clone();
        if let Layout::Pane { selected, .. } = next.pane_mut(tile)? {
            *selected = tile;
        }
        Ok(next)
    }

    pub fn with_ratio(&self, path: &[Branch], to: f32) -> Result<Layout, LayoutError> {
        if !(RATIOS[0]..=RATIOS[1]).contains(&to) {
            return Err(LayoutError::BadRatio(to));
        }
        let mut next = self.clone();
        let mut at = &mut next;
        for branch in path {
            let Layout::Split { first, second, .. } = at else {
                return Err(LayoutError::NoSplit);
            };
            at = match branch {
                Branch::First => first,
                Branch::Second => second,
            };
        }
        let Layout::Split { ratio, .. } = at else {
            return Err(LayoutError::NoSplit);
        };
        *ratio = to;
        Ok(next)
    }

    pub fn solve(&self, area: Rect) -> Frames {
        let mut frames = Frames::default();
        self.place(area, &mut Vec::new(), &mut frames);
        frames
    }

    pub(crate) fn renumber(&mut self, offset: u64) {
        match self {
            Layout::Empty => {}
            Layout::Pane { tabs, selected } => {
                for tab in tabs {
                    tab.0 += offset;
                }
                selected.0 += offset;
            }
            Layout::Split { first, second, .. } => {
                first.renumber(offset);
                second.renumber(offset);
            }
        }
    }

    fn place(&self, area: Rect, path: &mut Vec<Branch>, frames: &mut Frames) {
        match self {
            Layout::Empty => {}
            Layout::Pane { tabs, selected } => frames.panes.push(PaneFrame {
                tabs: tabs.clone(),
                selected: *selected,
                bounds: area,
            }),
            Layout::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                let extent = axis.along(area.size);
                let wanted = (extent * ratio).round();
                let at = if extent >= 2.0 * MIN_PANE {
                    wanted.clamp(MIN_PANE, extent - MIN_PANE)
                } else {
                    wanted
                };
                frames.dividers.push(DividerFrame {
                    path: path.clone(),
                    axis: *axis,
                    bounds: area,
                    at,
                });
                let [before, after] = axis.cut(area, at);
                for (branch, layout, area) in [
                    (Branch::First, first, before),
                    (Branch::Second, second, after),
                ] {
                    path.push(branch);
                    layout.place(area, path, frames);
                    path.pop();
                }
            }
        }
    }

    fn pane_mut(&mut self, tile: TileId) -> Result<&mut Layout, LayoutError> {
        match self {
            Layout::Pane { tabs, .. } if tabs.contains(&tile) => Ok(self),
            Layout::Split { first, second, .. } => {
                first.pane_mut(tile).or_else(|_| second.pane_mut(tile))
            }
            _ => Err(LayoutError::Unknown(tile)),
        }
    }

    fn take_out(&mut self, tile: TileId) -> Result<Option<TileId>, LayoutError> {
        let pane = self.pane_mut(tile)?;
        let Layout::Pane { tabs, selected } = pane else {
            return Err(LayoutError::Unknown(tile));
        };
        let at = tabs
            .iter()
            .position(|tab| *tab == tile)
            .ok_or(LayoutError::Unknown(tile))?;
        tabs.remove(at);
        let Some(next) = tabs.get(at).or(tabs.last()) else {
            *pane = Layout::Empty;
            return Ok(None);
        };
        if *selected == tile {
            *selected = *next;
        }
        Ok(Some(*selected))
    }

    fn collapse(&mut self) {
        match self {
            Layout::Pane { tabs, .. } if tabs.is_empty() => *self = Layout::Empty,
            Layout::Split { first, second, .. } => {
                first.collapse();
                second.collapse();
                if **first == Layout::Empty {
                    *self = take(second);
                } else if **second == Layout::Empty {
                    *self = take(first);
                }
            }
            Layout::Empty | Layout::Pane { .. } => {}
        }
    }

    fn check(&self, seen: &mut HashSet<TileId>) -> Result<(), LayoutError> {
        match self {
            Layout::Empty => Ok(()),
            Layout::Pane { tabs, selected } => {
                if let Some(twice) = tabs.iter().find(|tab| !seen.insert(**tab)) {
                    return Err(LayoutError::Duplicate(*twice));
                }
                if !tabs.contains(selected) {
                    return Err(LayoutError::BadSelection(*selected));
                }
                Ok(())
            }
            Layout::Split {
                ratio,
                first,
                second,
                ..
            } => {
                if !(RATIOS[0]..=RATIOS[1]).contains(ratio) {
                    return Err(LayoutError::BadRatio(*ratio));
                }
                first.check(seen)?;
                second.check(seen)
            }
        }
    }
}

impl Axis {
    pub(crate) fn along(self, size: Size) -> f32 {
        match self {
            Axis::Horizontal => size.width,
            Axis::Vertical => size.height,
        }
    }

    fn cut(self, area: Rect, at: f32) -> [Rect; 2] {
        let (Point { x, y }, Size { width, height }) = (area.origin, area.size);
        match self {
            Axis::Horizontal => [
                Rect::new(x, y, at, height),
                Rect::new(x + at, y, width - at, height),
            ],
            Axis::Vertical => [
                Rect::new(x, y, width, at),
                Rect::new(x, y + at, width, height - at),
            ],
        }
    }
}

impl DividerFrame {
    pub(crate) fn ratio_at(&self, at: f32) -> f32 {
        let extent = self.axis.along(self.bounds.size).max(1.0);
        (at / extent).clamp(RATIOS[0], RATIOS[1])
    }
}
