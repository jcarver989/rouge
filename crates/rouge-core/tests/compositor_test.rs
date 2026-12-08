use crate::common::spin;
use rouge_core::testing::{
    BLUE, GREEN, LINEAR, RED, TestError, TestResult, TestUi, TestUiBuilder, WHITE, assert_near,
};
use rouge_core::{
    AnyEffect, BlendMode, Blur, Color, ColorMatrix, Corners, Div, Glass, Inputs, Keyframes,
    LayoutTransition, Link, Mask, Point, Pose, ScrollHandle, Scrollable, ShaderEffect, Spring,
    Styled, View, Wake, anchor, div, each, scroll, scroll_handle, show,
};
use rouge_reactive::{ReadSignal, Signal, signal};
use rouge_render::{Command, RenderStats};
use std::error::Error;

#[rouge_core::test]
fn translucent_layers_with_overlapping_content_fade_as_a_group() -> TestResult {
    let (opacity, overlap) = (signal(0.5_f32), signal(true));
    let mut ui = stage(move || {
        let content = show(
            move || overlap.get(),
            || {
                div()
                    .size_full()
                    .child(
                        div()
                            .absolute()
                            .left(0.0)
                            .top(0.0)
                            .size(40.0)
                            .bg(Color::RED),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(20.0)
                            .top(0.0)
                            .size(40.0)
                            .bg(Color::BLUE),
                    )
            },
        );
        let card = div()
            .absolute()
            .left(0.0)
            .top(0.0)
            .w(60.0)
            .h(40.0)
            .layer()
            .opacity(move || opacity.get())
            .when(move || !overlap.get(), |style| style.bg(Color::RED))
            .child(content);
        div().size_full().bg(Color::WHITE).child(card)
    });
    let stats = ui.draw()?;
    assert_eq!(
        (stats.groups, stats.group_passes),
        (1, 1),
        "rasterized once"
    );
    let img = ui.render()?;
    assert_near(
        img.pixel(10, 10),
        [255, 127, 127, 255],
        "red at half opacity",
    );
    assert_near(
        img.pixel(30, 10),
        [127, 127, 255, 255],
        "blue hides the red beneath it",
    );
    assert_eq!(img.pixel(70, 10), WHITE);

    assert_eq!(
        ui.draw()?.group_passes,
        0,
        "an unchanged group reuses its texture"
    );
    opacity.set(0.25);
    assert_eq!(
        drawn(&mut ui)?.group_passes,
        0,
        "opacity alone does not re-rasterize"
    );
    assert_near(ui.pixel(30, 10)?, [191, 191, 255, 255], "faded further");

    overlap.set(false);
    let stats = drawn(&mut ui)?;
    assert_eq!(stats.groups, 0, "a single primitive cannot overlap itself");
    Ok(())
}

#[rouge_core::test]
fn opaque_layers_are_replayed_directly_unless_asked_to_rasterize() -> TestResult {
    let mut direct = layer_at(0.0, 0.0, |it| it.w(60.0).h(40.0).child(overlapping()));
    assert_eq!(direct.draw()?.groups, 0);
    let direct = direct.render()?;

    let x = signal(0.0);
    let mut raster = layer_at(0.0, 0.0, move |it| {
        let it = it.w(60.0).h(40.0).rasterize();
        it.translate_x(move || x.get()).child(overlapping())
    });
    x.set(20.0);
    assert_eq!(drawn(&mut raster)?.groups, 1);
    let rasterized = raster.render()?;
    assert_eq!(direct.pixel(30, 10), BLUE);
    assert_eq!(
        rasterized.pixel(50, 10),
        BLUE,
        "the texture is drawn where the layer is"
    );
    assert_eq!(rasterized.pixel(10, 10), WHITE);
    assert_eq!(
        rasterized.pixel(79, 39),
        BLUE,
        "pixel exact at the far corner"
    );
    assert_eq!(rasterized.pixel(80, 40), WHITE);
    Ok(())
}

#[rouge_core::test]
fn nested_layers_are_clipped_by_their_parent() -> TestResult {
    let shift = signal(0.0_f32);
    let mut ui = stage(move || {
        let clip = div()
            .absolute()
            .left(10.0)
            .top(10.0)
            .size(20.0)
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .left(-10.0)
                    .top(-10.0)
                    .size(60.0)
                    .bg(Color::RED)
                    .layer(),
            );
        let shifted = div()
            .size_full()
            .bg(Color::WHITE)
            .layer()
            .translate_x(move || shift.get())
            .child(clip);
        div().size_full().bg(Color::TRANSPARENT).child(shifted)
    });
    let img = ui.render()?;
    assert_eq!(img.pixel(15, 15), RED);
    assert_eq!(img.pixel(5, 15), WHITE, "left of the clip");
    assert_eq!(img.pixel(35, 35), WHITE, "beyond the clip");

    shift.set(30.0);
    ui.advance(0.0);
    let img = ui.render()?;
    assert_eq!(
        img.pixel(45, 15),
        RED,
        "the clip moves with the layer that owns it"
    );
    assert_eq!(img.pixel(15, 15), [0, 0, 0, 0], "nothing left behind");
    Ok(())
}

