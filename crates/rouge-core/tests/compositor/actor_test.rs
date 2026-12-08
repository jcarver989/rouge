use crate::common::spin;
use rouge_core::testing::{BLUE, LINEAR, TestResult};
use rouge_core::{
    AnyEffect, Blur, Color, CompositorActor, CompositorEvent, Credit, Div, Frame, Glass, Keyframes,
    Message, Pacing, Path, Point, Size, Styled, Ui, View, Warmup, WindowConfig, WindowId, canvas,
    div, motion, show, surface,
};
use rouge_reactive::{Signal, signal};
use rouge_render::headless::{Image, assert_near, headless_gpu};
use rouge_render::testing::{Pattern, RecordingPresenter, TestSurface};
use rouge_render::{
    GpuError, Handoff, Presenting, RenderMemory, RenderStats, Surfaces, Target, TextureFormat,
};
use std::error::Error;
use std::mem::take;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

const WINDOW: WindowId = WindowId(0);

const CONFIG: WindowConfig = WindowConfig {
    interval: Duration::from_millis(10),
    visible: true,
    pacing: Pacing::Compositor,
};

#[rouge_core::test]
fn removing_an_animating_subtree_leaves_the_compositor_nothing_to_wake_for() -> TestResult {
    let mounted = signal(true);
    let mut stage = ActorHarness::open(move || {
        let spin = Keyframes::new()
            .at(0.0, |pose| pose.rotate(0.0))
            .at(1.0, |pose| pose.rotate(90.0))
            .duration(0.4)
            .repeat();
        div().size_full().bg(Color::WHITE).child(show(
            move || mounted.get(),
            move || {
                div()
                    .size(20.0)
                    .bg(Color::RED)
                    .transition(LINEAR)
                    .animate(spin.clone())
            },
        ))
    })?;
    stage.frame(0.0);
    assert!(stage.ui.is_animating());
    assert!(stage.actor.next_wake(0.1).is_some(), "the spin loops");

    mounted.set(false);
    stage.sync();
    stage.frame(0.2);
    assert!(!stage.ui.is_animating());
    assert_eq!(stage.actor.next_wake(0.25), None, "nothing is left to wake");
    Ok(())
}

#[rouge_core::test]
fn a_commit_is_acknowledged_once_it_is_presented() -> TestResult {
    let mut stage = ActorHarness::open(div)?;
    assert_eq!(
        stage.presented(),
        0,
        "nothing is acknowledged before a present"
    );
    stage.frame(0.0);
    assert_eq!(stage.presented(), 1);
    assert_eq!(stage.actor.next_wake(0.0), None, "idle once acknowledged");
    Ok(())
}

#[rouge_core::test]
fn a_compositor_only_animation_sends_nothing_back() -> TestResult {
    let (mut stage, _) = sliding()?;
    stage.frame(0.0);
    assert_eq!(stage.presented(), 1);
    for step in 1..=9 {
        let now = f64::from(step) * 0.1;
        assert!(
            stage.actor.next_wake(now).is_some(),
            "still animating at {now}"
        );
        stage.frame(now);
    }
    assert_eq!(
        stage.presented(),
        0,
        "no message while the UI is not watching"
    );
    assert!(
        stage.actor.next_wake(1.5).is_some(),
        "the settled pose is still to be shown"
    );
    stage.frame(1.5);
    assert_eq!(
        stage.actor.next_wake(1.6),
        None,
        "and then the compositor idles"
    );
    Ok(())
}

#[rouge_core::test]
fn a_layer_that_animates_again_after_settling_wakes_the_compositor_again() -> TestResult {
    let (mut stage, offset) = sliding()?;
    stage.frame(0.0);
    stage.frame(1.5);
    assert_eq!(stage.actor.next_wake(1.6), None);
    stage.run(2.0);
    offset.set(Point::new(80.0, 0.0));
    stage.sync();
    stage.frame(2.0);
    assert!(
        stage.actor.next_wake(2.1).is_some(),
        "the second slide is still running"
    );
    Ok(())
}

#[rouge_core::test]
fn a_motion_that_animates_again_after_settling_wakes_the_compositor_again() -> TestResult {
    let slot = signal(None);
    let mut stage = ActorHarness::open(move || {
        let x = motion(0.0);
        slot.set(Some(x));
        div()
            .size_full()
            .bg(Color::WHITE)
            .child(div().size(20.0).bg(Color::RED).translate_x(x))
    })?;
    let x = slot.get_untracked().ok_or("motion created")?;
    drop(x.animate_to(40.0, LINEAR));
    stage.sync();
    stage.frame(0.0);
    stage.frame(1.5);
    assert_eq!(stage.actor.next_wake(1.6), None);
    stage.run(2.0);
    drop(x.animate_to(80.0, LINEAR));
    stage.sync();
    stage.frame(2.0);
    assert!(
        stage.actor.next_wake(2.1).is_some(),
        "the second motion is still running"
    );
    Ok(())
}

#[rouge_core::test]
fn a_held_keyframe_wakes_the_compositor_only_when_its_pose_changes() -> TestResult {
    let mut stage = stepping(
        Keyframes::new()
            .at(0.0, |pose| pose.translate_x(0.0))
            .at(0.5, |pose| pose.translate_x(0.0))
            .at(0.5, |pose| pose.translate_x(10.0))
            .at(1.0, |pose| pose.translate_x(10.0)),
    )?;
    assert_wakes_at(&mut stage, 0.1, 0.5);
    stage.frame(0.5);
    assert_wakes_at(&mut stage, 0.6, 1.0);
    Ok(())
}

