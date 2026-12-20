use crate::dsp::{Controls, Knob};
use rouge::prelude::*;
use rouge::widgets::{Icon, IconName};
use std::f32::consts::PI;
use std::sync::Arc;

const DIAL: f32 = 112.0;
const TRAVEL: f32 = 160.0;
const SWEEP_FROM: f32 = 0.75 * PI;
const SWEEP: f32 = 1.5 * PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Engine {
    pub sample_rate: f32,
    pub block: usize,
}

impl Engine {
    pub fn latency_ms(self) -> f32 {
        self.block as f32 / self.sample_rate * 1000.0
    }
}

fn arc(center: Point, radius: f32, from: f32, to: f32) -> Path {
    let steps = 48;
    let at = |step: usize| {
        let angle = from + (to - from) * step as f32 / steps as f32;
        (
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        )
    };
    let (x, y) = at(0);
    let mut path = Path::builder().move_to(x, y);
    for step in 1..=steps {
        let (x, y) = at(step);
        path = path.line_to(x, y);
    }
    path.build()
}

fn dial(painter: &mut Painter, value: f32) {
    let size = painter.size();
    let center = Point::new(size.width * 0.5, size.height * 0.5);
    let radius = size.width * 0.5 - 8.0;
    let turned = SWEEP_FROM + SWEEP * (value / Knob::MAX).clamp(0.0, 1.0);
    let track = arc(center, radius, SWEEP_FROM, SWEEP_FROM + SWEEP);
    painter.stroke_round(&track, 5.0, Ink::Border);
    if turned > SWEEP_FROM + 0.01 {
        painter.stroke_round(&arc(center, radius, SWEEP_FROM, turned), 5.0, Ink::Accent);
    }
    let cap = Path::builder().circle(center, radius - 13.0).build();
    painter.fill(&cap, Ink::BorderSubtle);
    painter.stroke(&cap, 1.5, Ink::Border);
    let (sin, cos) = turned.sin_cos();
    let hand = Path::builder()
        .move_to(
            center.x + cos * (radius - 34.0),
            center.y + sin * (radius - 34.0),
        )
        .line_to(
            center.x + cos * (radius - 19.0),
            center.y + sin * (radius - 19.0),
        )
        .build();
    painter.stroke_round(&hand, 4.0, Ink::Text);
}

#[component]
fn knob(knob: Knob, controls: Arc<Controls>) -> impl View {
    let value = signal(controls.get(knob));
    let held = signal(0.0);
    effect(move || controls.set(knob, value.get()));
    let turn = move |drag: &DragEvent| match drag.phase {
        DragPhase::Start => held.set(value.get_untracked()),
        DragPhase::Move => {
            let turned = held.get_untracked() - drag.translation.y / TRAVEL * Knob::MAX;
            value.set(turned.clamp(0.0, Knob::MAX));
        }
        DragPhase::End | DragPhase::Cancel => {}
    };
    div()
        .flex()
        .col()
        .items_center()
        .gap(8.0)
        .child(
            canvas(move |painter| dial(painter, value.get()))
                .element(|dial| dial.cursor(Cursor::Grab).on_drag(turn))
                .size(DIAL)
                .test_id(knob.id()),
        )
        .child(
            text(knob.label())
                .text_size(15.0)
                .weight(600.0)
                .text_color(Ink::Secondary),
        )
        .child(
            text(move || format!("{:.1}", value.get()))
                .font("Lilex")
                .text_size(20.0)
                .text_color(Ink::Accent)
                .test_id(format!("{}-value", knob.id())),
        )
}

fn chip(label: String) -> impl View {
    text(label)
        .font("Lilex")
        .text_size(13.0)
        .text_color(Ink::Secondary)
        .px(12.0)
        .py(6.0)
        .rounded(Corners::all(8.0))
        .bg(Ground::Elevated)
}

pub fn amp(controls: Arc<Controls>, scope: SurfaceSource, engine: Engine) -> impl View {
    Theme::provide(UiPalette::dark());
    let header = div()
        .flex()
        .items_center()
        .h(56.0)
        .flex_shrink(0.0)
        .px(20.0)
        .gap(12.0)
        .material(Material::Mist)
        .child(Icon::new(IconName::AudioLines, Ink::Accent).size(22.0))
        .child(text("Tide Amp").weight(700.0).text_size(18.0))
        .child(
            text("/   Riptide 65")
                .text_color(Ink::Muted)
                .text_size(15.0),
        );
    let model = div()
        .flex()
        .items_center()
        .gap(12.0)
        .child(text("Riptide 65").text_size(24.0).weight(650.0))
        .child(
            text("Tube combo  ·  2 × 12 cabinet")
                .text_size(15.0)
                .text_color(Ink::Muted),
        )
        .child(div().flex_1())
        .child(chip(format!("{:.1} kHz", engine.sample_rate / 1000.0)))
        .child(chip(format!("{} samples", engine.block)))
        .child(chip(format!("{:.1} ms", engine.latency_ms())));
    let mut knobs = div()
        .flex()
        .justify_around()
        .items_center()
        .py(20.0)
        .material(Material::Foam)
        .rounded(Corners::all(16.0))
        .test_id("knobs");
    for each in Knob::ALL {
        let controls = controls.clone();
        knobs = knobs.child(view! { <knob knob=each controls/> });
    }
    let screen = div()
        .relative()
        .flex_1()
        .min_h(0.0)
        .child(
            surface(scope)
                .size_full()
                .rounded(Corners::all(16.0))
                .test_id("scope")
                .fallback(|error| text(error.to_string()).text_color(Ink::Destructive)),
        )
        .child(
            text("OUTPUT  ·  32 ms")
                .absolute()
                .left(20.0)
                .top(16.0)
                .font("Lilex")
                .text_size(12.0)
                .text_color(Ink::Muted),
        );
    div()
        .size_full()
        .flex()
        .col()
        .material(Material::Shore)
        .child(header)
        .child(
            div()
                .flex()
                .col()
                .flex_1()
                .min_h(0.0)
                .p(24.0)
                .gap(20.0)
                .child(model)
                .child(screen)
                .child(knobs),
        )
}