#[rouge_core::test]
fn one_shot_and_looping_keyframes_hold_settle_and_stay_in_phase() -> TestResult {
    let slide = Keyframes::new()
        .at(0.0, |pose| pose.translate_x(0.0))
        .at(1.0, |pose| pose.translate_x(60.0))
        .duration(1.0);
    let offset = signal(0.0_f32);
    let mut ui = TestUiBuilder::default()
        .size(120.0, 60.0)
        .clear(Color::WHITE)
        .build(move || {
            div().size_full().child(
                div()
                    .test_id("one-shot")
                    .size(20.0)
                    .bg(Color::RED)
                    .translate_x(move || offset.get())
                    .animate(slide.clone()),
            )
        });
    ui.run(0.5);
    assert!((ui.rect_of("one-shot")?.origin.x - 30.0).abs() < 0.01);
    assert_eq!(ui.first_x(RED, 10)?, 30);
    ui.run(0.6);
    assert!((ui.rect_of("one-shot")?.origin.x - 60.0).abs() < 0.01);
    assert_eq!(ui.first_x(RED, 10)?, 60, "fills forwards");
    assert!(!ui.is_animating());

    offset.set(25.0);
    ui.advance(0.0);
    assert!((ui.rect_of("one-shot")?.origin.x - 25.0).abs() < 0.01);
    assert_eq!(
        ui.first_x(RED, 10)?,
        25,
        "the finished keyframes are dropped on both models"
    );

    let steps = Keyframes::new()
        .at(0.0, |pose| pose.translate_x(0.0))
        .at(0.5, |pose| pose.translate_x(0.0))
        .at(0.5, |pose| pose.translate_x(10.0))
        .at(1.0, |pose| pose.translate_x(10.0))
        .duration(0.2)
        .repeat();
    let second = signal(false);
    let mut looped = TestUiBuilder::default()
        .size(100.0, 60.0)
        .clear(Color::WHITE)
        .build(move || {
            let steps_b = steps.clone();
            div()
                .size_full()
                .child(
                    div()
                        .test_id("first")
                        .absolute()
                        .left(0.0)
                        .top(0.0)
                        .size(20.0)
                        .bg(Color::RED)
                        .animate(steps.clone()),
                )
                .child(show(
                    move || second.get(),
                    move || {
                        div()
                            .test_id("second")
                            .absolute()
                            .left(0.0)
                            .top(30.0)
                            .size(20.0)
                            .bg(Color::BLUE)
                            .animate(steps_b.clone())
                    },
                ))
        });
    assert!(looped.is_animating(), "a loop never settles");
    looped.run(0.33);
    second.set(true);
    looped.advance(0.0);
    for frame in 0..40 {
        looped.run(0.01);
        assert_eq!(
            looped.rect_of("first")?.origin.x,
            looped.rect_of("second")?.origin.x,
            "frame {frame}"
        );
    }
    Ok(())
}

#[rouge_core::test]
fn removing_an_animating_or_exiting_subtree_leaves_nothing_to_wake_for() -> TestResult {
    let (outer, inner) = (signal(true), signal(true));
    let mut ui = TestUi::canvas(move || {
        div().size_full().child(show(
            move || outer.get(),
            move || {
                div().size(40.0).layer().child(
                    show(move || inner.get(), || div().size(20.0).bg(Color::RED))
                        .exit(Pose::new().opacity(0.0), LINEAR),
                )
            },
        ))
    });
    inner.set(false);
    ui.advance(0.0);
    assert!(ui.is_animating(), "child is exiting");
    outer.set(false);
    ui.advance(0.0);
    assert_eq!(ui.stats().layers, 1);
    assert_eq!(ui.next_frame(), Wake::Idle);
    Ok(())
}

#[rouge_core::test]
fn an_interrupted_spring_carries_its_value_and_velocity_to_the_new_target() -> TestResult {
    let target = signal(0.0_f32);
    let mut ui = TestUiBuilder::default()
        .size(160.0, 40.0)
        .clear(Color::WHITE)
        .build(move || {
            div().size_full().child(
                div()
                    .test_id("box")
                    .size(20.0)
                    .bg(Color::RED)
                    .translate_x(move || target.get())
                    .transition(Spring::smooth()),
            )
        });
    target.set(100.0);
    ui.run(0.1);
    let before = ui.rect_of("box")?.origin.x;
    assert_eq!(
        ui.first_x(RED, 10)?,
        before.round() as u32,
        "compositor matches UI mid-spring"
    );

    target.set(0.0);
    ui.advance(0.0);
    assert_eq!(ui.rect_of("box")?.origin.x, before, "it does not jump");
    ui.advance(0.01);
    assert!(
        ui.rect_of("box")?.origin.x > before,
        "it keeps moving toward the old target before turning back"
    );
    ui.wait_for_idle()?;
    assert!(ui.rect_of("box")?.origin.x.abs() < 0.01);
    assert_eq!(ui.first_x(RED, 10)?, 0, "settled back at origin");
    Ok(())
}

#[rouge_core::test]
fn layout_transitions_can_animate_size_by_stretching_the_layer() -> TestResult {
    let wide = signal(false);
    let mut ui = TestUiBuilder::default()
        .size(100.0, 40.0)
        .clear(Color::WHITE)
        .build(move || {
            div().size_full().child(
                div()
                    .h(20.0)
                    .w(move || if wide.get() { 40.0 } else { 20.0 })
                    .bg(Color::RED)
                    .layout_transition(LayoutTransition::new(LINEAR).size()),
            )
        });
    wide.set(true);
    ui.advance(0.0);
    let edge = |ui: &mut TestUi, inside: u32| {
        let img = ui.render()?;
        Ok::<_, Box<dyn Error>>((img.pixel(inside, 10), img.pixel(inside + 2, 10)))
    };
    assert_eq!(
        edge(&mut ui, 18)?,
        (RED, WHITE),
        "content starts at half its new width"
    );
    ui.run(0.5);
    assert_eq!(
        edge(&mut ui, 28)?,
        (RED, WHITE),
        "three quarters of the way"
    );
    ui.run(0.6);
    assert_eq!(edge(&mut ui, 38)?, (RED, WHITE), "and settles unstretched");
    assert!(!ui.is_animating());
    Ok(())
}

#[rouge_core::test]
fn fill_and_corner_radius_animate_without_uploading_instances() -> TestResult {
    let styled = signal(false);
    let mut ui = stage(move || {
        let box_view = div()
            .size(40.0)
            .layer()
            .bg(move || {
                if styled.get() {
                    Color::BLUE
                } else {
                    Color::RED
                }
            })
            .rounded(move || {
                if styled.get() {
                    Corners::all(20.0)
                } else {
                    Corners::ZERO
                }
            })
            .transition(LINEAR);
        div().size_full().bg(Color::WHITE).child(box_view)
    });
    assert_eq!((ui.pixel(20, 20)?, ui.pixel(1, 1)?), (RED, RED));

    styled.set(true);
    ui.run(0.5);
    let stats = ui.draw()?;
    assert_eq!(
        stats.instance_bytes_uploaded, 0,
        "the draw list is untouched"
    );
    assert_near(
        ui.pixel(20, 20)?,
        [128, 0, 128, 255],
        "halfway between red and blue",
    );
    assert_eq!(ui.pixel(1, 1)?, WHITE, "the corner is already cut");
    ui.run(0.6);
    assert_eq!(ui.pixel(20, 20)?, BLUE);
    assert_eq!(ui.pixel(5, 5)?, WHITE, "a full circle");
    assert!(!ui.is_animating());
    Ok(())
}

