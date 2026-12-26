use super::chrome::{index, page_bar, strip};
use super::{Axis, Branch, DividerFrame, Frames, Layout, Shared, Tile, TileId, Tiles};
use crate::tokens::BAR_HEIGHT;
use rouge_core::access::Role;
use rouge_core::{
    BuildCx, Container, Cursor, Div, DragPhase, Ground, Ink, Key, LayoutTransition, PointerEvent,
    Rect, Size, Styled, Tween, View, anchor, div, each, on_back, safe_area, show, switch,
};
use rouge_reactive::{ReadSignal, effect, memo, on_cleanup, signal, spawn, untrack};
use std::rc::Rc;

const GRIP: f32 = 8.0;
const STEP: f32 = 24.0;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Stage {
    Empty,
    Tiled(Frames),
    Page(TileId, Rect),
    Index,
}

impl Stage {
    pub(crate) fn tiled(layout: &Layout, zoomed: Option<TileId>, size: Size) -> Self {
        if size.width <= 0.0 || size.height <= 0.0 {
            return Self::Empty;
        }
        let pane = zoomed
            .and_then(|tile| layout.pane_of(tile))
            .unwrap_or(layout);
        Self::Tiled(pane.solve(Rect::new(0.0, 0.0, size.width, size.height)))
    }

    pub(crate) fn paged(layout: &Layout, trail: &[TileId], size: Size, top: f32) -> Self {
        if size.width <= 0.0 || size.height <= 0.0 {
            return Self::Empty;
        }
        let bar = BAR_HEIGHT + top;
        match trail.last().filter(|tile| layout.pane_of(**tile).is_some()) {
            Some(tile) => Self::Page(
                *tile,
                Rect::new(0.0, bar, size.width, (size.height - bar).max(0.0)),
            ),
            None => Self::Index,
        }
    }

    pub(crate) fn shows(&self, tile: TileId) -> bool {
        self.bounds(tile).is_some()
    }

    fn bounds(&self, tile: TileId) -> Option<Rect> {
        match self {
            Self::Page(id, bounds) if *id == tile => Some(*bounds),
            Self::Tiled(frames) => {
                let mut bounds = frames
                    .panes
                    .iter()
                    .find(|pane| pane.selected == tile)?
                    .bounds;
                bounds.origin.y += BAR_HEIGHT;
                bounds.size.height = (bounds.size.height - BAR_HEIGHT).max(0.0);
                Some(bounds)
            }
            _ => None,
        }
    }
}

pub(crate) fn workspace(ui: Tiles) -> impl View {
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .bg(Ground::Canvas)
        .root_host()
        .contain()
        .child(Surface(ui))
}

struct Surface(Tiles);
impl View for Surface {
    fn build(self, cx: &mut BuildCx<'_>) {
        let ui = self.0;
        let Ok(shared) = ui.shared() else {
            return;
        };
        let area = shared.area;
        area.set(Some(Container::current()));
        on_cleanup(move || {
            let _ = area.try_set(None);
        });
        surface(ui, &shared).build(cx);
    }
}

fn surface(ui: Tiles, shared: &Rc<Shared>) -> Div {
    let stage = shared.stage;
    let insets = safe_area();
    on_back(move || ui.back());
    let resizing = signal(false);
    let hosts = {
        let shared = shared.clone();
        each(
            shared.tiles.keys(),
            |tile| *tile,
            move |tile| match ui.tile(tile.get_untracked()) {
                Some(tile) => host(ui, &shared, tile, resizing.read_only()).into_any(),
                None => div().into_any(),
            },
        )
    };
    let strips = each(
        move || {
            stage.with(|stage| match stage {
                Stage::Tiled(frames) => {
                    frames.panes.iter().cloned().enumerate().collect::<Vec<_>>()
                }
                _ => Vec::new(),
            })
        },
        |(index, _)| *index,
        move |pane| {
            let bounds = move || pane.with(|(_, pane)| pane.bounds);
            div()
                .absolute()
                .left(move || bounds().origin.x)
                .top(move || bounds().origin.y)
                .w(move || bounds().size.width)
                .h(BAR_HEIGHT)
                .child(strip(ui, pane))
        },
    );
    let dividers = each(
        move || {
            stage.with(|stage| match stage {
                Stage::Tiled(frames) => frames.dividers.clone(),
                _ => Vec::new(),
            })
        },
        |divider| (divider.path.clone(), divider.axis),
        move |frame| {
            grip(ui, frame, move |on| {
                resizing.set_if_changed(on);
            })
        },
    );
    let page = switch(
        move || {
            stage.with(|stage| {
                if let Stage::Page(id, _) = stage {
                    Some(*id)
                } else {
                    None
                }
            })
        },
        move |page| page.map(|tile| page_bar(ui, tile, insets)),
    );
    let pages = show(
        move || stage.with(|stage| matches!(stage, Stage::Index)),
        move || index(ui, insets),
    );
    div()
        .absolute()
        .inset(0.0)
        .child(div().absolute().inset(0.0).child(hosts))
        .child(strips)
        .child(dividers)
        .child(page)
        .child(pages)
}

