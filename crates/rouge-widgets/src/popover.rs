use crate::Icon;
use crate::effects::{Stream, drained, poured};
use crate::kbd::kbd;
use crate::material::{Material, MaterialExt};
use crate::sheet::Presenter;
use crate::tokens::{CONTROL_HEIGHT_LARGE, ICON_BUTTON_SIZE, POP_SCALE, Pace, Radius, Space, UNIT};
use crate::typography::UiStyles;
use crate::util::by_touch;
use rouge_core::component;
use rouge_core::view;
use rouge_core::{
    Anchor, AnyView, BuildCx, Chord, Container, DelegateStyle, Div, IntoChord, IntoProp, Key,
    Placed, Placement, Point, PointerEvent, Pose, Prop, Rect, Size, Styled, View, anchor, div,
    dynamic, key_convention, occlusions, overlay, pct, px, scroll, show, text,
};
use rouge_core::{Ground, Ink, Path, access};
use rouge_reactive::{Signal, Task, effect, memo, on_cleanup, signal, sleep, spawn, untrack};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

const GAP: f32 = 4.0;

pub(crate) const POPPED: Pose = Pose::new().opacity(0.0).scale(POP_SCALE);
pub(crate) const FADED: Pose = Pose::new().opacity(0.0);

#[derive(Clone)]
enum Target {
    Anchor(Anchor),
    Rect(Rc<dyn Fn() -> Rect>),
}

#[derive(Clone)]
pub(crate) struct AnchoredOverlay {
    side: Placement,
    gap: f32,
    target: Target,
}

impl AnchoredOverlay {
    pub(crate) fn beside(anchor: Anchor) -> Self {
        AnchoredOverlay {
            side: Placement::default(),
            gap: GAP,
            target: Target::Anchor(anchor),
        }
    }

    pub(crate) fn near(rect: impl Fn() -> Rect + 'static) -> Self {
        AnchoredOverlay {
            side: Placement::default(),
            gap: GAP,
            target: Target::Rect(Rc::new(rect)),
        }
    }

    pub(crate) fn at(point: Signal<Point>) -> Self {
        let at = move || Rect {
            origin: point.get(),
            size: Size::ZERO,
        };
        AnchoredOverlay {
            gap: 0.0,
            ..AnchoredOverlay::near(at)
        }
    }

    pub(crate) fn side(mut self, side: Placement) -> Self {
        self.side = side;
        self
    }

    pub(crate) fn place(&self, panel: Div) -> Div {
        let (side, gap) = (self.side, self.gap);
        let host = Container::overlay_host();
        let window = host.size();
        let measured = anchor();
        let solve = move |target: Rect| {
            let local = untrack(|| host.localize(target));
            let shift = local.origin - target.origin;
            let avoid: Vec<Rect> = (occlusions().into_iter())
                .map(|page| page.translate(shift))
                .collect();
            let window = window.try_get().unwrap_or_default();
            let placed = side.solve(local, measured.size(), window, gap, &avoid);
            Placed {
                safe: placed.safe.shift(Point::ZERO - shift),
                ..placed
            }
        };
        let panel = panel.absolute().anchor(measured).left(0.0).top(0.0);
        let (placed, panel) = match self.target.clone() {
            Target::Anchor(leader) => {
                let placed = leader.fenced_memo(move |bounds| {
                    let placed = solve(bounds);
                    (placed, placed.safe)
                });
                (placed, panel.linked(leader, move || placed.get().link()))
            }
            Target::Rect(rect) => {
                let (target, leader) = (rect.clone(), rect);
                let placed = memo(move || solve(target()));
                let link = move || placed.get().link();
                (placed, panel.linked(move || leader(), link))
            }
        };
        let limit = memo(move || placed.get().max_size);
        panel
            .max_w(move || limit.get().width)
            .max_h(move || limit.get().height)
    }

    pub(crate) fn hover(
        self,
        open: impl Fn() -> bool + 'static,
        panel: impl Fn() -> Div + 'static,
    ) -> impl View {
        floating(open, POPPED, move || self.place(panel()))
    }

    fn target(&self) -> Rect {
        match &self.target {
            Target::Anchor(anchor) => anchor.bounds(),
            Target::Rect(rect) => rect(),
        }
    }