#[rouge_core::test]
fn content_blur_spreads_past_the_layer_and_is_cached() -> TestResult {
    let mut ui = square(|it| it.effect(Blur::new(4.0)));
    let stats = ui.draw()?;
    assert_eq!(
        (stats.groups, stats.group_passes, stats.content_blurs),
        (1, 1, 1)
    );
    let img = ui.render()?;
    let green = |x, y| img.pixel(x, y)[1];
    assert!(
        green(50, 50) < 40,
        "mostly red in the middle: {:?}",
        img.pixel(50, 50)
    );
    assert!(
        (60..200).contains(&green(40, 50)),
        "a soft edge: {:?}",
        img.pixel(40, 50)
    );
    assert!(
        (200..255).contains(&green(36, 50)),
        "bleeding outside the layer: {:?}",
        img.pixel(36, 50)
    );
    assert_eq!(img.pixel(20, 50), WHITE, "but not far");

    let stats = ui.draw()?;
    assert_eq!(
        (stats.group_passes, stats.content_blurs),
        (0, 0),
        "nothing changed, nothing re-rendered"
    );
    Ok(())
}

#[rouge_core::test]
fn effect_parameters_animate_with_the_layer_transition() -> TestResult {
    let effect = signal(AnyEffect::new(ColorMatrix::saturate(1.0)));
    let mut ui = square(move |it| it.transition(LINEAR).effect(effect));
    ui.draw()?;
    effect.set(AnyEffect::new(ColorMatrix::grayscale()));
    ui.advance(0.0);
    assert!(ui.is_animating());
    assert_eq!(ui.pixel(50, 50)?, RED, "starts from the old parameters");
    ui.run(0.5);
    let stats = ui.draw()?;
    assert_eq!(
        stats.group_passes, 0,
        "only the effect is re-run, the content is not re-rendered"
    );
    assert_near(ui.pixel(50, 50)?, [155, 27, 27, 255], "half desaturated");
    ui.run(0.6);
    assert_near(ui.pixel(50, 50)?, [54, 54, 54, 255], "red at its luma");
    assert!(!ui.is_animating());
    Ok(())
}

#[rouge_core::test]
fn layer_origins_snap_to_device_pixels() -> TestResult {
    let img = layer_at(10.4, 0.0, |it| it.bg(Color::RED)).render()?;
    assert_eq!(
        (img.pixel(9, 10), img.pixel(10, 10)),
        (WHITE, RED),
        "crisp left edge"
    );
    assert_eq!(
        (img.pixel(29, 10), img.pixel(30, 10)),
        (RED, WHITE),
        "crisp right edge"
    );
    Ok(())
}

#[rouge_core::test]
fn a_clocked_effect_runs_on_compositor_time_until_it_is_removed() -> TestResult {
    let effect = signal(AnyEffect::new(Sweep));
    let mut ui = square(move |it| it.effect(effect));
    assert!(ui.is_animating(), "a clock never settles");
    assert_eq!(ui.pixel(42, 50)?, RED, "nothing swept yet");

    ui.run(0.5);
    effect.set(AnyEffect::new(Sweep));
    ui.advance(0.0);
    let img = ui.render()?;
    assert_eq!(
        (img.pixel(42, 50), img.pixel(58, 50)),
        (BLUE, RED),
        "half swept, and applying it again keeps its time"
    );

    effect.set(AnyEffect::none());
    ui.run(0.1);
    assert!(!ui.is_animating());
    Ok(())
}

#[rouge_core::test]
fn effects_chain_in_order_before_the_mask() -> TestResult {
    let fade = Mask::linear_gradient(Point::new(0.0, 0.0), Point::new(1.0, 0.0));
    let (second, mask) = (
        signal(AnyEffect::new(ColorMatrix::invert())),
        signal(Some(fade)),
    );
    let mut ui = square(move |it| {
        let it = it.effect(ColorMatrix::grayscale()).effect(second);
        it.mask(mask)
    });
    let stats = ui.draw()?;
    assert_eq!(
        (stats.groups, stats.group_passes),
        (3, 3),
        "one stage per effect"
    );
    let img = ui.render()?;
    assert_near(
        img.pixel(40, 50),
        [203, 203, 203, 255],
        "gray then inverted, nearly opaque on the left",
    );
    assert_near(
        img.pixel(59, 50),
        [254, 254, 254, 255],
        "faded out on the right",
    );

    second.set(AnyEffect::none());
    mask.set(None);
    ui.advance(0.0);
    assert_near(
        ui.pixel(59, 50)?,
        [54, 54, 54, 255],
        "removing a stage restores the rest",
    );
    Ok(())
}

#[rouge_core::test]
fn a_fresh_outer_stage_keeps_its_inner_stage_cached() -> TestResult {
    let first = signal(AnyEffect::new(ColorMatrix::saturate(1.0)));
    let mut ui = square(move |it| it.effect(first).effect(ColorMatrix::invert()));
    assert_eq!(ui.draw()?.group_passes, 2);
    for _ in 0..3 {
        assert_eq!(ui.draw()?.group_passes, 0, "nothing changed");
    }
    first.set(AnyEffect::new(ColorMatrix::saturate(0.5)));
    assert_eq!(
        drawn(&mut ui)?.group_passes,
        1,
        "only the outer stage reads the changed effect"
    );
    Ok(())
}

