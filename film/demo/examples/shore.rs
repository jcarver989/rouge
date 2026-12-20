use std::env;

use rouge::AppError;
use rouge::prelude::*;
use rouge::widgets::{Icon, IconName};

#[derive(Clone, Copy)]
struct Shore(f32);

impl ShaderEffect for Shore {
    const WGSL: &'static str = include_str!("shore.wgsl");
    const INPUTS: Inputs = Inputs::CONTENT;

    fn uniforms(&self, values: &mut [f32; 16]) {
        values[0] = self.0;
    }
}

#[derive(Clone, Copy)]
struct LuminaCanvas(f32);

impl ShaderEffect for LuminaCanvas {
    const WGSL: &'static str = include_str!("lumina.wgsl");
    const INPUTS: Inputs = Inputs::CONTENT;

    fn uniforms(&self, values: &mut [f32; 16]) {
        values[0] = self.0;
    }
}

fn scene() -> impl View {
    Theme::provide(UiPalette::dark());
    let move_lens = signal(false);
    let flowing = signal(false);
    let lens = div()
        .absolute()
        .left(468.0)
        .top(344.0)
        .w(600.0)
        .h(176.0)
        .rounded(Corners::all(88.0))
        .backdrop(Glass::new().blur(6.0).refraction(0.4).edge_width(32.0))
        .flex()
        .items_center()
        .justify_center()
        .child(
            text("120 Hz Glass")
                .font("Inter Display")
                .text_size(68.0)
                .color(Color::WHITE),
        )
        .translate_x(move_lens.pick(0.0, -1160.0))
        .transition(Tween::ms(1600.0))
        .layer();
    div()
        .size_full()
        .relative()
        .bg(Ground::Canvas)
        .child(
            div()
                .size_full()
                .bg(Ground::Canvas)
                .effect(move || Shore(if flowing.get() { 5.0 } else { 0.0 }))
                .transition(Tween::ms(6000.0)),
        )
        .child(lens)
        .child(
            div()
                .absolute()
                .right(0.0)
                .top(0.0)
                .size(80.0)
                .test_id("flow")
                .on_click(move |_| flowing.toggle()),
        )
        .child(
            div()
                .absolute()
                .left(0.0)
                .top(0.0)
                .size(80.0)
                .test_id("lens")
                .on_click(move |_| move_lens.toggle()),
        )
}

fn lumina() -> impl View {
    Theme::provide(UiPalette::dark());
    let exposure = signal(0.72f32);
    let contrast = signal(0.64f32);
    let warmth = signal(0.58f32);

    let toolbar = div()
        .h(68.0)
        .px(22.0)
        .flex()
        .items_center()
        .gap(14.0)
        .material(Material::Mist)
        .child(Icon::new(IconName::Palette, Ink::Accent).size(26.0))
        .child(
            text("Lumina")
                .text_size(23.0)
                .weight(700.0)
                .color(Ink::Text),
        )
        .child(
            text("/   RAW Color & Vector Studio   /   coastline_16bit.exr")
                .text_size(16.0)
                .color(Ink::Muted),
        )
        .child(div().flex_1())
        .child(
            text("32-bit Linear · 120 Hz GPU")
                .font("Lilex")
                .text_size(15.0)
                .color(Ink::Accent)
                .weight(600.0),
        );

    let inspector = div()
        .absolute()
        .right(28.0)
        .top(28.0)
        .w(348.0)
        .p(22.0)
        .gap(18.0)
        .flex()
        .col()
        .rounded(Corners::all(22.0))
        .backdrop(Glass::new().blur(14.0).refraction(0.38).edge_width(22.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    text("Color Grading")
                        .text_size(19.0)
                        .weight(600.0)
                        .color(Color::WHITE),
                )
                .child(
                    text("+1.45 EV")
                        .font("Lilex")
                        .text_size(15.0)
                        .color(Ink::Accent)
                        .weight(600.0),
                ),
        )
        .child(
            div()
                .flex()
                .col()
                .gap(8.0)
                .child(text("Exposure").text_size(14.0).color(Color::WHITE))
                .child(slider(exposure).range((0.0, 1.0)).step(0.02)),
        )
        .child(
            div()
                .flex()
                .col()
                .gap(8.0)
                .child(
                    text("Highlight Roll-off")
                        .text_size(14.0)
                        .color(Color::WHITE),
                )
                .child(slider(contrast).range((0.0, 1.0)).step(0.02)),
        )
        .child(
            div()
                .flex()
                .col()
                .gap(8.0)
                .child(text("Split Warmth").text_size(14.0).color(Color::WHITE))
                .child(slider(warmth).range((0.0, 1.0)).step(0.02)),
        );

    let badge = div()
        .absolute()
        .left(28.0)
        .bottom(28.0)
        .px(18.0)
        .py(12.0)
        .rounded(Corners::all(16.0))
        .backdrop(Glass::new().blur(10.0).refraction(0.35).edge_width(16.0))
        .child(
            text("Tone Curve  ·  GPU Shader Layer  ·  Zoom 100%")
                .font("Lilex")
                .text_size(15.0)
                .weight(600.0)
                .color(Color::WHITE),
        );

    div()
        .size_full()
        .flex()
        .col()
        .bg(Ground::Canvas)
        .child(toolbar)
        .child(
            div()
                .relative()
                .flex_1()
                .m(20.0)
                .rounded(Corners::all(22.0))
                .overflow_hidden()
                .child(
                    div()
                        .size_full()
                        .bg(Ground::Canvas)
                        .effect(move || LuminaCanvas(exposure.get())),
                )
                .child(inspector)
                .child(badge),
        )
}

fn main() -> Result<(), AppError> {
    if env::args().any(|a| a == "lumina") {
        return App::new()
            .window(
                WindowOptions::default()
                    .title("Lumina • GPU Creative Canvas")
                    .size(1440.0, 848.0),
                lumina,
            )
            .run();
    }

    App::new()
        .window(
            WindowOptions::default().title("Shore").size(1536.0, 864.0),
            scene,
        )
        .run()
}
