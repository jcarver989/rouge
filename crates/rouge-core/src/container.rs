use crate::anchor::Anchor;
use crate::tree::ElementId;
use rouge_reactive::{
    Memo, ReadSignal, Stored, expect_context, memo, provide_context, stored, untrack,
};
use rouge_render::{Edges, Rect, Size};
use std::cell::Cell;

pub const COMPACT_WIDTH: f32 = 600.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputKind {
    #[default]
    Pointer,
    Touch,
}

impl InputKind {
    pub fn is_touch(self) -> bool {
        self == InputKind::Touch
    }

    pub fn provide(input: ReadSignal<InputKind>) {
        provide_context(Input(input));
    }
}

#[derive(Clone, Copy)]
struct Input(ReadSignal<InputKind>);

pub fn input() -> ReadSignal<InputKind> {
    expect_context::<Input>().0
}

#[derive(Clone, Copy)]
struct Window {
    size: ReadSignal<Size>,
    safe_area: ReadSignal<Edges>,
    keyboard_inset: ReadSignal<f32>,
}

#[derive(Clone, Copy)]
pub struct Container {
    window: Window,
    anchor: Option<(Anchor, Stored<Cell<Rect>>)>,
    compact_below: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct Host {
    pub(crate) container: Container,
    pub(crate) element: Option<ElementId>,
}

impl Container {
    pub(crate) fn window(
        size: ReadSignal<Size>,
        safe_area: ReadSignal<Edges>,
        keyboard_inset: ReadSignal<f32>,
    ) {
        let window = Container {
            window: Window {
                size,
                safe_area,
                keyboard_inset,
            },
            anchor: None,
            compact_below: COMPACT_WIDTH,
        };
        window.provide();
        window.host(None);
    }

    pub(crate) fn nested(anchor: Anchor, compact_below: f32) -> Container {
        let parent = Container::current();
        let last = stored(Cell::new(untrack(|| parent.bounds(true))));
        Container {
            window: parent.window,
            anchor: Some((anchor, last)),
            compact_below,
        }
    }

    pub(crate) fn provide(self) {
        provide_context(self);
    }

    pub(crate) fn host(self, element: Option<ElementId>) {
        provide_context(Host {
            container: self,
            element,
        });
    }

    pub fn current() -> Container {
        expect_context::<Container>()
    }

    pub fn overlay_host() -> Container {
        expect_context::<Host>().container
    }

    pub fn localize(self, rect: Rect) -> Rect {
        Rect {
            origin: rect.origin - self.bounds(true).origin,
            size: rect.size,
        }
    }

    pub fn size(self) -> Memo<Size> {
        memo(move || self.bounds(false).size)
    }

    pub fn is_compact(self) -> Memo<bool> {
        memo(move || self.bounds(false).size.width < self.compact_below)
    }

    pub fn safe_area(self) -> Memo<Edges> {
        memo(move || {
            let (insets, gaps) = (self.window.safe_area.get(), self.gaps());
            Edges {
                top: (insets.top - gaps.top).max(0.0),
                right: (insets.right - gaps.right).max(0.0),
                bottom: (insets.bottom - gaps.bottom).max(0.0),
                left: (insets.left - gaps.left).max(0.0),
            }
        })
    }

    pub fn keyboard_inset(self) -> Memo<f32> {
        memo(move || (self.window.keyboard_inset.get() - self.gaps().bottom).max(0.0))
    }

    fn bounds(self, placed: bool) -> Rect {
        let Some((anchor, last)) = self.anchor else {
            let size = self.window.size.get();
            return Rect::new(0.0, 0.0, size.width, size.height);
        };
        let (previous, size) = (last.with(Cell::get), anchor.size());
        if size.width <= 0.0 || size.height <= 0.0 {
            return previous;
        }
        let origin = if placed {
            anchor.bounds().origin
        } else {
            previous.origin
        };
        last.with(|last| last.set(Rect { origin, size }));
        Rect { origin, size }
    }

    fn gaps(self) -> Edges {
        let (inner, outer) = (self.bounds(true), self.window.size.get());
        Edges {
            top: inner.origin.y,
            right: outer.width - inner.max().x,
            bottom: outer.height - inner.max().y,
            left: inner.origin.x,
        }
    }
}

pub fn container_size() -> Memo<Size> {
    Container::current().size()
}

pub fn is_compact() -> Memo<bool> {
    Container::current().is_compact()
}

pub fn safe_area() -> Memo<Edges> {
    Container::current().safe_area()
}

pub fn keyboard_inset() -> Memo<f32> {
    Container::current().keyboard_inset()
}