#[rouge_core::test]
fn a_held_keyframe_starting_with_a_jump_wakes_at_each_repeat() -> TestResult {
    let mut stage = stepping(
        Keyframes::new()
            .at(0.0, |pose| pose.translate_x(20.0))
            .at(0.0, |pose| pose.translate_x(0.0))
            .at(0.5, |pose| pose.translate_x(0.0))
            .at(0.5, |pose| pose.translate_x(10.0))
            .at(1.0, |pose| pose.translate_x(10.0)),
    )?;
    assert_wakes_at(&mut stage, 0.1, 0.5);
    stage.frame(0.5);
    assert_wakes_at(&mut stage, 0.6, 1.0);
    stage.frame(1.0);
    assert_wakes_at(&mut stage, 1.1, 1.5);
    Ok(())
}

#[rouge_core::test]
fn a_frame_presented_during_a_step_is_followed_by_one_showing_where_it_settled() -> TestResult {
    let mut stage = stepping(
        Keyframes::new()
            .at(0.0, |pose| pose.translate_x(0.0))
            .at(0.49, |pose| pose.translate_x(0.0))
            .at(0.5, |pose| pose.translate_x(10.0))
            .at(1.0, |pose| pose.translate_x(10.0)),
    )?;
    stage.frame(0.495);
    let wake = stage.actor.next_wake(0.6);
    assert!(
        wake.is_some_and(|wake| wake <= 0.6),
        "the settled step is still to be shown, not at {wake:?}"
    );
    stage.frame(0.6);
    assert_wakes_at(&mut stage, 0.7, 1.0);
    Ok(())
}

#[rouge_core::test]
fn an_interpolated_keyframe_wakes_the_compositor_every_frame() -> TestResult {
    let mut stage = stepping(
        Keyframes::new()
            .at(0.0, |pose| pose.translate_x(0.0))
            .at(1.0, |pose| pose.translate_x(10.0)),
    )?;
    let wake = stage.actor.next_wake(0.1);
    assert!(
        wake.is_some_and(|wake| wake <= 0.1),
        "a frame is due at once, not {wake:?}"
    );
    Ok(())
}

#[rouge_core::test]
fn an_empty_commit_asks_for_a_frame_and_is_answered_after_the_next_present() -> TestResult {
    let (mut stage, _) = sliding()?;
    stage.frame(0.0);
    stage.presented();
    stage.sync();
    assert_eq!(stage.presented(), 0);
    stage.frame(0.05);
    assert_eq!(stage.presented(), 1);
    Ok(())
}

