use rouge::AppError;
use rouge::prelude::*;
use rouge::widgets::{ButtonVariant, Icon, IconName};

const AXES_CODE: [(&str, Ink); 14] = [
    ("#[component]", Ink::Muted),
    (
        "fn keynote_axes(converge: Signal<bool>) -> impl View {",
        Ink::Text,
    ),
    ("    view! {", Ink::Info),
    (
        "        <div relative size_full bg=Ground::Canvas>",
        Ink::Text,
    ),
    (
        "            <axis_label y=\"Powerful ↑\" x=\"Easy to use →\"/>",
        Ink::Secondary,
    ),
    (
        "            <point x=180.0 y=96.0 label=\"Native Graphics\"/>",
        Ink::Accent,
    ),
    (
        "            <point x=640.0 y=380.0 label=\"Web UI · React\"/>",
        Ink::Info,
    ),
    (
        "            <show when={move || converge.get()}>",
        Ink::Info,
    ),
    ("                <upper_right label=\"Rouge\"", Ink::Accent),
    (
        "                    backdrop={Glass::new().blur(12.0)}/>",
        Ink::Accent,
    ),
    ("            </show>", Ink::Info),
    ("        </div>", Ink::Text),
    ("    }", Ink::Info),
    ("}", Ink::Text),
];

fn dot_marker(color: u32, label: &'static str, x: f32, y: f32) -> Div {
    div()
        .absolute()
        .left(x)
        .top(y)
        .flex()
        .items_center()
        .gap(12.0)
        .child(
            div()
                .size(18.0)
                .rounded(Corners::all(9.0))
                .bg(Color::rgb(color)),
        )
        .child(
            text(label)
                .text_size(20.0)
                .weight(600.0)
                .color(Color::rgb(color)),
        )
}

fn workbench() -> impl View {
    Theme::provide(UiPalette::dark());
    let converged = signal(true);

    let mut source = div()
        .w(540.0)
        .h_full()
        .p(24.0)
        .flex()
        .col()
        .gap(8.0)
        .bg(Ground::Chrome)
        .child(
            div()
                .flex()
                .items_center()
                .gap(10.0)
                .pb(12.0)
                .child(Icon::new(IconName::Code, Ink::Accent))
                .child(
                    text("keynote_axes.rs")
                        .font("Lilex")
                        .text_size(17.0)
                        .weight(600.0)
                        .color(Ink::Text),
                ),
        );

    for (i, (line_txt, ink)) in AXES_CODE.into_iter().enumerate() {
        source = source.child(
            div()
                .flex()
                .gap(14.0)
                .child(
                    text(format!("{:>2}", i + 1))
                        .font("Lilex")
                        .text_size(15.0)
                        .color(Ink::Muted),
                )
                .child(text(line_txt).font("Lilex").text_size(15.0).color(ink)),
        );
    }

    let chart = div()
        .relative()
        .flex_1()
        .h_full()
        .m(20.0)
        .rounded(Corners::all(20.0))
        .bg(Ground::Canvas)
        .border(1.0)
        .border_color(Ink::BorderSubtle)
        .child(
            div()
                .absolute()
                .left(76.0)
                .top(90.0)
                .w(3.0)
                .h(480.0)
                .bg(Ink::Muted),
        )
        .child(
            div()
                .absolute()
                .left(76.0)
                .top(570.0)
                .w(720.0)
                .h(3.0)
                .bg(Ink::Muted),
        )
        .child(
            text("Powerful ↑")
                .absolute()
                .left(56.0)
                .top(44.0)
                .text_size(20.0)
                .weight(600.0)
                .color(Ink::Text),
        )
        .child(
            text("Easy to use →")
                .absolute()
                .left(650.0)
                .top(592.0)
                .text_size(20.0)
                .weight(600.0)
                .color(Ink::Text),
        )
        .child(dot_marker(0xffa893, "Native Graphics", 124.0, 150.0))
        .child(dot_marker(0x9cccfb, "Web UI · React", 560.0, 466.0))
        .child(show(
            move || converged.get(),
            || {
                div()
                    .absolute()
                    .left(536.0)
                    .top(128.0)
                    .px(24.0)
                    .py(14.0)
                    .rounded(Corners::all(24.0))
                    .backdrop(Glass::new().blur(10.0).refraction(0.35).edge_width(16.0))
                    .border(2.0)
                    .border_color(Color::rgb(0x93f2bc))
                    .flex()
                    .items_center()
                    .gap(12.0)
                    .child(
                        div()
                            .size(20.0)
                            .rounded(Corners::all(10.0))
                            .bg(Color::rgb(0x93f2bc)),
                    )
                    .child(
                        text("Rouge")
                            .text_size(28.0)
                            .weight(700.0)
                            .color(Color::rgb(0x93f2bc)),
                    )
            },
        ));

    div()
        .size_full()
        .flex()
        .col()
        .material(Material::Shore)
        .child(
            div()
                .h(68.0)
                .px(22.0)
                .flex()
                .items_center()
                .gap(14.0)
                .material(Material::Mist)
                .child(Icon::new(IconName::Play, Ink::Accent).size(22.0))
                .child(
                    text("Rouge Keynote Deck   ·   Live Rust View")
                        .text_size(20.0)
                        .weight(700.0)
                        .color(Ink::Text),
                )
                .child(div().flex_1())
                .child(
                    button("Replay Axes")
                        .variant(ButtonVariant::Primary)
                        .test_id("replay")
                        .on_click(move || converged.toggle()),
                ),
        )
        .child(div().flex().flex_1().min_h(0.0).child(source).child(chart))
}

fn main() -> Result<(), AppError> {
    App::new()
        .window(
            WindowOptions::default()
                .title("Rouge • Keynote Axes")
                .size(1440.0, 848.0),
            workbench,
        )
        .run()
}
