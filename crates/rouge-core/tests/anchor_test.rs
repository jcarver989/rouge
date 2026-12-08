use rouge_core::testing::{TestResult, TestUi, counter};
use rouge_core::{
    Anchor, Keyframes, Point, Rect, RectFence, SpanFence, Styled, Wake, anchor, div, overlay,
    scroll, show,
};
use rouge_reactive::{effect, signal};

#[rouge_core::test]
fn paint_order_follows_the_tree_through_siblings_nesting_and_overlays() -> TestResult {
    let [first, inner, second, floating] = [anchor(), anchor(), anchor(), anchor()];
    let _ui = TestUi::new(move || {
        let nested = div().size(20.0).anchor(first);
        div()
            .size_full()
            .child(nested.child(div().size(10.0).anchor(inner)))
            .child(div().size(20.0).anchor(second))
            .child(overlay(move || div().size(10.0).anchor(floating)))
    });
    let order = |anchor: Anchor| anchor.paint_region().order;
    assert!(
        order(first) < order(inner),
        "a child paints over its parent"
    );
    assert!(
        order(inner) < order(second),
        "a later sibling paints over an earlier sibling's children"
    );
    assert!(
        order(second) < order(floating),
        "an overlay paints over the page"
    );
    Ok(())
}

#[rouge_core::test]
fn paint_order_is_refreshed_when_an_earlier_sibling_mounts() -> TestResult {
    let (shown, before, after) = (signal(false), anchor(), anchor());
    let mut ui = TestUi::new(move || {
        div()
            .size_full()
            .child(show(
                move || shown.get(),
                move || div().size(10.0).anchor(before),
            ))
            .child(div().size(10.0).anchor(after))
    });
    let alone = after.paint_region().order;

    shown.set(true);
    ui.advance(0.0);
    assert!(before.paint_region().order < after.paint_region().order);
    assert!(
        after.paint_region().order > alone,
        "the later sibling moved up"
    );
    Ok(())
}

#[rouge_core::test]
fn an_anchor_keeps_publishing_after_the_scope_that_first_observed_it_is_gone() -> TestResult {
    let (target, first, second) = (anchor(), signal(true), signal(false));
    let seen = signal(Rect::ZERO);
    let mut ui = TestUi::new(move || {
        let reader = move |record: bool| {
            move || {
                effect(move || {
                    let bounds = target.bounds();
                    if record {
                        seen.set(bounds);
                    }
                });
                div()
            }
        };
        div()
            .size(40.0)
            .animate(slide())
            .child(div().size(10.0).anchor(target))
            .child(show(move || first.get(), reader(false)))
            .child(show(move || second.get(), reader(true)))
    });
    ui.update_at(0.0);
    second.set(true);
    ui.update_at(0.1);
    first.set(false);
    ui.update_at(0.2);
    assert_eq!(
        ui.next_frame(),
        Wake::Now,
        "the remaining observer still follows"
    );
    ui.update_at(0.5);
    assert_eq!(
        seen.get_untracked().origin.x,
        20.0,
        "and is still published to"
    );
    Ok(())
}

#[rouge_core::test]
fn a_fenced_anchor_reader_sleeps_through_a_fling_until_its_origin_leaves_the_fence() -> TestResult {
    let (spot, (runs, bump)) = (anchor(), counter());
    let mut ui = TestUi::canvas(move || {
        let target = div().absolute().top(400.0).size(20.0).anchor(spot);
        let content = div().relative().h(4000.0).child(target);
        div()
            .size_full()
            .child(scroll().w(100.0).h(100.0).child(content))
    });
    let high = spot.fenced_memo(|bounds| {
        let high = bounds.origin.y < 50.0;
        let span = if high {
            SpanFence::below(50.0_f32.next_down())
        } else {
            SpanFence::above(50.0)
        };
        (high, RectFence::vertical(span))
    });
    effect(move || {
        high.get();
        bump();
    });
    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll_drag(Point::new(0.0, -10.0));
    ui.advance(0.05);
    ui.scroll_drag(Point::new(0.0, -50.0));
    ui.scroll_release();
    ui.advance(0.0);
    let (mut crossings, mut frames) = (0, 0);
    while ui.is_animating() && frames < 600 {
        let wake = ui.next_frame();
        assert_ne!(wake, Wake::Now, "{:?}", ui.busy());
        let (ran, was) = (runs.get(), spot.bounds().origin.y < 50.0);
        ui.advance(1.0 / 60.0);
        frames += 1;
        if (spot.bounds().origin.y < 50.0) == was {
            assert_eq!(runs.get(), ran, "no wake inside the fence");
        } else {
            assert_eq!(runs.get(), ran + 1, "one wake on the crossing frame");
            assert!(matches!(wake, Wake::At(at) if at <= ui.time()), "{wake:?}");
            crossings += 1;
        }
    }
    assert_eq!(crossings, 1);
    assert!(high.get_untracked());
    Ok(())
}

fn slide() -> Keyframes {
    Keyframes::new()
        .at(0.0, |pose| pose.translate_x(0.0))
        .at(1.0, |pose| pose.translate_x(40.0))
        .repeat()
}
