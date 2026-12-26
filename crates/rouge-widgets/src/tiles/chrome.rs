use super::{Layout, PaneFrame, TileCaption as Caption, TileId, Tiles};
use crate::tokens::{BAR_HEIGHT, CONTROL_HEIGHT_LARGE, Radius, Space, UNREAD_DOT_SIZE};
use crate::{IconName, UiStyles, activate, count_badge, focus_ring, icon_button, unread_dot};
use rouge_core::access::Role;
use rouge_core::{
    Div, Edges, FocusPolicy, Ground, Ink, Key, Styled, div, each, show, switch, text,
};
use rouge_reactive::{Callback, Memo, ReadSignal, Selector, memo, selector};

#[derive(Clone, Copy)]
struct Title(Memo<Caption>);

impl Title {
    fn new(ui: Tiles, tile: TileId) -> Self {
        Self(
            ui.tile(tile)
                .map_or_else(|| memo(Caption::default), |tile| tile.caption),
        )
    }

    fn label(self) -> String {
        self.0.with(|caption| caption.label.clone())
    }

    fn spoken(self) -> String {
        self.0.with(|caption| {
            let mut label = caption.label.clone();
            if let Some((status, _)) = &caption.status {
                label.push_str(", ");
                label.push_str(status);
            }
            if caption.unread {
                label.push_str(", unread");
            }
            label
        })
    }

    fn view(self, tile: TileId) -> Div {
        let status = self
            .0
            .select(|caption| caption.status.as_ref().map(|(_, ink)| *ink));
        let ink = move || status.get().unwrap_or(Ink::Muted);
        let light = show(
            move || status.get().is_some(),
            move || {
                div()
                    .flex_none()
                    .size(UNREAD_DOT_SIZE)
                    .rounded(Radius::Full)
                    .bg(ink)
            },
        );
        let count = self.0.select(|caption| caption.badge);
        let badge = show(
            move || count.get() > 0,
            move || {
                div()
                    .flex_none()
                    .test_id(format!("tile-{}-badge", tile.0))
                    .child(count_badge(count))
            },
        );
        let dot = show(
            move || self.0.with(|caption| caption.unread),
            move || unread_dot().test_id(format!("tile-{}-unread", tile.0)),
        );
        div()
            .flex()
            .flex_1()
            .min_w(0.0)
            .items_center()
            .gap(Space::X2)
            .child(light)
            .child(text(move || self.label()).body().truncate())
            .child(badge)
            .child(dot)
    }
}

pub(crate) fn strip(ui: Tiles, pane: ReadSignal<(usize, PaneFrame)>) -> Div {
    let selected = selector(move || pane.with(|(_, pane)| pane.selected));
    let tabs = each(
        move || pane.with(|(_, pane)| pane.tabs.clone()),
        |tile| *tile,
        move |tile| tab(ui, tile.get_untracked(), selected, pane),
    );
    let split = memo(move || {
        ui.shared().is_ok_and(|shared| {
            shared
                .layout
                .with(|layout| matches!(layout, Layout::Split { .. }))
        })
    });
    let zoom = switch(
        move || split.get().then(|| ui.zoomed().is_some()),
        move |zoomed| {
            zoomed.map(|zoomed| {
                let (icon, label) = if zoomed {
                    (IconName::Minimize, "Restore panes")
                } else {
                    (IconName::Maximize, "Zoom pane")
                };
                icon_button(icon, label.to_owned()).on_click(move || {
                    if zoomed {
                        ui.unzoom();
                    } else {
                        let _ = ui.zoom(pane.with_untracked(|(_, pane)| pane.selected));
                    }
                })
            })
        },
    );
    div()
        .flex()
        .size_full()
        .items_center()
        .gap(Space::X1)
        .px(Space::X1)
        .overflow_hidden()
        .bg(Ground::Chrome)
        .border_b(1.0)
        .border_color(Ink::BorderSubtle)
        .child(
            div()
                .flex()
                .flex_1()
                .min_w(0.0)
                .gap(Space::X1)
                .role(Role::TabList)
                .child(tabs),
        )
        .child(zoom)
}

