mod chrome;
mod layout;
mod stage;

use crate::Side;
pub use layout::{Axis, Branch, DividerFrame, Frames, Layout, LayoutError, PaneFrame};
use rouge_core::{AnyView, Container, FocusHandle, Ink, LayoutTransition, View, focus_handle};
use rouge_reactive::{
    KeyedList, Memo, ReadSignal, Scope, Signal, Stored, batch, keyed_list, memo, signal, stored,
    untrack, watch,
};
use serde::{Deserialize, Serialize};
use stage::{Stage, workspace};
use std::cell::Cell;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TileId(u64);

impl Display for TileId {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "tile {}", self.0)
    }
}

impl TileId {
    pub fn number(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct TileCaption {
    pub label: String,
    pub status: Option<(String, Ink)>,
    pub badge: usize,
    pub unread: bool,
}

pub trait TileContent: 'static {
    fn caption(&self) -> TileCaption;
    fn view(&self, visible: ReadSignal<bool>) -> impl View;
    fn loading(&self) -> bool {
        false
    }
    fn focus(&self) -> bool {
        false
    }
    fn closed(&self) {}
}

struct Local<T> {
    label: String,
    build: T,
}
impl<T: Fn() -> U + 'static, U: View> TileContent for Local<T> {
    fn caption(&self) -> TileCaption {
        TileCaption {
            label: self.label.clone(),
            ..TileCaption::default()
        }
    }
    fn view(&self, _: ReadSignal<bool>) -> impl View {
        (self.build)()
    }
}

struct Tile {
    id: TileId,
    scope: Scope,
    caption: Memo<TileCaption>,
    focus: FocusHandle,
    build: Box<dyn Fn(ReadSignal<bool>) -> AnyView>,
    loading: Box<dyn Fn() -> bool>,
    on_focus: Box<dyn Fn() -> bool>,
    closed: Box<dyn Fn()>,
}
impl Tile {
    fn new(id: TileId, scope: Scope, content: impl TileContent) -> Rc<Self> {
        let content = Rc::new(content);
        let (label, view, loading, focus) = (
            content.clone(),
            content.clone(),
            content.clone(),
            content.clone(),
        );
        scope.run(|| {
            Rc::new(Self {
                id,
                scope,
                caption: memo(move || label.caption()),
                focus: focus_handle(),
                build: Box::new(move |visible| view.view(visible).into_any()),
                loading: Box::new(move || loading.loading()),
                on_focus: Box::new(move || focus.focus()),
                closed: Box::new(move || content.closed()),
            })
        })
    }
    fn close(&self) {
        (self.closed)();
        self.scope.dispose();
    }
}

struct Shared {
    scope: Scope,
    tiles: KeyedList<TileId, Rc<Tile>>,
    next: Cell<u64>,
    layout: Signal<Layout>,
    navigation: Navigation,
    area: Signal<Option<Container>>,
    transition: Signal<Option<LayoutTransition>>,
    stage: Memo<Stage>,
}

#[derive(Clone, Copy)]
pub struct Tiles {
    shared: Stored<Rc<Shared>>,
}

impl Default for Tiles {
    fn default() -> Self {
        Tiles::new()
    }
}

impl Tiles {
    pub fn new() -> Self {
        let scope = Scope::new();
        let shared = scope.run(|| {
            let layout = signal(Layout::Empty);
            let area = signal(None::<Container>);
            let navigation = Navigation::new(layout, area);
            let stage = memo(move || {
                let Some(area) = area.get() else {
                    return Stage::Empty;
                };
                let size = area.size().get();
                let top = area.safe_area().get().top;
                layout.with(|layout| {
                    if navigation.compact.get() {
                        navigation
                            .trail
                            .with(|trail| Stage::paged(layout, trail, size, top))
                    } else {
                        Stage::tiled(layout, navigation.zoomed.get(), size)
                    }
                })
            });
            Rc::new(Shared {
                scope,
                tiles: keyed_list(|tile: &Rc<Tile>| tile.id),
                next: Cell::new(1),
                layout,
                navigation,
                area,
                transition: signal(None),
                stage,
            })
        });
        Tiles {
            shared: scope.run(|| stored(shared)),
        }
    }

    fn shared(&self) -> Result<Rc<Shared>, LayoutError> {
        self.shared.try_with(Rc::clone).ok_or(LayoutError::Closed)
    }

    fn tile(&self, tile: TileId) -> Option<Rc<Tile>> {
        self.known(tile).ok()
    }

    fn known(&self, tile: TileId) -> Result<Rc<Tile>, LayoutError> {
        let shared = self.shared()?;
        let found = untrack(|| shared.tiles.with(&tile, Rc::clone));
        found.ok_or(LayoutError::Unknown(tile))
    }