    pub(crate) fn popup(
        self,
        open: Signal<bool>,
        material: Material,
        backdrop: impl Fn(Div) -> Div + 'static,
        frame: impl Fn(Div) -> Div + 'static,
        content: impl Fn(Div) -> Div + 'static,
    ) -> impl View {
        let (backdrop, frame, content) = (Rc::new(backdrop), Rc::new(frame), Rc::new(content));
        dynamic(move || {
            let (backdrop, frame, content) = (backdrop.clone(), frame.clone(), content.clone());
            if Container::overlay_host().is_compact().get() {
                return Presenter::new(open)
                    .present(move || content(div()).into_any())
                    .into_any();
            }
            let (spot, left) = (anchor(), signal(None::<Rect>));
            let host = Container::overlay_host();
            effect(move || {
                if open.get() {
                    return;
                }
                let seen = untrack(|| spot.bounds());
                if seen.size.width > 0.0 {
                    left.set(Some(host.localize(seen)));
                }
            });
            let this = self.clone();
            let panel = move || {
                let target = this.clone();
                let source = move || {
                    let (origin, bounds) = untrack(|| (target.target(), spot.bounds()));
                    let from = origin.origin.x - bounds.origin.x;
                    (bounds.size.width > 0.0).then_some((from, from + origin.size.width.max(1.0)))
                };
                let rows = content(scroll()).flex_1().min_h(0.0);
                let surface = div().material(material);
                let panel = poured(Stream::SMALL, surface, source, rows).anchor(spot);
                let panel = this.place(frame(panel));
                dismissable(backdrop(div()), panel, move || open.set(false))
            };
            let water = dynamic(move || {
                left.get().map(|at| {
                    drained(Stream::SMALL, div().material(material), move || {
                        left.set(None);
                    })
                    .absolute()
                    .left(at.origin.x)
                    .top(at.origin.y)
                    .w(at.size.width)
                    .h(at.size.height)
                })
            });
            overlay(move || {
                view! {
                    <div absolute inset=0.0 pass_through>
                        <show when={move || open.get()} children=panel.clone()/>
                        {water}
                    </div>
                }
            })
            .into_any()
        })
    }
}

pub(crate) fn dismiss_layer(layer: Div, dismiss: impl Fn() + Clone + 'static) -> Div {
    let escape = dismiss.clone();
    layer
        .absolute()
        .inset(0.0)
        .on_pointer_down(move |_| dismiss())
        .on_key_down(move |event| {
            if event.key == Key::Escape {
                escape();
                event.stop_propagation();
            }
        })
}

pub(crate) fn dismissable(layer: Div, panel: Div, dismiss: impl Fn() + Clone + 'static) -> Div {
    dismiss_layer(layer, dismiss).child(panel.on_pointer_down(PointerEvent::stop_propagation))
}

pub(crate) fn floating(
    open: impl Fn() -> bool + 'static,
    hidden: Pose,
    panel: impl Fn() -> Div + 'static,
) -> impl View {
    overlay(move || {
        view! {
            <show when=open children=panel enter=(hidden, Pace::Enter) exit=(hidden, Pace::Exit)/>
        }
    })
}

fn anchored(target: impl View) -> (Div, Anchor) {
    let spot = anchor();
    (div().anchor(spot).child(target), spot)
}

const DISPLAY: &str = "M21 4H14M10 4H3M21 12H12M8 12H3M21 20H16M12 20H3M14 2V6M8 10V14M16 18V22";

pub fn display_options<T: View>(
    test_id: &'static str,
    content: impl Fn(Signal<bool>) -> T + 'static,
) -> impl View {
    let open = signal(false);
    let trigger = Icon::new(Path::svg(DISPLAY), Ink::Secondary);
    let compact = Container::overlay_host().is_compact();
    let mut options = popover(open, trigger, move || {
        let width = move || {
            if compact.get() {
                pct(100.0)
            } else {
                px(56.0 * UNIT)
            }
        };
        view! { <div flex col p=Space::X1 w=width>{content(open)}</div> }
    })
    .placement(Placement::Below)
    .access_label("Display options")
    .test_id(test_id);
    options.root = options
        .root
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(by_touch(CONTROL_HEIGHT_LARGE, ICON_BUTTON_SIZE))
        .rounded(Radius::Inner)
        .focusable()
        .role(access::Role::Button)
        .hover(|s| s.bg(Ground::SurfaceHover))
        .focus_visible(|s| s.bg(Ground::SurfaceHover))
        .when(move || open.get(), |s| s.bg(Ground::AccentTint));
    tooltip(options, "Display options")
}

pub struct Popover {
    root: Div,
    open: Signal<bool>,
    anchor: Anchor,
    content: Box<dyn Fn() -> AnyView>,
    placement: Placement,
    material: Material,
}

#[component]
pub fn popover<T: View, U: View>(
    open: Signal<bool>,
    trigger: T,
    children: impl Fn() -> U + 'static,
) -> Popover {
    let (root, anchor) = anchored(trigger);
    Popover {
        root: root.on_activate(move || open.toggle()),
        open,
        anchor,
        content: Box::new(move || children().into_any()),
        placement: Placement::default(),
        material: Material::default(),
    }
}

impl Popover {
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn material(mut self, material: Material) -> Self {
        self.material = material;
        self
    }
}