#[rouge_core::test]
fn a_translucent_group_slides_fades_and_reuses_its_texture() -> TestResult {
    let (x, opacity) = (signal(0.0), signal(1.0));
    let mut ui = layer_at(10.0, 10.0, move |it| {
        let it = it.w(60.0).h(40.0).transition(LINEAR).child(overlapping());
        it.translate_x(move || x.get())
            .opacity(move || opacity.get())
    });
    opacity.set(0.5);
    ui.run(1.1);
    assert_eq!(ui.draw()?.group_passes, 1);

    x.set(20.0);
    opacity.set(0.8);
    for _ in 0..11 {
        ui.run(0.1);
        assert_eq!(ui.draw()?.group_passes, 0, "moved, not re-rendered");
    }
    assert!(!ui.is_animating());
    let img = ui.render()?;
    assert_eq!(img.pixel(20, 20), WHITE, "the red half left its old place");
    assert_near(img.pixel(35, 20), [255, 51, 51, 255], "red at 0.8");
    assert_near(img.pixel(70, 20), [51, 51, 255, 255], "blue on top");

    opacity.set(0.0);
    ui.run(1.1);
    assert_eq!(ui.draw()?.groups, 0, "hidden");
    opacity.set(0.5);
    ui.run(1.1);
    let stats = ui.draw()?;
    assert_eq!(
        (stats.groups, stats.group_passes),
        (1, 0),
        "shown again from the cache"
    );
    Ok(())
}

#[rouge_core::test]
fn masks_can_clip_to_the_rounded_shape_or_fade_radially() -> TestResult {
    let (radii, mask) = (signal(Corners::all(10.0)), signal(Some(Mask::shape())));
    let mut ui = square(move |it| it.rounded(move || radii.get()).mask(mask));
    assert_eq!((ui.pixel(50, 50)?, ui.pixel(41, 41)?), (RED, WHITE));

    let spot = Mask::radial_gradient(Point::new(0.5, 0.5), 0.5)
        .stops(0.5, 1.0)
        .invert();
    radii.set(Corners::ZERO);
    mask.set(Some(spot));
    ui.advance(0.0);
    assert_eq!(
        (ui.pixel(50, 50)?, ui.pixel(41, 41)?),
        (WHITE, RED),
        "inverted"
    );
    Ok(())
}

#[rouge_core::test]
fn blend_modes_mix_with_what_is_behind() -> TestResult {
    let blend = signal(None::<BlendMode>);
    let mut ui = stage(move || {
        let right = div()
            .absolute()
            .left(50.0)
            .top(0.0)
            .w(50.0)
            .h(100.0)
            .bg(Color::new(0.5, 0.5, 0.5, 1.0));
        let top = div()
            .absolute()
            .left(40.0)
            .top(40.0)
            .size(20.0)
            .bg(Color::new(1.0, 0.5, 0.0, 1.0))
            .blend(blend);
        div().size_full().bg(Color::WHITE).child(right).child(top)
    });
    let mut mixed = |mode: BlendMode| {
        blend.set(Some(mode));
        let stats = drawn(&mut ui)?;
        let img = ui.render()?;
        Ok::<_, Box<dyn Error>>(((img.pixel(45, 50), img.pixel(55, 50)), stats))
    };
    let ((on_white, on_gray), stats) = mixed(BlendMode::Multiply)?;
    assert_eq!(
        stats.backdrop_passes, 1,
        "reading the backdrop breaks the pass once"
    );
    assert_near(
        on_white,
        [255, 128, 0, 255],
        "multiplying by white changes nothing",
    );
    assert_near(on_gray, [128, 64, 0, 255], "multiplying by gray halves it");
    let ((on_white, on_gray), stats) = mixed(BlendMode::Difference)?;
    assert_eq!(
        (stats.backdrop_passes, stats.backdrops_reused),
        (0, 1),
        "the copy behind is still good"
    );
    assert_near(
        on_white,
        [0, 128, 255, 255],
        "difference from white inverts",
    );
    assert_near(on_gray, [128, 0, 128, 255], "difference from gray");
    let ((on_white, on_gray), _) = mixed(BlendMode::Screen)?;
    assert_near(
        on_white,
        [255, 255, 255, 255],
        "screen on white stays white",
    );
    assert_near(on_gray, [255, 191, 128, 255], "screen on gray lightens");
    Ok(())
}

#[rouge_core::test]
fn custom_effects_supply_their_own_shader_and_uniforms() -> TestResult {
    let x = signal(0.0);
    let mut ui = square(move |it| {
        let it = it.translate_x(move || x.get());
        it.effect(Stripes {
            period: 10.0,
            tint: Color::BLUE,
        })
    });
    let img = ui.render()?;
    assert_eq!(img.pixel(42, 50), RED, "the first stripe keeps the content");
    assert_eq!(
        img.pixel(47, 50),
        BLUE,
        "the second takes the uniform color"
    );
    assert_eq!(img.pixel(52, 50), RED);
    assert_eq!(img.pixel(47, 30), WHITE, "nothing outside the content");

    x.set(5.0);
    ui.advance(0.0);
    assert_eq!(ui.pixel(47, 50)?, RED, "local coordinates follow the layer");
    Ok(())
}

#[rouge_core::test]
fn an_animating_layer_and_its_follower_emit_no_commands() -> TestResult {
    let (mut ui, page) = page();
    let first = ui.draw()?;
    let total = ui.commands()?.len() as u32;
    assert_eq!(first.emitted, total, "the first frame is built whole");
    slide(&mut ui, &page)?;
    for _ in 0..4 {
        ui.run(0.1);
        assert_eq!(ui.draw()?.emitted, 0, "only the node table moves");
    }
    ui.run(1.0);
    assert_eq!(ui.draw()?.emitted, 0, "nor once it settles");
    Ok(())
}

#[rouge_core::test]
fn a_layer_draws_through_a_group_only_while_it_is_translucent() -> TestResult {
    let (mut ui, page) = page();
    ui.draw()?;
    let total = ui.commands()?.len();
    page.panel_opacity.set(0.0);
    let grouped = drawn(&mut ui)?.emitted;
    assert_eq!(ui.commands()?.len(), total + 1, "the panel is grouped");
    assert_eq!(grouped, 2, "only the panel and the root are built again");
    let hidden = ui.render()?;
    page.panel_opacity.set(0.5);
    assert_eq!(
        drawn(&mut ui)?.emitted,
        0,
        "fading in from zero builds nothing"
    );
    assert!(ui.render()? != hidden, "but shows the panel");
    page.panel_opacity.set(1.0);
    assert_eq!(
        drawn(&mut ui)?.emitted,
        1,
        "an opaque panel is drawn directly"
    );
    assert_eq!(ui.commands()?.len(), total);
    assert_eq!(ui.draw()?.emitted, 0, "and stays so");
    Ok(())
}