fn host(ui: Tiles, shared: &Rc<Shared>, tile: Rc<Tile>, resizing: ReadSignal<bool>) -> Div {
    let (id, stage, transition) = (tile.id, shared.stage, shared.transition);
    let bounds = memo(move || stage.with(|stage| stage.bounds(id)));
    let visible = memo(move || bounds.get().is_some());
    let kept = signal(bounds.get_untracked().unwrap_or(Rect::ZERO));
    effect(move || {
        if let Some(bounds) = bounds.get() {
            kept.set_if_changed(bounds);
        }
    });
    let mounted = signal(false);
    effect(move || {
        if visible.get() {
            mounted.set_if_changed(true);
        }
    });
    let glide = move || {
        let still = LayoutTransition::new(Tween::new(0.0));
        let wanted = transition.get().filter(|_| !resizing.get());
        wanted.unwrap_or(still)
    };
    let label = move || ui.label(id).unwrap_or_default();
    let focus = tile.focus;
    let place = anchor();
    let wants = shared.navigation.wants_focus;
    let shown = tile.clone();
    effect(move || {
        let loading = (shown.loading)();
        if wants.get() == Some(id) && visible.get() && place.layout().size.width > 0.0 {
            let tile = shown.clone();
            spawn(async move {
                if wants.get_untracked() != Some(id) || !visible.get_untracked() {
                    return;
                }
                if !(tile.on_focus)() {
                    tile.focus.focus();
                }
                if !loading {
                    wants.set(None);
                }
            });
        }
    });
    let body = show(
        move || mounted.get(),
        move || untrack(|| (tile.build)(visible.read_only())),
    );
    div()
        .test_id(format!("tile-{}", id.0))
        .role(Role::Group)
        .access_label(label)
        .absolute()
        .left(move || kept.get().origin.x)
        .top(move || kept.get().origin.y)
        .w(move || kept.get().size.width)
        .h(move || kept.get().size.height)
        .flex()
        .col()
        .overflow_hidden()
        .contain()
        .root_host()
        .anchor(place)
        .track_focus(focus)
        .tab_index(-1)
        .layout_transition(glide)
        .when(move || !visible.get(), Styled::hidden)
        .on_pointer_down(move |_| ui.touch(id))
        .on_key_down(move |_| ui.touch(id))
        .child(body)
}

fn grip(
    ui: Tiles,
    frame: ReadSignal<DividerFrame>,
    resizing: impl Fn(bool) + Copy + 'static,
) -> Div {
    let axis = frame.with_untracked(|frame| frame.axis);
    let sideways = move || frame.with(|frame| frame.axis) == Axis::Horizontal;
    let place = move || {
        frame.with(|frame| {
            let (origin, size) = (frame.bounds.origin, frame.bounds.size);
            let at = frame.at - GRIP / 2.0;
            match frame.axis {
                Axis::Horizontal => Rect::new(origin.x + at, origin.y, GRIP, size.height),
                Axis::Vertical => Rect::new(origin.x, origin.y + at, size.width, GRIP),
            }
        })
    };
    let (origin, engaged) = (signal(0.0), signal(false));
    let move_to = move |at: f32| {
        let (path, ratio) = frame.with_untracked(|frame| (frame.path.clone(), frame.ratio_at(at)));
        let _ = ui.resize(&path, ratio);
    };
    let name = frame.with_untracked(|frame| {
        let path = frame.path.iter().map(|branch| match branch {
            Branch::First => "-first",
            Branch::Second => "-second",
        });
        ["divider"].into_iter().chain(path).collect::<String>()
    });
    let cursor = match axis {
        Axis::Horizontal => Cursor::ResizeHorizontal,
        Axis::Vertical => Cursor::ResizeVertical,
    };
    let line = div()
        .absolute()
        .left(move || if sideways() { GRIP / 2.0 } else { 0.0 })
        .top(move || if sideways() { 0.0 } else { GRIP / 2.0 })
        .w(move || if sideways() { 1.0 } else { place().size.width })
        .h(move || if sideways() { place().size.height } else { 1.0 })
        .bg(move || {
            if engaged.get() {
                Ink::Accent
            } else {
                Ink::Border
            }
        });
    div()
        .test_id(name)
        .role(Role::Splitter)
        .access_label("Resize panes")
        .absolute()
        .left(move || place().origin.x)
        .top(move || place().origin.y)
        .w(move || place().size.width)
        .h(move || place().size.height)
        .cursor(cursor)
        .focusable()
        .on_focus(move |_| engaged.set(true))
        .on_blur(move |_| engaged.set(false))
        .on_pointer_down(PointerEvent::stop_propagation)
        .on_key_down(move |event| {
            let step = match event.key {
                Key::ArrowLeft | Key::ArrowUp => -STEP,
                Key::ArrowRight | Key::ArrowDown => STEP,
                _ => return,
            };
            move_to(frame.with_untracked(|frame| frame.at) + step);
            event.stop_propagation();
        })
        .on_drag(move |event| {
            match event.phase {
                DragPhase::Start => {
                    origin.set(frame.with_untracked(|frame| frame.at));
                    resizing(true);
                }
                DragPhase::Move => {}
                DragPhase::End | DragPhase::Cancel => resizing(false),
            }
            let by = match axis {
                Axis::Horizontal => event.translation.x,
                Axis::Vertical => event.translation.y,
            };
            move_to(origin.get_untracked() + by);
        })
        .child(line)
}
