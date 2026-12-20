mod document;

pub use document::{ARTBOARDS, BOARD, Kind, LAYERS, Layer, board, document, world};
use rouge::core::{decode_image, modifiers};
use rouge::prelude::*;
use rouge::widgets::{Icon, IconName};
use std::rc::Rc;

pub const RAIL: f32 = 48.0;
pub const HEADER: f32 = 56.0;
pub const PANEL: f32 = 296.0;
pub const STATUS: f32 = 40.0;
pub const ROW: f32 = 34.0;
pub const HOME: usize = 20;
pub const SUBJECT: usize = 5_027;
const MIN_ZOOM: f32 = 0.05;
const MAX_ZOOM: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub offset: Point,
    pub zoom: f32,
}

impl Camera {
    pub fn fitting(target: Rect, viewport: Size, zoom: f32) -> Camera {
        let center = target.center();
        Camera {
            offset: Point::new(
                viewport.width * 0.5 - center.x * zoom,
                viewport.height * 0.5 - center.y * zoom,
            ),
            zoom,
        }
    }

    pub fn to_screen(self, rect: Rect) -> Rect {
        rect.scale(self.zoom).translate(self.offset)
    }

    fn panned(self, by: Point) -> Camera {
        Camera {
            offset: self.offset + by,
            ..self
        }
    }

    fn zoomed(self, factor: f32, about: Point) -> Camera {
        let zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let anchor = about - self.offset;
        Camera {
            zoom,
            offset: about - Point::new(anchor.x / self.zoom * zoom, anchor.y / self.zoom * zoom),
        }
    }
}

pub fn viewport(window: Size, focused: bool) -> Rect {
    let panel = if focused { 0.0 } else { PANEL };
    Rect::new(
        RAIL,
        HEADER,
        window.width - RAIL - panel,
        window.height - HEADER - STATUS,
    )
}

pub fn home(window: Size) -> Camera {
    Camera::fitting(board(HOME), viewport(window, false).size, 1.0)
}

pub fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[derive(Clone, Copy)]
struct Lens {
    camera: Signal<Camera>,
    x: Motion,
    y: Motion,
    zoom: Motion,
}

impl Lens {
    fn new(camera: Camera) -> Lens {
        let lens = Lens {
            camera: signal(camera),
            x: motion(0.0),
            y: motion(0.0),
            zoom: motion(1.0),
        };
        lens.show(camera);
        lens
    }

    fn show(self, camera: Camera) {
        let pivot = world();
        self.camera.set(camera);
        self.x
            .set(camera.offset.x - pivot.width * 0.5 * (1.0 - camera.zoom));
        self.y
            .set(camera.offset.y - pivot.height * 0.5 * (1.0 - camera.zoom));
        self.zoom.set(camera.zoom);
    }

    fn pan(self, by: Point) {
        self.show(self.camera.get_untracked().panned(by));
    }

    fn magnify(self, factor: f32, at: Point) {
        let about = at - Point::new(RAIL, HEADER);
        self.show(self.camera.get_untracked().zoomed(factor, about));
    }
}

fn handle((right, bottom): (bool, bool)) -> Div {
    let knob = div()
        .absolute()
        .size(10.0)
        .bg(Color::WHITE)
        .border(2.0)
        .border_color(Ink::Accent)
        .rounded(Corners::all(3.0));
    let knob = if right {
        knob.right(-7.0)
    } else {
        knob.left(-7.0)
    };
    if bottom {
        knob.bottom(-7.0)
    } else {
        knob.top(-7.0)
    }
}

fn shape(number: usize, layer: &Layer, pick: impl Fn(usize) + Copy + 'static) -> Div {
    let rect = layer.rect;
    let base = div()
        .absolute()
        .left(rect.origin.x)
        .top(rect.origin.y)
        .w(rect.size.width)
        .h(rect.size.height)
        .test_id(format!("layer-{number}"))
        .on_click(move |event| {
            event.stop_propagation();
            pick(number);
        });
    if layer.kind == Kind::Photo
        && let Ok(photo) = decode_image(include_bytes!("../../photo/assets/aoraki.jpg"))
    {
        return base.child(view! { <image source=photo fit=Fit::Cover size_full/> });
    }
    match layer.label {
        Some(label) => base.child(
            text(label.content)
                .text_size(label.size)
                .weight(label.weight)
                .color(layer.fill)
                .no_wrap(),
        ),
        None => base.bg(layer.fill).rounded(Corners::all(layer.radius)),
    }
}