#[rouge_core::test]
fn retuning_an_effect_emits_no_commands_but_adding_or_removing_one_rebuilds() -> TestResult {
    let (effect, mask) = (signal(AnyEffect::none()), signal(None));
    let mut ui = square(move |it| it.effect(effect).mask(mask));
    ui.draw()?;
    assert_eq!(ui.draw()?.emitted, 0, "a settled scene emits nothing");

    effect.set(AnyEffect::new(stripes(Color::BLUE)));
    assert!(drawn(&mut ui)?.emitted > 0, "adding an effect rebuilds");
    assert_eq!(ui.pixel(47, 50)?, BLUE);

    effect.set(AnyEffect::new(stripes(Color::GREEN)));
    assert_eq!(
        drawn(&mut ui)?.emitted,
        0,
        "new parameters reuse the commands"
    );
    assert_eq!(ui.pixel(47, 50)?, GREEN, "but reach the pixels");

    mask.set(Some(Mask::shape()));
    assert!(drawn(&mut ui)?.emitted > 0, "another slot rebuilds");

    mask.set(None);
    effect.set(AnyEffect::none());
    assert!(drawn(&mut ui)?.emitted > 0, "removing effects rebuilds");
    assert_eq!(ui.pixel(47, 50)?, RED);
    Ok(())
}

#[rouge_core::test]
fn effects_and_glass_mutations_match_a_fresh_build() -> TestResult {
    retained_matches_fresh(&[
        ("add content effect on tile 5", |_, page| {
            page.tile5_effect.set(AnyEffect::new(stripes(Color::BLUE)));
            Ok(())
        }),
        ("retune content effect on tile 5", |_, page| {
            page.tile5_effect.set(AnyEffect::new(stripes(Color::GREEN)));
            Ok(())
        }),
        ("add blend mode on tile 6", |_, page| {
            page.tile6_blend.set(Some(BlendMode::Multiply));
            Ok(())
        }),
        ("retune blend mode on tile 6", |_, page| {
            page.tile6_blend.set(Some(BlendMode::Screen));
            Ok(())
        }),
        ("remove blend mode on tile 6", |_, page| {
            page.tile6_blend.set(None);
            Ok(())
        }),
        ("remove content effect on tile 5", |_, page| {
            page.tile5_effect.set(AnyEffect::none());
            Ok(())
        }),
        ("show glass over panel", |_, page| {
            page.glass.set(true);
            Ok(())
        }),
        ("recolor tile 5 under glass to green", |_, page| {
            page.tile5_color.set(Color::GREEN);
            Ok(())
        }),
        ("recolor tile 5 under glass to blue", |_, page| {
            page.tile5_color.set(Color::BLUE);
            Ok(())
        }),
        ("scroll rows beside glass", |_, page| {
            page.scroll.scroll_to(Point::new(0.0, 60.0));
            Ok(())
        }),
        ("recolor tile 10 under glass to black", |_, page| {
            page.tile10_color.set(Color::BLACK);
            Ok(())
        }),
        ("hide glass", |_, page| {
            page.glass.set(false);
            Ok(())
        }),
        ("recolor tile 5 without glass", |_, page| {
            page.tile5_color.set(Color::GREEN);
            Ok(())
        }),
        ("show glass again", |_, page| {
            page.glass.set(true);
            Ok(())
        }),
    ])
}

#[rouge_core::test]
fn motion_scroll_and_follower_mutations_match_a_fresh_build() -> TestResult {
    retained_matches_fresh(&[
        ("move leader up", |_, page| {
            page.mover_y.set(-30.0);
            Ok(())
        }),
        ("slide leader", slide),
        ("advance mid-slide", later),
        ("nudge panel", |_, page| {
            page.panel_x.set(4.0);
            Ok(())
        }),
        ("settle slide", |ui, _| {
            ui.run(1.0);
            Ok(())
        }),
        ("relink follower above", |_, page| {
            page.follower_y.set(-12.0);
            Ok(())
        }),
        ("relink follower below", |_, page| {
            page.follower_y.set(22.0);
            Ok(())
        }),
        ("scroll rows to 60", |_, page| {
            page.scroll.scroll_to(Point::new(0.0, 60.0));
            Ok(())
        }),
        ("scroll rows to 260", |_, page| {
            page.scroll.scroll_to(Point::new(0.0, 260.0));
            Ok(())
        }),
        ("scroll rows back to 0", |_, page| {
            page.scroll.scroll_to(Point::ZERO);
            Ok(())
        }),
        ("fling scroller", fling),
        ("advance mid-fling 1", later),
        ("advance mid-fling 2", later),
        ("start offscreen spin on last row", |_, page| {
            page.spin_last_row.set(true);
            Ok(())
        }),
        ("advance while spinner offscreen", later),
        ("scroll spinner into view", |_, page| {
            page.scroll.scroll_to(Point::new(0.0, 300.0));
            Ok(())
        }),
        ("advance while spinner visible", later),
    ])
}

