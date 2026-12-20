use rouge::prelude::*;
use rouge::widgets::{Icon, IconName};

#[derive(Clone, Copy)]
pub struct AmpScope {
    pub drive: f32,
    pub phase: f32,
}

impl ShaderEffect for AmpScope {
    const WGSL: &'static str = include_str!("amp.wgsl");
    const INPUTS: Inputs = Inputs::CONTENT;

    fn uniforms(&self, values: &mut [f32; 16]) {
        values[0] = self.drive;
        values[1] = self.phase;
    }
}

#[component]
fn solo_toggle(active: Signal<bool>) -> impl View {
    view! {
        <button label="Solo" test_id="solo"
            variant=ButtonVariant::Primary
            on_click={move || active.toggle()}/>
    }
}

const PRESETS: [(usize, &str, &str, &str); 4] = [
    (12, "Clean Twin ’64", "+6.4 dB · Triode Clean", "0.7 ms"),
    (13, "Edge of Breakup", "+12.8 dB · Push-Pull", "0.8 ms"),
    (14, "Warm Lead NAM", "+19.6 dB · Asymmetric Tube", "0.8 ms"),
    (
        15,
        "Emerald Velvet Fuzz",
        "+26.2 dB · Cascade Clip",
        "0.9 ms",
    ),
];

fn chain_rack() -> Div {
    let mut panel = div().flex().col().gap(12.0).p(16.0).test_id("chain").child(
        text("Neural signal chain")
            .text_size(18.0)
            .weight(600.0)
            .color(Ink::Text),
    );
    for (stage, metric, active) in [
        ("NAM Preamp Core", "128x FP16", true),
        ("Class-A Triode", "2nd + 3rd H", true),
        ("Cabinet IR Conv", "Zero-lat", false),
        ("Plate Reverb", "-14.0 dB", false),
        ("Output Limiter", "-0.3 dBFS", false),
    ] {
        panel = panel.child(
            div()
                .flex()
                .w(272.0)
                .items_center()
                .gap(12.0)
                .p(12.0)
                .rounded(Corners::all(12.0))
                .bg(if active {
                    Ground::AccentTint
                } else {
                    Ground::Surface
                })
                .child(Icon::new(
                    if active {
                        IconName::Cpu
                    } else {
                        IconName::AudioLines
                    },
                    if active { Ink::Accent } else { Ink::Muted },
                ))
                .child(text(stage).text_size(15.0).weight(500.0).color(Ink::Text))
                .child(div().flex_1())
                .child(
                    text(metric)
                        .font("Lilex")
                        .text_size(13.0)
                        .color(Ink::Accent)
                        .weight(600.0),
                ),
        );
    }
    panel
}

fn cabinets() -> Div {
    let list = virtual_list_handle();
    div()
        .test_id("archive")
        .flex()
        .col()
        .p(16.0)
        .gap(12.0)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    text("Cabinet IR library")
                        .text_size(19.0)
                        .weight(600.0)
                        .color(Ink::Text),
                )
                .child(
                    button("Jump to 9M")
                        .test_id("jump")
                        .on_click(move || list.scroll_to_row(9_000_000, Align::Top)),
                ),
        )
        .child(
            virtual_list(
                || 10_000_000,
                32.0,
                |index| {
                    let selected = index == 9_000_000;
                    text(format!("  ir_{index:07}.wav"))
                        .font("Lilex")
                        .text_size(17.0)
                        .size_full()
                        .test_id(format!("item-{index}"))
                        .color(if selected { Ink::Accent } else { Ink::Text })
                        .bg(if selected {
                            Ground::AccentTint
                        } else {
                            Ground::Canvas
                        })
                },
            )
            .handle(list)
            .overscan(3)
            .test_id("frames")
            .w(316.0)
            .h(320.0),
        )
}