fn stage(
    layers: Rc<Vec<Layer>>,
    lens: Lens,
    selection: Signal<usize>,
    pick: impl Fn(usize) + Copy + 'static,
) -> Div {
    let size = world();
    let held = modifiers();
    let chosen = {
        let layers = layers.clone();
        memo(move || {
            let number = selection.get();
            layers
                .get(number.wrapping_sub(1))
                .map(|layer| layer.rect.inflate(4.0))
        })
    };
    let edge = move |side: fn(Rect) -> f32| move || chosen.get().map(side).unwrap_or_default();
    let outline = move || {
        div()
            .absolute()
            .left(edge(|rect| rect.origin.x))
            .top(edge(|rect| rect.origin.y))
            .w(edge(|rect| rect.size.width))
            .h(edge(|rect| rect.size.height))
            .border(3.0)
            .border_color(Ink::Accent)
            .rounded(Corners::all(8.0))
            .pass_through()
            .test_id("outline")
            .children([(false, false), (true, false), (false, true), (true, true)].map(handle))
    };
    let sheet = div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .w(size.width)
        .h(size.height)
        .layer()
        .translate_x(lens.x)
        .translate_y(lens.y)
        .scale(lens.zoom)
        .test_id("sheet")
        .children(
            layers
                .iter()
                .enumerate()
                .map(|(index, layer)| shape(index + 1, layer, pick)),
        )
        .child(show(move || chosen.get().is_some(), outline));
    div()
        .relative()
        .flex_1()
        .min_w(0.0)
        .overflow_hidden()
        .bg(Ground::Canvas)
        .cursor(Cursor::Grab)
        .test_id("viewport")
        .on_click(move |_| selection.set(0))
        .on_drag(move |drag| {
            if drag.phase == DragPhase::Move {
                lens.pan(drag.delta);
            }
        })
        .on_pinch(move |pinch| {
            pinch.stop_propagation();
            lens.magnify(pinch.scale, pinch.position);
        })
        .on_scroll(move |wheel| {
            wheel.stop_propagation();
            let held = held.get_untracked();
            if held.meta || held.ctrl {
                lens.magnify((wheel.delta.y * 0.01).exp(), wheel.position);
            } else {
                lens.pan(wheel.delta);
            }
        })
        .child(sheet)
}

fn glyph(kind: Kind) -> IconName {
    match kind {
        Kind::Frame => IconName::Scan,
        Kind::Text => IconName::ALargeSmall,
        Kind::Avatar => IconName::Circle,
        Kind::Line | Kind::Bar => IconName::Minus,
        Kind::Button | Kind::Chip => IconName::SquareStop,
        Kind::Shape | Kind::Cell | Kind::Photo => IconName::Square,
    }
}

fn outline_panel(
    layers: Rc<Vec<Layer>>,
    list: VirtualListHandle,
    selection: Signal<usize>,
    pick: impl Fn(usize) + Copy + 'static,
) -> impl View {
    let total = layers.len();
    let rows = virtual_list(
        move || total,
        ROW,
        move |index| {
            let number = index + 1;
            let kind = layers[index].kind;
            let picked = move || selection.get() == number;
            div()
                .flex()
                .items_center()
                .gap(10.0)
                .size_full()
                .px(16.0)
                .test_id(format!("row-{number}"))
                .bg(move || {
                    if picked() {
                        Ground::AccentTint
                    } else {
                        Ground::Chrome
                    }
                })
                .on_click(move |_| pick(number))
                .child(Icon::new(glyph(kind), Ink::Muted).size(16.0))
                .child(
                    text(format!("Layer {}", grouped(number)))
                        .text_size(15.0)
                        .color(move || if picked() { Ink::Accent } else { Ink::Text }),
                )
                .child(div().flex_1())
                .child(text(kind.name()).text_size(13.0).color(Ink::Muted))
        },
    )
    .handle(list)
    .overscan(2)
    .test_id("rows")
    .flex_1()
    .min_h(0.0);
    div()
        .flex()
        .col()
        .w(PANEL)
        .flex_shrink(0.0)
        .bg(Ground::Chrome)
        .test_id("panel")
        .child(
            div()
                .flex()
                .items_center()
                .h(48.0)
                .px(16.0)
                .gap(8.0)
                .child(text("Layers").text_size(16.0).weight(600.0))
                .child(div().flex_1())
                .child(
                    text(grouped(total))
                        .text_size(14.0)
                        .color(Ink::Muted)
                        .test_id("total"),
                ),
        )
        .child(rows)
}