#[rouge_core::test]
fn tree_structure_and_exit_mutations_match_a_fresh_build() -> TestResult {
    retained_matches_fresh(&[
        ("widen tile 5 content", |_, page| {
            page.tile5_mode.set(TileMode::Wide);
            Ok(())
        }),
        ("empty tile 5 content", |_, page| {
            page.tile5_mode.set(TileMode::Empty);
            Ok(())
        }),
        ("widen row 0 content", |_, page| {
            page.row0_wide.set(true);
            Ok(())
        }),
        ("add tile to panel", add_tile),
        ("reverse panel tiles", |_, page| {
            page.tiles.update(|tiles| tiles.reverse());
            Ok(())
        }),
        ("remove tile 3", |_, page| {
            page.tiles.update(|tiles| tiles.retain(|id| *id != 3));
            Ok(())
        }),
        ("reparent tile 0 to root", |_, page| {
            page.tile0_on_root.set(true);
            page.tiles.update(|tiles| tiles.retain(|id| *id != 0));
            Ok(())
        }),
        ("reparent tile 0 back to panel", |_, page| {
            page.tile0_on_root.set(false);
            page.tiles.update(|tiles| tiles.insert(0, 0));
            Ok(())
        }),
        ("exit tile 0", |_, page| {
            page.tiles.update(|tiles| tiles.retain(|id| *id != 0));
            Ok(())
        }),
        ("advance mid-exit", |ui, _| {
            ui.run(0.5);
            Ok(())
        }),
        ("advance past exit", |ui, _| {
            ui.run(0.6);
            Ok(())
        }),
        ("add tile while follower tracks slide", add_tile),
        ("slide leader after panel rebuild", slide),
        ("advance mid-slide with follower", later),
        ("fade tile 2 mid-slide", |_, page| {
            page.tile2_opacity.set(0.5);
            Ok(())
        }),
        ("advance after tile 2 fade", later),
    ])
}

#[rouge_core::test]
fn viewport_clip_and_recovery_mutations_match_a_fresh_build() -> TestResult {
    retained_matches_fresh(&[
        ("fade panel to 0.5", |_, page| {
            page.panel_opacity.set(0.5);
            Ok(())
        }),
        ("fade panel to 0.0", |_, page| {
            page.panel_opacity.set(0.0);
            Ok(())
        }),
        ("restore panel opacity", |_, page| {
            page.panel_opacity.set(1.0);
            Ok(())
        }),
        ("clip scroller tightly", |_, page| {
            page.tight_scroll_clip.set(true);
            Ok(())
        }),
        ("clip grouped panel to empty corner", |_, page| {
            page.panel_opacity.set(0.5);
            page.panel_clipped.set(true);
            Ok(())
        }),
        ("refill clipped panel", |_, page| {
            page.panel_clipped.set(false);
            Ok(())
        }),
        ("resize window to 80x60", |ui, _| {
            let scale = ui.scale();
            ui.resize((80, 60), scale);
            Ok(())
        }),
        ("rescale window to 2x", |ui, _| {
            let size = ui.pixel_size();
            ui.resize(size, 2.0);
            Ok(())
        }),
        ("rescale window to 1x", |ui, _| {
            let size = ui.pixel_size();
            ui.resize(size, 1.0);
            Ok(())
        }),
        ("slide before trim", slide),
        ("trim renderer caches", |ui, _| {
            ui.trim_memory()?;
            ui.run(0.1);
            Ok(())
        }),
        ("reconnect gpu", |ui, _| {
            ui.reconnect_gpu()?;
            ui.run(0.1);
            Ok(())
        }),
    ])
}

#[rouge_core::test]
fn flinging_a_scroller_of_promoted_rows_emits_nothing_and_does_no_layout_or_paint() -> TestResult {
    let mut ui = TestUi::new(|| {
        let rows = (0..200).map(|index| {
            let color = if index % 2 == 0 {
                Color::RED
            } else {
                Color::BLUE
            };
            div().h(20.0).flex_shrink(0.0).bg(color).layer()
        });
        scroll().size_full().flex().col().children(rows)
    });
    ui.draw()?;
    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.flick(Point::new(0.0, -40.0), 0.05);
    ui.draw()?;
    let before = ui.render()?;
    for _ in 0..5 {
        let (_, work) = ui.measure(|ui| ui.advance(0.016))?;
        work.at_most(&[("layouts", 0), ("paints", 0), ("render.emitted", 0)])?;
    }
    assert!(ui.render()? != before, "the rows kept moving");
    Ok(())
}

#[rouge_core::test]
fn fading_a_container_of_promoted_children_copies_their_commands_into_its_group() -> TestResult {
    let faded = signal(false);
    let mut ui = TestUi::new(move || {
        let tiles = (0..50).map(|index| {
            let x = (index % 10) as f32 * 8.0;
            let y = (index / 10) as f32 * 8.0;
            div()
                .absolute()
                .left(x)
                .top(y)
                .size(12.0)
                .bg(Color::RED)
                .layer()
        });
        let opacity = move || if faded.get() { 0.2 } else { 1.0 };
        div()
            .size_full()
            .opacity(opacity)
            .transition(LINEAR)
            .children(tiles)
    });
    let before = ui.commands()?.len();
    let ((), start) = ui.measure(|ui| {
        faded.set(true);
        ui.advance(0.1);
    })?;
    assert_eq!(
        ui.commands()?.len(),
        before + 1,
        "the container draws through a group"
    );
    start.at_most(&[("render.emitted", 1)])?;
    let mut images = vec![ui.render()?];
    for _ in 0..3 {
        let (_, work) = ui.measure(|ui| ui.advance(0.1))?;
        work.at_most(&[("layouts", 0), ("paints", 0), ("render.emitted", 0)])?;
        images.push(ui.render()?);
    }
    assert!(images[0] != images[3], "while it fades");
    Ok(())
}

#[rouge_core::test]
fn lifting_one_child_among_many_promoted_rows_builds_only_its_branch() -> TestResult {
    let lifted = signal(false);
    let rows = move || {
        let rows = (0..120).map(move |index| {
            let mark = div()
                .size(8.0)
                .bg(Color::BLACK)
                .translate_x(move || if lifted.get() && index == 3 { 6.0 } else { 0.0 })
                .transition(LINEAR);
            let color = if index % 2 == 0 {
                Color::RED
            } else {
                Color::BLUE
            };
            div().h(20.0).flex_shrink(0.0).bg(color).child(mark).layer()
        });
        scroll().size_full().flex().col().children(rows)
    };
    let mut ui = TestUi::new(rows);
    let before = ui.commands()?.len();
    let ((), lift) = ui.measure(|ui| {
        lifted.set(true);
        ui.advance(0.05);
    })?;
    assert!(ui.commands()?.len() > before, "the mark has its own layer");
    lift.at_most(&[("render.emitted", 8)])?;
    ui.advance(1.0);
    let ((), settle) = ui.measure(|ui| {
        lifted.set(false);
        ui.advance(1.0);
    })?;
    settle.at_most(&[("render.emitted", 8)])?;
    assert_eq!(ui.commands()?.len(), before, "and gives it up at rest");
    let mut fresh = TestUi::new(rows);
    assert!(
        ui.render()? == fresh.render()?,
        "the rows match a fresh frame"
    );
    Ok(())
}