#[rouge_core::test]
fn a_hidden_window_answers_every_commit_at_once_and_draws_them_when_shown() -> TestResult {
    let (offset, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    stage.show(false);
    offset.set(Point::new(50.0, 0.0));
    stage.sync();
    stage.sync();
    assert_eq!(
        stage.acknowledged(),
        [(2, (100, 100), false), (3, (100, 100), false)],
        "nothing will be presented, so each is answered now"
    );
    assert!(stage.credit.available(), "no credit is stranded");
    assert_eq!(stage.actor.next_wake(0.1), None, "nothing is drawn");
    stage.handed();
    stage.show(true);
    assert_eq!(
        stage.actor.next_wake(0.2),
        Some(0.2),
        "what it missed is due"
    );
    stage.frame(0.2);
    assert_near(stage.pixel(60, 10)?, [255, 0, 0, 255], "moved square");
    assert_eq!(stage.handed(), [false]);
    assert_eq!(stage.presented(), 0, "and nothing is answered twice");
    Ok(())
}

#[rouge_core::test]
fn closing_a_window_reports_it() -> TestResult {
    let mut stage = ActorHarness::open(div)?;
    stage.actor.handle(Message::Close(WINDOW));
    let closed = stage.actor.events().last();
    assert_eq!(closed, Some((WINDOW, CompositorEvent::Closed)));
    Ok(())
}

#[rouge_core::test]
fn a_detached_window_drops_its_target_and_acknowledges_changes_at_once() -> TestResult {
    let (offset, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    assert!(stage.detach(), "the release is confirmed");
    assert!(stage.actor.image(WINDOW).is_none(), "the target is gone");
    assert!(
        stage.detach(),
        "and confirmed again with nothing left to drop"
    );
    offset.set(Point::new(5.0, 0.0));
    stage.sync();
    assert_eq!(
        stage.presented(),
        1,
        "nothing will be presented, so it is acknowledged now"
    );
    assert_eq!(stage.actor.next_wake(0.1), None, "nothing to draw into");
    Ok(())
}

#[rouge_core::test]
fn an_attached_target_shows_what_was_committed_while_detached() -> TestResult {
    let (offset, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    assert!(stage.detach(), "the release is confirmed");
    offset.set(Point::new(50.0, 0.0));
    stage.sync();
    stage.attach();
    assert!(
        stage.actor.next_wake(0.1).is_some(),
        "the new target is still to be drawn"
    );
    stage.frame(0.1);
    assert_near(stage.pixel(60, 10)?, [255, 0, 0, 255], "moved square");
    assert_eq!(stage.actor.next_wake(0.2), None, "and then it idles");
    Ok(())
}

#[rouge_core::test]
fn an_idle_compositor_warms_one_pipeline_per_turn_after_the_first_frame() -> TestResult {
    let backdrop = signal(AnyEffect::none());
    let (_, view) = square(move |it| it.backdrop(backdrop));
    let mut stage = ActorHarness::builder()
        .warm(Warmup::builtin())
        .build(view)?;
    stage.frame(0.0);
    assert_eq!(stage.presented(), 1, "the first frame does not wait");

    let mut turns = 0;
    while stage.actor.next_wake(1.0) == Some(1.0) && turns < 20 {
        stage.frame(1.0);
        turns += 1;
    }
    assert_eq!(turns, 5, "one per built-in shader");
    assert_eq!(stage.actor.next_wake(1.0), None, "and then it idles");

    backdrop.set(AnyEffect::new(Glass::new()));
    assert_eq!(stage.draw().pipelines_created, 0);
    Ok(())
}

#[rouge_core::test]
fn an_idle_compositor_wakes_to_free_what_the_last_frame_left_unused() -> TestResult {
    let opacity = signal(1.0);
    let (_, view) = square(move |it| it.rasterize().opacity(move || opacity.get()));
    let mut stage = ActorHarness::open(view)?;
    assert_eq!(stage.draw().groups, 1);
    opacity.set(0.0);
    stage.run(1.0);
    assert_eq!(stage.draw().groups, 0, "hidden");
    let held = stage.memory()?;
    assert!(held.groups > 0, "kept in case it comes back");
    stage.presented();

    assert_eq!(
        stage.actor.next_wake(1.0),
        Some(10.0),
        "ten seconds after it was last drawn"
    );
    stage.frame(10.0);
    let freed = stage.memory()?;
    assert_eq!(
        (freed.groups, freed.scene),
        (0, held.scene),
        "freed without drawing a frame"
    );
    assert_eq!(stage.presented(), 0);
    assert_eq!(stage.actor.next_wake(10.0), None, "and then it idles");
    Ok(())
}

#[rouge_core::test]
fn a_memory_warning_frees_every_cache_and_the_next_frame_redraws_in_full() -> TestResult {
    let mut stage = ActorHarness::open(square(Div::rasterize).1)?;
    stage.draw();
    let (first, held) = (stage.image()?, stage.memory()?);
    assert!(held.groups > 0 && held.scene > 0, "{held:?}");

    stage.send(Message::Trim(WINDOW));
    let trimmed = stage.memory()?;
    assert_eq!((trimmed.groups, trimmed.scene), (0, 0));
    assert!(trimmed.total() < held.total(), "{trimmed:?}");

    let stats = stage.draw();
    assert_eq!(
        (stats.group_passes, stats.damaged),
        (1, 100 * 100),
        "everything is drawn again"
    );
    assert!(stage.image()?.pixels == first.pixels, "and looks the same");
    Ok(())
}

#[rouge_core::test]
fn a_hidden_window_keeps_its_caches_and_a_detached_one_frees_them() -> TestResult {
    let mut hidden = ActorHarness::open(square(Div::rasterize).1)?;
    hidden.draw();
    let shown = hidden.memory()?;
    hidden.show(false);
    assert_eq!(hidden.memory()?, shown, "ready for when it is shown again");

    let mut detached = ActorHarness::open(square(Div::rasterize).1)?;
    detached.draw();
    detached.detach();
    let memory = detached.memory()?;
    assert_eq!((memory.groups, memory.scene), (0, 0), "detached");
    Ok(())
}

#[rouge_core::test]
fn a_resize_while_detached_applies_when_a_target_attaches() -> TestResult {
    let mut stage = ActorHarness::open(div)?.shown();
    assert!(stage.detach(), "the release is confirmed");
    stage.resize(120, 80);
    assert_eq!(stage.acknowledged(), [(2, (120, 80), false)]);
    stage.attach();
    stage.frame(0.1);
    let image = stage.image()?;
    assert_eq!((image.width, image.height), (120, 80));
    Ok(())
}

#[rouge_core::test]
fn a_hidden_window_acknowledges_a_resize_without_drawing_it() -> TestResult {
    let mut stage = ActorHarness::open(div)?.shown();
    stage.show(false);
    stage.resize(120, 80);
    assert_eq!(stage.acknowledged(), [(2, (120, 80), false)]);
    Ok(())
}

#[rouge_core::test]
fn a_frame_that_draws_nothing_does_not_reach_the_presenter() -> TestResult {
    let mut stage = ActorHarness::open(div)?.shown();
    stage.sync();
    stage.frame(0.05);
    assert_eq!(stage.handed(), [] as [bool; 0]);
    assert_eq!(stage.presented(), 1, "the commit is still acknowledged");
    Ok(())
}

#[rouge_core::test]
fn an_explicit_redraw_hands_off_an_unchanged_frame_before_replying() -> TestResult {
    let mut stage = ActorHarness::open(div)?.shown();
    assert_eq!(stage.actor.next_wake(0.1), None);
    assert!(stage.redraw(0.1));
    assert_eq!(stage.handed().len(), 1);
    assert_eq!(stage.actor.next_wake(0.1), None);
    assert!(stage.detach());
    assert!(stage.redraw(0.2));
    assert_eq!(stage.handed(), [] as [bool; 0]);
    Ok(())
}

#[rouge_core::test]
fn a_resize_frame_and_the_frames_just_after_it_are_geometry_frames() -> TestResult {
    let (offset, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    stage.resize(120, 80);
    stage.frame(0.1);
    assert_eq!(stage.handed(), [true], "the resize itself");
    offset.set(Point::new(5.0, 0.0));
    stage.sync();
    stage.frame(0.15);
    assert_eq!(
        stage.handed(),
        [true],
        "it would otherwise queue ahead of the next resize frame"
    );
    offset.set(Point::new(10.0, 0.0));
    stage.sync();
    stage.frame(1.0);
    assert_eq!(stage.handed(), [false], "the resize is long over");
    Ok(())
}

#[rouge_core::test]
fn a_window_holds_its_frames_and_its_target_until_a_pending_frame_is_applied() -> TestResult {
    let mut stage = ActorHarness::builder().handing_off().build(div)?;
    stage.frame(0.0);
    assert_eq!(stage.handed().len(), 1);
    assert_eq!(stage.presented(), 1, "acknowledged at hand-off");
    stage.resize(120, 80);
    assert_eq!(stage.actor.next_wake(0.1), None, "held while applying");
    stage.frame(0.1);
    assert_eq!(
        stage.handed(),
        [] as [bool; 0],
        "no second frame is acquired"
    );
    let held = stage.image()?;
    assert_eq!(
        (held.width, held.height),
        (100, 100),
        "the target is left alone while its frame is out"
    );
    stage.send(Message::Applied(WINDOW));
    assert!(stage.actor.next_wake(0.2).is_some(), "released");
    stage.frame(0.2);
    let image = stage.image()?;
    assert_eq!((image.width, image.height), (120, 80));
    assert_eq!(stage.handed(), [true]);
    Ok(())
}

#[rouge_core::test]
fn a_frame_handed_over_with_no_commit_waiting_is_announced() -> TestResult {
    let mut stage = ActorHarness::builder().handing_off().build(div)?;
    stage.frame(0.0);
    assert_eq!(stage.presented(), 1);
    assert_eq!(stage.announced(), 0, "the acknowledgement announces it");
    stage.send(Message::Applied(WINDOW));
    stage.handed();
    stage.show(false);
    stage.resize(120, 80);
    assert_eq!(stage.presented(), 1, "nobody is left waiting for it");
    stage.show(true);
    stage.frame(0.1);
    assert_eq!(
        stage.handed(),
        [false],
        "answered while hidden, the resize is settled and this is an ordinary frame"
    );
    assert_eq!(stage.presented(), 0);
    assert_eq!(stage.announced(), 1, "so the host is told another way");
    Ok(())
}

#[rouge_core::test]
fn a_window_being_resized_draws_nothing_until_the_resize_is_committed() -> TestResult {
    let (mut stage, offset) = sliding()?;
    stage.frame(0.0);
    stage.acknowledged();
    stage.handed();
    assert!(stage.credit.settled());
    offset.set(Point::new(0.0, 5.0));
    stage.sync();
    assert!(!stage.credit.available(), "a commit is in flight");
    stage.credit.require();
    stage.send(Message::Resizing(WINDOW));
    assert!(
        stage.credit.available(),
        "the commit for the new size does not wait for it"
    );
    assert_eq!(stage.presented(), 0, "the commit in flight is not drawn");
    assert_eq!(stage.actor.next_wake(0.1), None, "held for the resize");
    stage.frame(0.1);
    assert_eq!(stage.handed(), [] as [bool; 0]);
    stage.resize(120, 80);
    assert!(!stage.credit.settled(), "sent, not yet presented");
    stage.frame(0.2);
    assert_eq!(stage.handed(), [true]);
    assert_eq!(
        stage.acknowledged(),
        [(4, (120, 80), true)],
        "one answer covers both commits"
    );
    assert!(stage.credit.settled() && stage.credit.available());
    assert!(
        stage.actor.next_wake(0.3).is_some(),
        "and the animation carries on"
    );
    Ok(())
}

#[rouge_core::test]
fn rapid_resizes_present_only_the_newest_size() -> TestResult {
    let (_, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    for (width, height) in [(120, 80), (140, 90), (90, 60)] {
        stage.send(Message::Resizing(WINDOW));
        assert_eq!(
            stage.actor.next_wake(0.1),
            None,
            "held for {width}x{height}"
        );
        stage.resize(width, height);
    }
    stage.frame(0.1);
    assert_eq!(stage.acknowledged(), [(4, (90, 60), true)]);
    assert_eq!(stage.handed(), [true], "one geometry frame");
    let image = stage.image()?;
    assert_eq!((image.width, image.height), (90, 60));
    Ok(())
}

#[rouge_core::test]
fn a_commit_at_the_size_the_window_already_has_is_an_ordinary_frame() -> TestResult {
    let (_, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    stage.resize(100, 100);
    let wake = stage.actor.next_wake(0.001);
    assert!(wake.is_some_and(|at| at > 0.001), "paced, not {wake:?}");
    stage.frame(0.1);
    assert_eq!(stage.handed(), [] as [bool; 0], "and nothing changed");
    assert_eq!(stage.acknowledged(), [(2, (100, 100), true)]);
    Ok(())
}

#[rouge_core::test]
fn the_frame_after_a_resize_frame_waits_two_intervals() -> TestResult {
    let (mut stage, _) = sliding()?;
    stage.frame(0.0);
    stage.resize(120, 80);
    assert_eq!(
        stage.actor.next_wake(0.1),
        Some(0.1),
        "a resize frame is not paced"
    );
    stage.frame(0.1);
    let wake = stage.actor.next_wake(0.101);
    assert!(
        wake.is_some_and(|at| at >= 0.12 - 1e-9),
        "the animation leaves room for the next resize, not {wake:?}"
    );
    stage.resize(140, 90);
    assert_eq!(
        stage.actor.next_wake(0.101),
        Some(0.101),
        "but the next resize frame does not wait"
    );
    Ok(())
}

#[rouge_core::test]
fn a_window_paces_its_next_frame_within_the_interval() -> TestResult {
    let (mut stage, _) = sliding()?;
    stage.frame(0.0);
    let wake = stage.actor.next_wake(0.001);
    assert!(
        wake.is_some_and(|at| (0.001..0.01).contains(&at)),
        "not {wake:?}"
    );
    Ok(())
}

#[rouge_core::test]
fn a_host_paced_window_is_due_on_every_call_while_it_animates() -> TestResult {
    let (mut stage, _) = slide(ActorHarness::builder().paced(Pacing::Host))?;
    stage.frame(0.0);
    let wake = stage.actor.next_wake(0.001);
    assert!(wake.is_some_and(|at| at <= 0.001), "not {wake:?}");
    assert!(stage.actor.frame(0.001), "and the next call draws");
    Ok(())
}

#[rouge_core::test]
fn a_repeating_animation_in_view_keeps_waking_the_compositor() -> TestResult {
    let mut stage = ActorHarness::open(square(spinning).1)?;
    let now = spin_for(&mut stage, 0.0, 40);
    let wake = stage.actor.next_wake(now);
    assert!(wake.is_some_and(|at| at <= now), "not {wake:?}");
    Ok(())
}

#[rouge_core::test]
fn an_offscreen_repeating_animation_stops_waking_immediately_even_after_a_commit() -> TestResult {
    let fade = signal(1.0);
    let offset = signal(Point::ZERO);
    let mut stage = ActorHarness::open(move || {
        let child = div()
            .absolute()
            .left(200.0)
            .top(200.0)
            .size(20.0)
            .bg(Color::RED);
        let child = spinning(child.layer())
            .translate_x(move || offset.get().x)
            .translate_y(move || offset.get().y);
        div()
            .size_full()
            .layer()
            .opacity(move || fade.get())
            .child(child)
    })?;
    stage.frame(0.0);
    assert_eq!(
        stage.actor.next_wake(0.05),
        None,
        "culled on the first frame"
    );
    fade.set(0.99);
    stage.sync();
    stage.frame(0.1);
    assert_eq!(
        stage.actor.next_wake(0.15),
        None,
        "an unrelated commit does not stir an offscreen animation"
    );
    offset.set(Point::new(-190.0, -190.0));
    stage.sync();
    stage.frame(0.2);
    let wake = stage.actor.next_wake(0.25);
    assert!(
        wake.is_some_and(|at| at <= 0.25),
        "moving into view resumes waking, not {wake:?}"
    );
    Ok(())
}

#[rouge_core::test]
fn an_offscreen_animated_layer_whose_effect_margin_reaches_the_viewport_keeps_waking() -> TestResult
{
    let effect = signal(AnyEffect::none());
    let (offset, view) = square(move |it| spinning(it.left(112.0).top(20.0)).effect(effect));
    let mut stage = ActorHarness::open(view)?;
    stage.frame(0.0);
    assert_eq!(
        stage.actor.next_wake(0.05),
        None,
        "without an effect margin the offscreen layer culls"
    );
    effect.set(AnyEffect::new(Blur::new(8.0)));
    stage.sync();
    stage.frame(0.1);
    let wake = stage.actor.next_wake(0.15);
    assert!(
        wake.is_some_and(|at| at <= 0.15),
        "blur margin reaches into the viewport and keeps waking, not {wake:?}"
    );
    offset.set(Point::new(60.0, 0.0));
    stage.sync();
    stage.frame(0.2);
    assert_eq!(
        stage.actor.next_wake(0.25),
        None,
        "moving past the effect margin culls again"
    );
    Ok(())
}

#[rouge_core::test]
fn an_empty_animated_layer_stops_waking_immediately() -> TestResult {
    let mut stage = ActorHarness::open(|| {
        let empty = spinning(div().size(20.0).layer());
        div().size_full().bg(Color::WHITE).child(empty)
    })?;
    stage.frame(0.0);
    assert_eq!(
        stage.actor.next_wake(0.05),
        None,
        "an empty wrapper layer with no draw lists, surface, or effects culls on frame 0"
    );
    Ok(())
}

#[rouge_core::test]
fn commits_are_acknowledged_once_each_in_order_by_sequence_number() -> TestResult {
    let (offset, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?;
    assert!(!stage.credit.available(), "the first commit is in flight");
    stage.frame(0.0);
    let mut seqs = stage.acknowledged();
    for step in 1..=3_u8 {
        assert!(
            stage.credit.available(),
            "credit is back before commit {step}"
        );
        offset.set(Point::new(f32::from(step) * 5.0, 0.0));
        stage.sync();
        assert!(!stage.credit.available());
        let now = f64::from(step) * 0.1;
        stage.frame(now);
        stage.frame(now + 0.05);
        seqs.extend(stage.acknowledged());
    }
    let expected: Vec<_> = (1..=4).map(|seq| (seq, (100, 100), true)).collect();
    assert_eq!(seqs, expected);
    Ok(())
}

#[rouge_core::test]
fn an_acknowledgement_reports_the_size_its_frame_was_presented_at() -> TestResult {
    let (offset, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    offset.set(Point::new(5.0, 0.0));
    stage.sync();
    stage.frame(0.1);
    assert_eq!(stage.acknowledged(), [(2, (100, 100), true)]);
    stage.resize(120, 80);
    stage.frame(0.2);
    assert_eq!(stage.acknowledged(), [(3, (120, 80), true)]);
    let image = stage.image()?;
    assert_eq!((image.width, image.height), (120, 80));
    assert_near(image.pixel(50, 50), [255, 255, 255, 255], "background");
    Ok(())
}

#[rouge_core::test]
fn a_scale_change_settles_only_once_the_commit_carrying_it_is_presented() -> TestResult {
    let (_, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    stage.credit.require();
    assert!(stage.credit.due());
    stage.rescale(2.0);
    assert!(!stage.credit.due());
    assert!(
        !stage.credit.settled(),
        "the frame on screen has the same size but not the new scale"
    );
    stage.frame(0.1);
    assert_eq!(stage.acknowledged(), [(2, (100, 100), true)]);
    assert!(stage.credit.settled());
    Ok(())
}

#[rouge_core::test]
fn a_reconnect_returns_credit_without_a_frame_and_the_next_commit_is_presented() -> TestResult {
    let (offset, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    offset.set(Point::new(5.0, 0.0));
    stage.sync();
    stage.reconnect()?;
    assert_eq!(stage.acknowledged(), [(2, (100, 100), false)]);
    assert!(stage.credit.available());
    assert_eq!(stage.actor.next_wake(0.1), None, "nothing to draw into");
    stage.attach();
    offset.set(Point::new(50.0, 0.0));
    stage.sync();
    stage.frame(0.1);
    assert_eq!(stage.acknowledged(), [(3, (100, 100), true)]);
    assert_near(stage.pixel(60, 10)?, [255, 0, 0, 255], "moved square");
    assert_eq!(stage.actor.next_wake(0.2), None, "and then it idles");
    Ok(())
}

#[rouge_core::test]
fn a_window_waiting_for_its_replacement_target_replays_its_atlas_on_attach() -> TestResult {
    let gpu = headless_gpu()?;
    let mut actor = CompositorActor::new(gpu.clone(), Surfaces::new(&gpu));
    let other = WindowId(1);
    actor.handle(Message::Open(
        WINDOW,
        Target::offscreen(&gpu, 16, 16),
        CONFIG,
    ));
    actor.handle(Message::Open(other, Target::offscreen(&gpu, 8, 8), CONFIG));

    let gpu = headless_gpu()?;
    let bgra = Target::offscreen_with_format(&gpu, 8, 8, TextureFormat::Bgra8Unorm);
    actor.handle(Message::Reconnect(gpu));
    actor.handle(Message::Attach(other, bgra));

    let second = signal(false);
    let mut ui = Ui::new(Size::new(16.0, 16.0), move || {
        canvas(move |painter| {
            let left = Path::builder().circle(Point::new(4.0, 4.0), 3.0).build();
            painter.fill(&left, Color::RED);
            if second.get() {
                let right = Path::builder().circle(Point::new(12.0, 4.0), 3.0).build();
                painter.fill(&right, Color::BLUE);
            }
        })
        .size_full()
    });
    let mut credit = Credit::default();
    ui.update();
    actor.handle(Message::Commit(WINDOW, credit.send(ui.commit())));
    second.set(true);
    ui.update();
    actor.handle(Message::Commit(WINDOW, credit.send(ui.commit())));
    assert_eq!(
        actor.memory(WINDOW).ok_or("missing window")?.total(),
        0,
        "no renderer before a target"
    );

    let rgba = Target::offscreen(actor.gpu(), 16, 16);
    actor.handle(Message::Attach(WINDOW, rgba));
    let mut green = Ui::new(Size::new(8.0, 8.0), || div().size_full().bg(Color::GREEN));
    green.update();
    actor.handle(Message::Commit(
        other,
        Credit::default().send(green.commit()),
    ));
    actor.frame(0.1);

    let bgra_image = actor.image(other).ok_or("missing BGRA window")??;
    assert_near(bgra_image.pixel(1, 1), [0, 255, 0, 255], "BGRA window");
    let rgba_image = actor.image(WINDOW).ok_or("missing RGBA window")??;
    assert_near(rgba_image.pixel(4, 4), [255, 0, 0, 255], "first upload");
    assert_near(rgba_image.pixel(12, 4), BLUE, "second upload");
    Ok(())
}

#[rouge_core::test]
fn a_capture_between_commit_and_present_leaves_the_commit_owed() -> TestResult {
    let (offset, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    offset.set(Point::new(50.0, 0.0));
    stage.sync();
    let image = stage.capture(0.05)?;
    assert_near(
        image.pixel(60, 10),
        [255, 0, 0, 255],
        "the capture shows the commit",
    );
    assert_eq!(stage.presented(), 0, "a capture acknowledges nothing");
    assert!(!stage.credit.available());
    stage.frame(0.1);
    assert_eq!(stage.acknowledged(), [(2, (100, 100), true)]);
    assert_eq!(
        stage.handed(),
        [false],
        "the commit still reaches the screen"
    );
    Ok(())
}

#[rouge_core::test]
fn a_capture_with_nothing_owed_redraws_the_target_without_an_acknowledgement() -> TestResult {
    let (_, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    assert_eq!(stage.actor.next_wake(0.05), None);
    stage.capture(0.05)?;
    assert_eq!(
        stage.actor.next_wake(0.05),
        Some(0.05),
        "the target is due again"
    );
    stage.frame(0.05);
    assert_eq!(stage.handed(), [false]);
    assert_eq!(stage.presented(), 0);
    assert!(stage.credit.available());
    Ok(())
}

#[rouge_core::test]
fn a_capture_long_after_a_resize_is_followed_by_an_ordinary_frame() -> TestResult {
    let (_, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    stage.resize(120, 80);
    stage.frame(0.1);
    stage.handed();
    stage.capture(1.0)?;
    stage.frame(1.0);
    assert_eq!(stage.handed(), [false]);
    Ok(())
}

#[rouge_core::test]
fn a_foreign_surface_frame_between_commits_is_presented_without_an_answer() -> TestResult {
    let (mut producer, source) = TestSurface::builder().size(20, 20).build();
    let mut stage =
        ActorHarness::open(|| div().size_full().child(surface(source).size(20.0)))?.shown();
    producer.pump()?;
    assert_eq!(
        stage.actor.next_wake(0.1),
        None,
        "idle without a surface frame"
    );
    producer.present(Pattern::Solid(BLUE))?;
    assert_eq!(stage.actor.next_wake(0.1), Some(0.1));
    stage.frame(0.1);
    assert_near(stage.pixel(10, 10)?, BLUE, "the surface frame");
    assert_eq!(stage.handed(), [false]);
    assert_eq!(stage.presented(), 0, "no commit was waiting");
    Ok(())
}

#[rouge_core::test]
fn a_commit_for_a_closed_window_is_dropped() -> TestResult {
    let (offset, view) = square(|it| it);
    let mut stage = ActorHarness::open(view)?.shown();
    stage.send(Message::Close(WINDOW));
    offset.set(Point::new(5.0, 0.0));
    stage.sync();
    assert_eq!(stage.presented(), 0);
    assert!(stage.actor.memory(WINDOW).is_none());
    assert_eq!(stage.actor.next_wake(0.1), None);
    Ok(())
}

fn stepping(keyframes: Keyframes) -> Result<ActorHarness, GpuError> {
    let (_, view) = square(|it| it.animate(keyframes.duration(1.0).repeat()));
    Ok(ActorHarness::open(view)?.shown())
}

fn spinning(layer: Div) -> Div {
    layer.animate(spin().duration(1.0).repeat())
}

fn spin_for(stage: &mut ActorHarness, from: f64, frames: u32) -> f64 {
    let mut now = from;
    for frame in 0..frames {
        now = from + f64::from(frame) * 0.05;
        stage.frame(now);
    }
    now + 0.05
}

fn assert_wakes_at(stage: &mut ActorHarness, now: f64, expected: f64) {
    let wake = stage.actor.next_wake(now);
    assert!(
        wake.is_some_and(|wake| (wake - expected).abs() < 1e-4),
        "at {now} the compositor wakes at {wake:?}, not {expected}"
    );
}

fn sliding() -> Result<(ActorHarness, Signal<Point>), GpuError> {
    slide(ActorHarness::builder())
}

fn slide(builder: HarnessBuilder) -> Result<(ActorHarness, Signal<Point>), GpuError> {
    let (offset, view) = square(|it| it.transition(LINEAR));
    let mut stage = builder.build(view)?;
    offset.set(Point::new(40.0, 0.0));
    stage.sync();
    Ok((stage, offset))
}

fn square(style: impl FnOnce(Div) -> Div) -> (Signal<Point>, impl FnOnce() -> Div) {
    let offset = signal(Point::ZERO);
    let view = move || {
        let square = div().absolute().size(20.0).bg(Color::RED).layer();
        let square = square
            .translate_x(move || offset.get().x)
            .translate_y(move || offset.get().y);
        div()
            .size_full()
            .bg(Color::WHITE)
            .layer()
            .child(style(square))
    };
    (offset, view)
}

#[derive(Default)]
struct HarnessBuilder {
    warmup: Warmup,
    pacing: Pacing,
    pending: bool,
}

impl HarnessBuilder {
    fn warm(self, warmup: Warmup) -> Self {
        HarnessBuilder { warmup, ..self }
    }

    fn paced(self, pacing: Pacing) -> Self {
        HarnessBuilder { pacing, ..self }
    }

    fn handing_off(self) -> Self {
        HarnessBuilder {
            pending: true,
            ..self
        }
    }

    fn build<T: View>(self, view: impl FnOnce() -> T) -> Result<ActorHarness, GpuError> {
        let gpu = headless_gpu()?.with_warmup(self.warmup);
        let mut actor = CompositorActor::new(gpu.clone(), Surfaces::new(&gpu));
        let handoff = if self.pending {
            Handoff::Pending
        } else {
            Handoff::Shown
        };
        let (presenter, handed) = RecordingPresenter::new(handoff);
        let target = Target::offscreen(&gpu, 100, 100).with_presenter(presenter);
        let config = WindowConfig {
            pacing: self.pacing,
            ..CONFIG
        };
        actor.handle(Message::Open(WINDOW, target, config));
        let mut harness = ActorHarness {
            ui: Ui::new(Size::new(100.0, 100.0), view),
            actor,
            credit: Credit::default(),
            handed,
            frames: Vec::new(),
            announced: 0,
            time: 0.0,
        };
        harness.sync();
        Ok(harness)
    }
}

struct ActorHarness {
    ui: Ui,
    actor: CompositorActor,
    credit: Credit,
    handed: Receiver<Presenting>,
    frames: Vec<Frame>,
    announced: usize,
    time: f64,
}

impl ActorHarness {
    fn builder() -> HarnessBuilder {
        HarnessBuilder::default()
    }

    fn open<T: View>(view: impl FnOnce() -> T) -> Result<ActorHarness, GpuError> {
        HarnessBuilder::default().build(view)
    }

    fn shown(mut self) -> Self {
        self.frame(0.0);
        self.acknowledged();
        self.handed();
        self
    }

    fn send(&mut self, message: Message) {
        self.actor.handle(message);
        self.collect();
    }

    fn collect(&mut self) {
        for (_, event) in self.actor.events() {
            match event {
                CompositorEvent::Presented(frame) => {
                    self.credit.acknowledge(&frame);
                    self.frames.push(frame);
                }
                CompositorEvent::Handed => self.announced += 1,
                CompositorEvent::Surface(..) | CompositorEvent::Closed => {}
            }
        }
    }

    fn sync(&mut self) {
        self.ui.update_at(self.time);
        let commit = self.credit.send(self.ui.commit());
        self.send(Message::Commit(WINDOW, commit));
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 100.0).round() as usize {
            self.time += 0.01;
            self.ui.update_at(self.time);
        }
    }

    fn frame(&mut self, now: f64) {
        self.actor.frame(now);
        self.collect();
    }

    fn draw(&mut self) -> RenderStats {
        self.sync();
        self.actor.draw(WINDOW, self.time);
        self.collect();
        self.actor.stats()
    }

    fn resize(&mut self, width: u32, height: u32) {
        let scale = self.ui.scale();
        self.ui.resize((width, height), scale);
        self.sync();
    }

    fn rescale(&mut self, scale: f32) {
        self.ui.resize(self.ui.pixel_size(), scale);
        self.sync();
    }

    fn show(&mut self, visible: bool) {
        self.send(Message::Configure(
            WINDOW,
            WindowConfig { visible, ..CONFIG },
        ));
    }

    fn detach(&mut self) -> bool {
        let (reply, detached) = channel();
        self.send(Message::Detach(WINDOW, reply));
        detached.try_recv().is_ok()
    }

    fn redraw(&mut self, now: f64) -> bool {
        let (reply, drawn) = channel();
        self.ui.update_at(self.time);
        let commit = self.credit.send(self.ui.commit());
        self.send(Message::Redraw(WINDOW, commit, now, reply));
        drawn.try_recv().is_ok()
    }

    fn attach(&mut self) {
        let target = Target::offscreen(self.actor.gpu(), 100, 100);
        self.send(Message::Attach(WINDOW, target));
    }

    fn reconnect(&mut self) -> Result<(), GpuError> {
        self.ui.repaint_all();
        self.send(Message::Reconnect(headless_gpu()?));
        Ok(())
    }

    fn capture(&mut self, now: f64) -> Result<Image, Box<dyn Error>> {
        let (reply, captured) = channel();
        let respond = move |image| {
            let _ = reply.send(image);
        };
        self.send(Message::Capture(WINDOW, now, Box::new(respond)));
        Ok(captured.try_recv()?.ok_or("the window is closed")??)
    }

    fn memory(&self) -> Result<RenderMemory, &'static str> {
        self.actor.memory(WINDOW).ok_or("the window is closed")
    }

    fn acknowledged(&mut self) -> Vec<(u64, (u32, u32), bool)> {
        let frame = |frame: Frame| (frame.seq, frame.size, frame.composite.is_some());
        take(&mut self.frames).into_iter().map(frame).collect()
    }

    fn presented(&mut self) -> usize {
        self.acknowledged().len()
    }

    fn announced(&mut self) -> usize {
        take(&mut self.announced)
    }

    fn handed(&mut self) -> Vec<bool> {
        let handed = self.handed.try_iter();
        handed.map(|presenting| presenting.geometry).collect()
    }

    fn image(&self) -> Result<Image, Box<dyn Error>> {
        Ok(self.actor.image(WINDOW).ok_or("the window is closed")??)
    }

    fn pixel(&self, x: u32, y: u32) -> Result<[u8; 4], Box<dyn Error>> {
        Ok(self.image()?.pixel(x, y))
    }
}