impl DelegateStyle for Popover {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.root
    }
}

impl View for Popover {
    fn build(self, cx: &mut BuildCx<'_>) {
        let (anchor, placement, content, material) =
            (self.anchor, self.placement, self.content, self.material);
        let body = move |panel: Div| panel.focus_scope().autofocus().child(content());
        let frame = |body: Div| body;
        let open = self.open;
        let overlay = AnchoredOverlay::beside(anchor).side(placement);
        self.root
            .expanded(move || open.get())
            .child(overlay.popup(open, material, |layer| layer, frame, body))
            .build(cx);
    }
}

pub struct Tooltip {
    root: Div,
    label: Prop<String>,
    shortcut: Option<Chord>,
    content: Option<Rc<dyn Fn() -> AnyView>>,
    delay: Duration,
    anchor: Anchor,
}

#[component]
pub fn tooltip<T>(children: impl View, label: impl IntoProp<String, T>) -> Tooltip {
    children.tooltip(label)
}

pub trait Hint: View + Sized {
    fn tooltip<T>(self, label: impl IntoProp<String, T>) -> Tooltip {
        let (root, anchor) = anchored(self);
        Tooltip {
            root,
            label: label.into_prop(),
            shortcut: None,
            content: None,
            delay: Duration::from_millis(500),
            anchor,
        }
    }

    fn hint(self, label: Option<impl Into<String>>) -> AnyView {
        match label {
            Some(label) => self.tooltip(label.into()).into_any(),
            None => self.into_any(),
        }
    }
}

impl<T: View> Hint for T {}

impl Tooltip {
    #[track_caller]
    pub fn shortcut(mut self, chord: impl IntoChord) -> Self {
        self.shortcut = Some(chord.into_chord());
        self
    }

    pub fn content<T: View>(mut self, content: impl Fn() -> T + 'static) -> Self {
        self.content = Some(Rc::new(move || content().into_any()));
        self
    }

    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }
}

impl DelegateStyle for Tooltip {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.root
    }
}

impl View for Tooltip {
    fn build(self, cx: &mut BuildCx<'_>) {
        let (label, delay, anchor) = (self.label, self.delay, self.anchor);
        let (shortcut, content) = (self.shortcut, self.content);
        let open = signal(false);
        let pending = Rc::new(Cell::new(None::<Task>));
        on_cleanup({
            let pending = pending.clone();
            move || {
                if let Some(task) = pending.take() {
                    task.cancel();
                }
            }
        });
        let bubble = AnchoredOverlay::beside(anchor).hover(
            move || open.get(),
            move || {
                let keys = shortcut
                    .as_ref()
                    .map(|chord| view! { <kbd>{chord.display(key_convention())}</kbd> });
                let body = match content.as_ref() {
                    Some(content) => content(),
                    None => view! {
                        <text label color=Ink::Text no_wrap>{label.clone()}</text>
                    }
                    .into_any(),
                };
                view! {
                    <div pass_through flex items_center gap=Space::X2 px=Space::X2 py=Space::X1
                         material=Material::SeaGlass rounded=Radius::Control overflow_hidden>
                        {body}
                        {keys}
                    </div>
                }
            },
        );
        self.root
            .on_hover(move |inside| {
                if let Some(task) = pending.take() {
                    task.cancel();
                }
                if inside {
                    pending.set(Some(spawn(async move {
                        sleep(delay).await;
                        open.set(true);
                    })));
                } else {
                    open.set(false);
                }
            })
            .child(bubble)
            .build(cx);
    }
}

pub struct HoverCard {
    open: Box<dyn Fn() -> bool>,
    anchor: Prop<Rect>,
    content: Rc<dyn Fn() -> AnyView>,
    placement: Placement,
    material: Material,
}

#[component]
pub fn hover_card<T: View, U>(
    open: impl Fn() -> bool + 'static,
    anchor: impl IntoProp<Rect, U>,
    children: impl Fn() -> T + 'static,
) -> HoverCard {
    HoverCard {
        open: Box::new(open),
        anchor: anchor.into_prop(),
        content: Rc::new(move || children().into_any()),
        placement: Placement::default(),
        material: Material::default(),
    }
}

impl HoverCard {
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn material(mut self, material: Material) -> Self {
        self.material = material;
        self
    }
}

impl View for HoverCard {
    fn build(self, cx: &mut BuildCx<'_>) {
        let HoverCard {
            open,
            anchor,
            content,
            placement,
            material,
        } = self;
        let overlay = AnchoredOverlay::near(move || anchor.get()).side(placement);
        let panel = move || {
            scroll()
                .material(material)
                .on_pointer_down(PointerEvent::stop_propagation)
                .child(content())
        };
        overlay.hover(open, panel).build(cx);
    }
}