fn overlapping() -> Div {
    div()
        .size_full()
        .child(
            div()
                .absolute()
                .left(0.0)
                .top(0.0)
                .size(40.0)
                .bg(Color::RED),
        )
        .child(
            div()
                .absolute()
                .left(20.0)
                .top(0.0)
                .size(40.0)
                .bg(Color::BLUE),
        )
}

struct Sweep;

impl ShaderEffect for Sweep {
    const WGSL: &'static str = "
        fn effect(in: EffectInput) -> vec4<f32> {
            let swept = step(in.uv.x, param(0).x);
            return mix(sample_content(in.local), vec4<f32>(0.0, 0.0, 1.0, 1.0), swept);
        }
    ";
    const INPUTS: Inputs = Inputs::CONTENT;
    const CLOCK: Option<usize> = Some(0);
}

struct Stripes {
    period: f32,
    tint: Color,
}

impl ShaderEffect for Stripes {
    const WGSL: &'static str = "
        fn effect(in: EffectInput) -> vec4<f32> {
            let content = sample_content(in.local);
            let odd = floor(in.local.x * 2.0 / param(0).x) % 2.0;
            return mix(content, param(1) * content.a, odd);
        }
    ";
    const INPUTS: Inputs = Inputs::CONTENT;

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        uniforms[0] = self.period;
        uniforms[4..8].copy_from_slice(&self.tint.to_array());
    }
}

fn stripes(tint: Color) -> Stripes {
    Stripes { period: 10.0, tint }
}

const TILES: usize = 16;
const ROWS: usize = 8;