    pub fn view(&self) -> impl View + use<> {
        workspace(*self)
    }

    pub fn open<T: View>(
        &self,
        label: impl Into<String>,
        build: impl Fn() -> T + 'static,
    ) -> Result<TileId, LayoutError> {
        self.open_with(|_| Local {
            label: label.into(),
            build,
        })
    }
    pub fn open_with<T: TileContent>(
        &self,
        make: impl FnOnce(TileId) -> T,
    ) -> Result<TileId, LayoutError> {
        let shared = self.shared()?;
        let id = TileId(shared.next.get());
        let beside = shared.navigation.active.get_untracked();
        let layout = shared
            .layout
            .with_untracked(|layout| layout.with_tab(id, beside))?;
        shared
            .next
            .set(id.0.checked_add(1).ok_or(LayoutError::Exhausted)?);
        batch(|| {
            let scope = shared.scope.child();
            let content = scope.run(|| make(id));
            shared.tiles.push(Tile::new(id, scope, content));
            shared.layout.set(layout);
            shared.navigation.reveal(id, shared.layout);
        });
        Ok(id)
    }

    pub fn close(&self, tile: TileId) -> Result<(), LayoutError> {
        let (shared, closing) = (self.shared()?, self.known(tile)?);
        let (next, neighbour) = shared
            .layout
            .with_untracked(|layout| layout.removing(tile))?;
        batch(|| {
            shared.tiles.remove(&tile);
            shared.navigation.closed(tile, neighbour, &next);
            shared.layout.set(next);
        });
        closing.close();
        Ok(())
    }

    fn edit(
        &self,
        change: impl FnOnce(&Layout) -> Result<Layout, LayoutError>,
    ) -> Result<(), LayoutError> {
        let shared = self.shared()?;
        let next = shared.layout.with_untracked(change)?;
        shared.layout.set_if_changed(next);
        Ok(())
    }

    pub fn split(&self, anchor: TileId, tile: TileId, side: Side) -> Result<(), LayoutError> {
        self.known(tile)?;
        self.edit(|layout| layout.with_split(anchor, tile, side))
    }

    pub fn stack(&self, anchor: TileId, tile: TileId) -> Result<(), LayoutError> {
        self.known(tile)?;
        self.edit(|layout| layout.with_tab(tile, Some(anchor)))
    }

    pub fn resize(&self, split: &[Branch], ratio: f32) -> Result<(), LayoutError> {
        self.edit(|layout| layout.with_ratio(split, ratio))
    }

    pub fn arrange(&self, mut layout: Layout) -> Result<(), LayoutError> {
        let shared = self.shared()?;
        let placed = layout.validate()?;
        for tile in &placed {
            self.known(*tile)?;
        }
        let open = shared.tiles.keys().get_untracked();
        if let Some(unplaced) = open.iter().find(|tile| !placed.contains(tile)) {
            return Err(LayoutError::Unplaced(*unplaced));
        }
        shared.layout.set_if_changed(layout);
        Ok(())
    }

    pub fn select(&self, tile: TileId) -> Result<(), LayoutError> {
        let shared = self.shared()?;
        batch(|| {
            self.edit(|layout| layout.selecting(tile))?;
            shared.navigation.reveal(tile, shared.layout);
            Ok(())
        })
    }

    pub fn focus(&self, tile: TileId) -> Result<(), LayoutError> {
        batch(|| {
            self.select(tile)?;
            self.shared()?.navigation.wants_focus.set(Some(tile));
            Ok(())
        })
    }

    pub fn zoom(&self, tile: TileId) -> Result<(), LayoutError> {
        batch(|| {
            self.focus(tile)?;
            self.shared()?.navigation.zoomed.set(Some(tile));
            Ok(())
        })
    }

    pub fn unzoom(&self) {
        if let Ok(shared) = self.shared() {
            shared.navigation.zoomed.set_if_changed(None);
        }
    }

    pub fn back(&self) -> bool {
        self.shared()
            .is_ok_and(|shared| shared.navigation.back(*self))
    }

    fn touch(&self, tile: TileId) {
        if let Ok(shared) = self.shared() {
            shared.navigation.active.set_if_changed(Some(tile));
            shared.navigation.wants_focus.set_if_changed(None);
        }
    }

    pub fn set_transition(&self, transition: Option<LayoutTransition>) {
        if let Ok(shared) = self.shared() {
            shared.transition.set(transition);
        }
    }

    pub fn layout(&self) -> Layout {
        let shared = self.shared();
        shared.map_or(Layout::Empty, |shared| shared.layout.get())
    }