fn tab(
    ui: Tiles,
    tile: TileId,
    selected: Selector<TileId>,
    pane: ReadSignal<(usize, PaneFrame)>,
) -> Div {
    let caption = Title::new(ui, tile);
    let current = selected.is(tile);
    let active = memo(move || current.get() && ui.active() == Some(tile));
    let header = div()
        .test_id(format!("tile-{}-tab", tile.0))
        .role(Role::Tab)
        .access_label(move || caption.spoken())
        .is_selected(current)
        .flex()
        .flex_1()
        .min_w(0.0)
        .items_center()
        .h(BAR_HEIGHT - Space::X2.px())
        .px(Space::X2)
        .rounded(Radius::Control)
        .text_color(Ink::Muted)
        .selected(|style| style.text_color(Ink::Text).bg(Ground::SurfaceSelected))
        .when(move || active.get(), |style| style.bg(Ground::AccentTint))
        .on_key_down(move |event| {
            let step = match event.key {
                Key::ArrowLeft => -1,
                Key::ArrowRight => 1,
                _ => return,
            };
            if let Some(next) = pane.with_untracked(|(_, pane)| neighbour(&pane.tabs, tile, step)) {
                let _ = ui.focus(next);
            }
            event.stop_propagation();
        })
        .child(caption.view(tile));
    let focus = Callback::from(move || {
        let _ = ui.focus(tile);
    });
    let header = activate(focus_ring(header), focus, FocusPolicy::Tab);
    let close = move || format!("Close {}", caption.label());
    div()
        .flex()
        .flex_1()
        .min_w(0.0)
        .max_w(MAX_TAB)
        .items_center()
        .child(header)
        .child(
            icon_button(IconName::X, String::new())
                .access_label(close)
                .test_id(format!("tile-{}-close", tile.0))
                .on_click(move || {
                    let _ = ui.close(tile);
                }),
        )
}

fn neighbour(tabs: &[TileId], tile: TileId, step: isize) -> Option<TileId> {
    let at = tabs.iter().position(|tab| *tab == tile)?;
    let count = isize::try_from(tabs.len()).ok()?;
    let next = (isize::try_from(at).ok()? + step).rem_euclid(count);
    tabs.get(usize::try_from(next).ok()?).copied()
}

fn top_bar(insets: Memo<Edges>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(Space::X2)
        .h(move || BAR_HEIGHT + insets.get().top)
        .pt(move || insets.get().top)
        .px(Space::X2)
        .bg(Ground::Chrome)
        .border_b(1.0)
        .border_color(Ink::BorderSubtle)
}

pub(crate) fn page_bar(ui: Tiles, tile: TileId, insets: Memo<Edges>) -> Div {
    let back = icon_button(IconName::ChevronLeft, "Back".to_owned())
        .test_id("tile-back")
        .on_click(move || {
            ui.back();
        });
    top_bar(insets)
        .absolute()
        .left(0.0)
        .right(0.0)
        .top(0.0)
        .child(back)
        .child(Title::new(ui, tile).view(tile))
}

pub(crate) fn index(ui: Tiles, insets: Memo<Edges>) -> Div {
    let rows = each(
        move || {
            ui.shared()
                .map_or_else(|_| Vec::new(), |shared| shared.layout.with(Layout::tiles))
        },
        |tile| *tile,
        move |tile| {
            let tile = tile.get_untracked();
            let caption = Title::new(ui, tile);
            let row = div()
                .test_id(format!("tile-{}-row", tile.0))
                .role(Role::ListItem)
                .access_label(move || caption.spoken())
                .flex()
                .flex_none()
                .items_center()
                .min_h(CONTROL_HEIGHT_LARGE)
                .px(Space::X4)
                .border_b(1.0)
                .border_color(Ink::BorderSubtle)
                .child(caption.view(tile));
            let open = Callback::from(move || {
                let _ = ui.focus(tile);
            });
            activate(focus_ring(row), open, FocusPolicy::Tab)
        },
    );
    div()
        .test_id("tile-index")
        .absolute()
        .inset(0.0)
        .flex()
        .col()
        .bg(Ground::Canvas)
        .autofocus()
        .tab_index(-1)
        .child(top_bar(insets).child(text("Tiles").title()))
        .child(
            div()
                .flex()
                .col()
                .flex_1()
                .min_h(0.0)
                .role(Role::List)
                .child(rows),
        )
}

const MAX_TAB: f32 = 220.0;