type Step = (&'static str, fn(&mut TestUi, &Page) -> TestResult);

#[derive(Clone, Copy, PartialEq)]
enum TileMode {
    Normal,
    Wide,
    Empty,
}

#[derive(Clone, Copy)]
struct Page {
    scroll: ScrollHandle,
    tiles: Signal<Vec<usize>>,
    next_tile: Signal<usize>,
    tile5_effect: Signal<AnyEffect>,
    tile6_blend: Signal<Option<BlendMode>>,
    tile5_color: Signal<Color>,
    tile10_color: Signal<Color>,
    tile5_mode: Signal<TileMode>,
    tile2_opacity: Signal<f32>,
    tile0_on_root: Signal<bool>,
    row0_wide: Signal<bool>,
    spin_last_row: Signal<bool>,
    mover_x: Signal<f32>,
    mover_y: Signal<f32>,
    follower_y: Signal<f32>,
    panel_x: Signal<f32>,
    panel_opacity: Signal<f32>,
    panel_clipped: Signal<bool>,
    tight_scroll_clip: Signal<bool>,
    glass: Signal<bool>,
}

fn page() -> (TestUi, Page) {
    let page = Page {
        scroll: scroll_handle(),
        tiles: signal((0..TILES).collect()),
        next_tile: signal(TILES),
        tile5_effect: signal(AnyEffect::none()),
        tile6_blend: signal(None),
        tile5_color: signal(Color::BLUE),
        tile10_color: signal(Color::BLUE),
        tile5_mode: signal(TileMode::Normal),
        tile2_opacity: signal(1.0),
        tile0_on_root: signal(false),
        row0_wide: signal(false),
        spin_last_row: signal(false),
        mover_x: signal(0.0),
        mover_y: signal(0.0),
        follower_y: signal(22.0),
        panel_x: signal(0.0),
        panel_opacity: signal(1.0),
        panel_clipped: signal(false),
        tight_scroll_clip: signal(false),
        glass: signal(false),
    };
    let leader = anchor();
    let ui = stage(move || {
        let tile_view = move |item: ReadSignal<usize>| {
            let id = item.get_untracked();
            let (x, y) = if id < TILES {
                ((id % 4) as f32 * 12.0, (id / 4) as f32 * 12.0)
            } else {
                (36.0, 36.0)
            };
            let body = move || {
                let top_color = match id {
                    5 => page.tile5_color.get(),
                    10 => page.tile10_color.get(),
                    _ => Color::BLUE,
                };
                let mode = if id == 5 {
                    page.tile5_mode.get()
                } else {
                    TileMode::Normal
                };
                match mode {
                    TileMode::Normal => div()
                        .size_full()
                        .child(div().w(10.0).h(6.0).bg(top_color))
                        .child(
                            div()
                                .absolute()
                                .left(0.0)
                                .top(4.0)
                                .w(10.0)
                                .h(6.0)
                                .bg(Color::RED),
                        ),
                    TileMode::Wide => div().size(30.0).bg(Color::GREEN),
                    TileMode::Empty => div(),
                }
            };
            let mut node = div()
                .absolute()
                .left(x)
                .top(y)
                .size(10.0)
                .layer()
                .child(show(
                    move || id != 5 || page.tile5_mode.get() != TileMode::Empty,
                    body,
                ));
            if id == 5 {
                node = node.effect(page.tile5_effect);
            }
            if id == 6 {
                node = node.blend(page.tile6_blend);
            }
            if id == 2 {
                node = node.opacity(move || page.tile2_opacity.get());
            }
            node
        };
        let tiles = each(move || page.tiles.get(), |id| *id, tile_view)
            .exit(Pose::new().opacity(0.0).translate_x(20.0), LINEAR);
        let panel = div()
            .absolute()
            .left(0.0)
            .top(0.0)
            .size(48.0)
            .layer()
            .translate_x(move || page.panel_x.get())
            .opacity(move || page.panel_opacity.get())
            .when(
                move || page.panel_clipped.get(),
                |style| style.left(60.0).top(60.0).size(10.0).overflow_hidden(),
            )
            .child(tiles);

        let rows = (0..ROWS).map(move |index| {
            let is_last = index == ROWS - 1;
            let spin = spin().duration(1.0).repeat();
            let base = div()
                .absolute()
                .left(0.0)
                .top(index as f32 * 50.0)
                .w(move || {
                    if index == 0 && page.row0_wide.get() {
                        60.0
                    } else {
                        50.0
                    }
                })
                .h(move || {
                    if index == 0 && page.row0_wide.get() {
                        30.0
                    } else {
                        20.0
                    }
                })
                .bg(Color::GREEN)
                .layer();
            if is_last {
                div()
                    .size_full()
                    .child(show(
                        move || !page.spin_last_row.get(),
                        move || {
                            div()
                                .absolute()
                                .left(0.0)
                                .top(index as f32 * 50.0)
                                .w(50.0)
                                .h(20.0)
                                .bg(Color::GREEN)
                                .layer()
                        },
                    ))
                    .child(show(
                        move || page.spin_last_row.get(),
                        move || {
                            div()
                                .absolute()
                                .left(0.0)
                                .top(index as f32 * 50.0)
                                .w(50.0)
                                .h(20.0)
                                .bg(Color::GREEN)
                                .animate(spin.clone())
                        },
                    ))
            } else {
                base
            }
        });
        let scroller = scroll()
            .absolute()
            .left(50.0)
            .top(move || {
                if page.tight_scroll_clip.get() {
                    20.0
                } else {
                    0.0
                }
            })
            .w(50.0)
            .h(move || {
                if page.tight_scroll_clip.get() {
                    40.0
                } else {
                    100.0
                }
            })
            .scroll_handle(page.scroll)
            .child(div().w(50.0).h(400.0).children(rows));

        let mover = div()
            .absolute()
            .left(0.0)
            .top(60.0)
            .size(20.0)
            .bg(Color::RED)
            .layer()
            .anchor(leader)
            .translate_x(move || page.mover_x.get())
            .translate_y(move || page.mover_y.get())
            .transition(LINEAR);

        let follower = div()
            .absolute()
            .left(0.0)
            .top(0.0)
            .w(20.0)
            .h(10.0)
            .bg(Color::BLACK)
            .linked(leader, move || Link::Offset {
                x: 0.0,
                y: page.follower_y.get(),
                within: None,
            });

        let reparented = show(
            move || page.tile0_on_root.get(),
            || {
                div()
                    .absolute()
                    .left(0.0)
                    .top(0.0)
                    .size(10.0)
                    .bg(Color::BLUE)
                    .layer()
            },
        );

        let glass = show(
            move || page.glass.get(),
            || {
                div()
                    .absolute()
                    .left(2.0)
                    .top(2.0)
                    .size(44.0)
                    .backdrop(Glass::frosted(2.0))
            },
        );

        div()
            .size_full()
            .bg(Color::WHITE)
            .child(panel)
            .child(scroller)
            .child(mover)
            .child(follower)
            .child(reparented)
            .child(glass)
    });
    (ui, page)
}

fn slide(_: &mut TestUi, page: &Page) -> TestResult {
    page.mover_x.set(30.0);
    Ok(())
}

fn add_tile(_: &mut TestUi, page: &Page) -> TestResult {
    let id = page.next_tile.get_untracked();
    page.next_tile.set(id + 1);
    page.tiles.update(|tiles| tiles.push(id));
    Ok(())
}

fn later(ui: &mut TestUi, _: &Page) -> TestResult {
    ui.run(0.2);
    Ok(())
}

fn fling(ui: &mut TestUi, _: &Page) -> TestResult {
    ui.pointer_moved(Point::new(75.0, 50.0));
    ui.scroll_drag(Point::new(0.0, -30.0));
    ui.advance(0.02);
    ui.scroll_drag(Point::new(0.0, -30.0));
    ui.scroll_release();
    Ok(())
}

#[track_caller]
fn retained_matches_fresh(steps: &[Step]) -> TestResult {
    let (mut retained, state) = page();
    let mut before = retained.render()?;
    let mut changed = false;
    for (index, &(name, step)) in steps.iter().enumerate() {
        step(&mut retained, &state)?;
        retained.advance(0.0);
        let kept = retained.commands()?;
        let (mut fresh, same) = page();
        for &(_, replay) in &steps[..=index] {
            replay(&mut fresh, &same)?;
            fresh.advance(0.0);
        }
        let built = fresh.commands()?;
        assert_eq!(
            shape(&kept),
            shape(&built),
            "the scene after step {index} ({name})"
        );
        let image = retained.render()?;
        assert!(
            image == fresh.render()?,
            "the pixels after step {index} ({name})"
        );
        changed |= image != before;
        before = image;
    }
    assert!(changed, "the steps changed nothing");
    Ok(())
}

#[derive(Debug, PartialEq)]
enum CommandShape {
    Draw {
        node: u32,
        list: bool,
        backdrop: Option<u32>,
    },
    Group {
        node: u32,
        effect: Option<u32>,
        len: u32,
    },
    Surface {
        node: u32,
    },
}

fn shape(commands: &[Command]) -> Vec<CommandShape> {
    commands
        .iter()
        .map(|command| match command {
            Command::Draw(draw) => CommandShape::Draw {
                node: draw.node,
                list: draw.list.is_some(),
                backdrop: draw.backdrop,
            },
            Command::Group(group) => CommandShape::Group {
                node: group.node,
                effect: group.effect,
                len: group.len,
            },
            Command::Surface(surface) => CommandShape::Surface { node: surface.node },
        })
        .collect()
}

fn stage<T: View>(view: impl FnOnce() -> T) -> TestUi {
    TestUiBuilder::default().size(100.0, 100.0).build(view)
}

fn layer_at(x: f32, y: f32, style: impl FnOnce(Div) -> Div) -> TestUi {
    stage(move || {
        let layer = div().absolute().left(x).top(y).size(20.0).layer();
        div()
            .size_full()
            .bg(Color::WHITE)
            .layer()
            .child(style(layer))
    })
}

fn square(style: impl FnOnce(Div) -> Div) -> TestUi {
    layer_at(40.0, 40.0, |it| style(it.bg(Color::RED)))
}

fn drawn(ui: &mut TestUi) -> Result<RenderStats, TestError> {
    ui.advance(0.0);
    ui.draw()
}