    pub fn tiles(&self) -> Vec<TileId> {
        let shared = self.shared();
        shared.map_or_else(|_| Vec::new(), |shared| shared.tiles.keys().get())
    }

    pub fn active(&self) -> Option<TileId> {
        self.shared().ok()?.navigation.active.get()
    }

    pub fn zoomed(&self) -> Option<TileId> {
        self.shared().ok()?.navigation.zoomed.get()
    }

    pub fn visible(&self, tile: TileId) -> ReadSignal<bool> {
        let stage = self.shared().ok().map(|shared| shared.stage);
        memo(move || stage.is_some_and(|stage| stage.with(|stage| stage.shows(tile)))).read_only()
    }

    pub fn label(&self, tile: TileId) -> Result<String, LayoutError> {
        Ok(self
            .known(tile)?
            .caption
            .with(|caption| caption.label.clone()))
    }

    pub fn restore<T: TileContent>(
        &self,
        mut layout: Layout,
        mut make: impl FnMut(TileId, TileId) -> T,
    ) -> Result<(), LayoutError> {
        let shared = self.shared()?;
        let ids = layout.validate()?;
        let offset = shared.next.get();
        let highest = ids.iter().map(|id| id.0).max().unwrap_or(0);
        let next = highest
            .checked_add(offset)
            .and_then(|v| v.checked_add(1))
            .ok_or(LayoutError::Exhausted)?;
        let mut previous = layout.tiles();
        previous.sort_unstable();
        layout.renumber(offset);
        batch(|| {
            for id in shared.tiles.keys().get_untracked() {
                if let Some(tile) = shared.tiles.remove(&id) {
                    tile.close();
                }
            }
            shared.next.set(next);
            for old in previous {
                let id = TileId(old.0 + offset);
                let scope = shared.scope.child();
                let content = scope.run(|| make(old, id));
                shared.tiles.push(Tile::new(id, scope, content));
            }
            shared.navigation.reset(layout.first_selected());
            shared.layout.set(layout);
        });
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Navigation {
    active: Signal<Option<TileId>>,
    zoomed: Signal<Option<TileId>>,
    trail: Signal<Vec<TileId>>,
    wants_focus: Signal<Option<TileId>>,
    compact: Memo<bool>,
}

impl Navigation {
    fn new(layout: Signal<Layout>, area: Signal<Option<Container>>) -> Self {
        let (active, trail) = (signal(None), signal(Vec::new()));
        let compact = memo(move || area.get().is_some_and(|area| area.is_compact().get()));
        watch(
            move || compact.get(),
            move |compact, _| {
                let shown = active
                    .get_untracked()
                    .or_else(|| layout.with_untracked(Layout::first_selected));
                trail.set(shown.filter(|_| *compact).into_iter().collect());
            },
        );
        Self {
            active,
            trail,
            compact,
            zoomed: signal(None),
            wants_focus: signal(None),
        }
    }

    fn back(self, view: Tiles) -> bool {
        if !self.compact.get_untracked() || self.trail.with_untracked(Vec::is_empty) {
            return false;
        }
        batch(|| {
            self.trail.update(|trail| {
                trail.pop();
            });
            if let Some(under) = self.trail.with_untracked(|trail| trail.last().copied()) {
                let _ = view.focus(under);
            }
        });
        true
    }

    fn reset(self, first: Option<TileId>) {
        self.zoomed.set(None);
        self.wants_focus.set(None);
        self.active.set(first);
        self.trail.set(
            first
                .filter(|_| self.compact.get_untracked())
                .into_iter()
                .collect(),
        );
    }

    fn closed(self, tile: TileId, neighbour: Option<TileId>, next: &Layout) {
        self.trail
            .update(|trail| trail.retain(|held| *held != tile));
        if self.zoomed.get_untracked() == Some(tile) {
            self.zoomed.set(neighbour);
        }
        if self.active.get_untracked() == Some(tile) {
            let active = neighbour.or_else(|| next.first_selected());
            self.active.set(active);
            self.wants_focus.set(active);
        }
    }

    fn reveal(&self, tile: TileId, layout: Signal<Layout>) {
        self.active.set_if_changed(Some(tile));
        if self.compact.get_untracked() {
            self.trail.update(|trail| {
                trail.retain(|held| *held != tile);
                trail.push(tile);
            });
        }
        let covered = self.zoomed.get_untracked().is_some_and(|zoomed| {
            layout.with_untracked(|layout| {
                let pane = layout.pane_of(zoomed);
                pane.is_none_or(|pane| pane.pane_of(tile).is_none())
            })
        });
        if covered {
            self.zoomed.set(None);
        }
    }
}