pub fn workspace(original: bool) -> impl View {
    Theme::provide(UiPalette::dark());
    let active = signal(false);
    let selection = signal(0usize);
    let open = signal(false);
    let boosted = signal(false);
    let drive = signal(0.36f32);
    let presence = signal(0.68f32);
    let small = memo(move || window_size().get().width < 760.0);

    if original {
        effect(move || {
            if active.get() {
                selection.set(0);
            }
        });
    }

    let header = div()
        .flex()
        .items_center()
        .h(76.0)
        .px(20.0)
        .gap(14.0)
        .material(Material::Mist)
        .child(Icon::new(IconName::AudioLines, Ink::Accent).size(28.0))
        .child(
            text("Ampere")
                .weight(700.0)
                .text_size(24.0)
                .color(Ink::Text),
        )
        .child(show(
            move || !small.get(),
            || {
                text("/   Neural Amp Studio   /   1964 Twin · NAM Core")
                    .color(Ink::Muted)
                    .text_size(17.0)
            },
        ))
        .child(div().flex_1())
        .child(show(
            move || !small.get(),
            move || {
                button("Drive +")
                    .variant(ButtonVariant::Secondary)
                    .test_id("boost")
                    .on_click(move || {
                        let next = !boosted.get();
                        boosted.set(next);
                        drive.set(if next { 0.88 } else { 0.36 });
                    })
            },
        ))
        .child(popover(
            open,
            button("Cabinets")
                .icon(IconName::Folder)
                .variant(ButtonVariant::Secondary)
                .test_id("files"),
            cabinets,
        ))
        .child(view! { <solo_toggle active/> });

    let scope = div()
        .relative()
        .w_full()
        .h(move || if small.get() { 236.0 } else { 324.0 })
        .rounded(Corners::all(20.0))
        .overflow_hidden()
        .border(1.0)
        .border_color(Ink::BorderSubtle)
        .child(
            div()
                .size_full()
                .bg(Ground::Canvas)
                .effect(move || AmpScope {
                    drive: drive.get(),
                    phase: if boosted.get() { 7.4 } else { 0.8 },
                })
                .transition(Tween::ms(950.0)),
        )
        .child(
            div()
                .absolute()
                .left(18.0)
                .top(18.0)
                .px(16.0)
                .py(10.0)
                .rounded(Corners::all(16.0))
                .backdrop(Glass::new().blur(8.0).refraction(0.36).edge_width(16.0))
                .flex()
                .items_center()
                .gap(10.0)
                .child(Icon::new(IconName::Headphones, Ink::Accent).size(18.0))
                .child(
                    text("RT DSP Surface · 120 Hz · 0 CPU copies")
                        .font("Lilex")
                        .text_size(move || if small.get() { 12.0 } else { 15.0 })
                        .weight(600.0)
                        .color(Color::WHITE),
                ),
        )
        .child(
            div()
                .absolute()
                .right(18.0)
                .bottom(18.0)
                .px(18.0)
                .py(10.0)
                .rounded(Corners::all(16.0))
                .backdrop(Glass::new().blur(10.0).refraction(0.4).edge_width(18.0))
                .child(
                    text(move || {
                        let d = drive.get();
                        format!("Drive {:>2.0}%  ·  +{:.1} dB", d * 100.0, 5.2 + d * 21.5)
                    })
                    .font("Lilex")
                    .text_size(move || if small.get() { 14.0 } else { 18.0 })
                    .weight(600.0)
                    .color(Color::WHITE)
                    .test_id("drive-readout"),
                ),
        );

    let controls = show(
        move || !small.get(),
        move || {
            div()
                .flex()
                .items_center()
                .gap(24.0)
                .px(20.0)
                .py(14.0)
                .rounded(Corners::all(16.0))
                .bg(Ground::Surface)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(14.0)
                        .flex_1()
                        .child(
                            text("Tube Drive")
                                .text_size(15.0)
                                .weight(600.0)
                                .color(Ink::Text),
                        )
                        .child(
                            div().flex_1().child(
                                slider(drive)
                                    .range((0.1, 1.0))
                                    .step(0.02)
                                    .test_id("drive-slider"),
                            ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(14.0)
                        .flex_1()
                        .child(
                            text("Presence")
                                .text_size(15.0)
                                .weight(600.0)
                                .color(Ink::Text),
                        )
                        .child(
                            div()
                                .flex_1()
                                .child(slider(presence).range((0.0, 1.0)).step(0.02)),
                        ),
                )
        },
    );

    let mut presets = div().flex().col().gap(8.0);
    for (num, name, spec, lat) in PRESETS {
        presets = presets.child(
            div()
                .flex()
                .items_center()
                .h(52.0)
                .px(16.0)
                .gap(14.0)
                .rounded(Corners::all(12.0))
                .bg(move || {
                    if selection.get() == num {
                        Ground::AccentTint
                    } else {
                        Ground::Surface
                    }
                })
                .test_id(format!("line-{num}"))
                .on_click(move |_| selection.set(num))
                .child(div().w(4.0).h(28.0).rounded(Corners::all(2.0)).bg(move || {
                    if selection.get() == num {
                        Ground::Accent
                    } else {
                        Ground::Canvas
                    }
                }))
                .child(
                    text(format!("{num:02}"))
                        .font("Lilex")
                        .text_size(16.0)
                        .weight(600.0)
                        .color(Ink::Accent),
                )
                .child(
                    text(name)
                        .text_size(move || if small.get() { 15.0 } else { 18.0 })
                        .weight(600.0)
                        .color(Ink::Text),
                )
                .child(div().flex_1())
                .child(show(
                    move || !small.get(),
                    move || {
                        text(spec)
                            .font("Lilex")
                            .text_size(15.0)
                            .color(Ink::Secondary)
                    },
                ))
                .child(text(lat).font("Lilex").text_size(14.0).color(Ink::Muted)),
        );
    }

    let stage = div()
        .flex()
        .col()
        .flex_1()
        .p(20.0)
        .gap(16.0)
        .overflow_hidden()
        .child(scope)
        .child(controls)
        .child(presets);

    let status = div()
        .h(52.0)
        .px(24.0)
        .flex()
        .gap(12.0)
        .items_center()
        .bg(Ground::Chrome)
        .child(Icon::new(IconName::Cpu, Ink::Accent))
        .child(
            text("48 kHz · 64-sample buffer · wgpu Metal")
                .font("Lilex")
                .text_size(move || if small.get() { 13.0 } else { 15.0 })
                .color(Ink::Secondary),
        )
        .child(div().flex_1())
        .child(
            text(move || match selection.get() {
                0 => "No preset".to_owned(),
                n => format!("Preset {n}"),
            })
            .color(Ink::Accent)
            .weight(600.0)
            .text_size(19.0)
            .test_id("selection"),
        );

    div()
        .size_full()
        .flex()
        .col()
        .material(Material::Shore)
        .child(header)
        .child(div().flex().flex_1().min_h(0.0).child(stage).child(show(
            move || !small.get() && !active.get(),
            || {
                div().w(336.0).p(16.0).bg(Ground::Chrome).child(
                    chain_rack()
                        .material(Material::Foam)
                        .rounded(Corners::all(16.0)),
                )
            },
        )))
        .child(status)
}