fn rail() -> Div {
    let tools = [
        IconName::Scan,
        IconName::Square,
        IconName::Circle,
        IconName::Pencil,
        IconName::ALargeSmall,
        IconName::Image,
        IconName::Palette,
    ];
    let mut rail = div()
        .flex()
        .col()
        .items_center()
        .w(RAIL)
        .flex_shrink(0.0)
        .py(12.0)
        .gap(6.0)
        .bg(Ground::Chrome)
        .test_id("rail");
    for (index, tool) in tools.into_iter().enumerate() {
        let (ground, ink) = if index == 0 {
            (Ground::AccentTint, Ink::Accent)
        } else {
            (Ground::Chrome, Ink::Secondary)
        };
        rail = rail.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(36.0)
                .rounded(Corners::all(10.0))
                .bg(ground)
                .child(Icon::new(tool, ink).size(18.0)),
        );
    }
    rail
}

pub fn canvas(original: bool) -> impl View {
    Theme::provide(UiPalette::dark());
    with_camera(original, signal(home(window_size().get_untracked())))
}

pub fn with_camera(original: bool, camera: Signal<Camera>) -> impl View {
    let layers = Rc::new(document());
    let selection = signal(0_usize);
    let focused = signal(false);
    let list = virtual_list_handle();
    let lens = Lens::new(camera.get_untracked());
    effect(move || lens.show(camera.get()));
    let pick = move |number: usize| {
        selection.set(number);
        list.scroll_to_row(number.saturating_sub(1), Align::Center);
    };
    if original {
        effect(move || {
            if focused.get() {
                selection.set(0);
            }
        });
    }
    let header = div()
        .flex()
        .items_center()
        .h(HEADER)
        .flex_shrink(0.0)
        .px(20.0)
        .gap(12.0)
        .material(Material::Mist)
        .test_id("header")
        .child(Icon::new(IconName::AudioLines, Ink::Accent).size(22.0))
        .child(text("Tide Canvas").weight(700.0).text_size(18.0))
        .child(
            text("/   Orchard design system")
                .text_color(Ink::Muted)
                .text_size(15.0),
        )
        .child(div().flex_1())
        .child(
            button("Focus")
                .variant(ButtonVariant::Primary)
                .test_id("focus")
                .on_click(move || focused.toggle()),
        );
    let status = div()
        .flex()
        .items_center()
        .h(STATUS)
        .flex_shrink(0.0)
        .px(20.0)
        .gap(12.0)
        .bg(Ground::Chrome)
        .test_id("status")
        .child(
            text(format!(
                "{} layers   ·   {ARTBOARDS} artboards",
                grouped(layers.len())
            ))
            .text_size(15.0)
            .color(Ink::Muted),
        )
        .child(div().flex_1())
        .child(
            text(move || match selection.get() {
                0 => "No selection".to_owned(),
                number => format!("Layer {}", grouped(number)),
            })
            .text_size(15.0)
            .weight(600.0)
            .color(Ink::Accent)
            .test_id("selection"),
        );
    let panel = {
        let layers = layers.clone();
        show(
            move || !focused.get(),
            move || outline_panel(layers.clone(), list, selection, pick),
        )
    };
    div()
        .size_full()
        .flex()
        .col()
        .material(Material::Shore)
        .child(header)
        .child(
            div()
                .flex()
                .flex_1()
                .min_h(0.0)
                .child(rail())
                .child(stage(layers, lens, selection, pick))
                .child(panel),
        )
        .child(status)
}
