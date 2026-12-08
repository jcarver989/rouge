use crate::common::only_composited;
use rouge_core::Wake;
use rouge_core::testing::{
    BLACK, BLUE, GREEN, RED, TestResult, TestUi, TestUiBuilder, WHITE, counter,
};
use rouge_core::view;
use rouge_core::{
    Align, Color, DragAxis, DragEvent, Link, Point, RectFence, ScrollEvent, ScrollExtent,
    ScrollHandle, Scrollable, Size, SpanFence, Styled, TouchPhase, View, VirtualListHandle,
    VirtualSource, div, dynamic, scroll, scroll_handle, show, text, virtual_list,
    virtual_list_handle, virtual_row_index,
};
use rouge_reactive::{KeyedList, Runtime, Signal, batch, effect, keyed_list, on_cleanup, signal};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;

#[rouge_core::test]
fn a_virtual_list_underlay_sits_behind_the_rows_and_scrolls_with_them() -> TestResult {
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(|| {
        let underlay = view! {
            <div test_id="underlay" absolute left=0.0 top=40.0 w=100.0 h=20.0 bg=Color::RED/>
        };
        view! {
            <virtual_list rows={|| 100} row_height=20.0 let:index underlay=underlay size_full>
                <div test_id={format!("row-{index}")} h=20.0/>
            </virtual_list>
        }
    });
    assert_eq!(ui.rect_of("underlay")?, ui.rect_of("row-2")?);
    assert_eq!(ui.pixel(50, 50)?, RED, "transparent rows show it");
    ui.scroll_on("row-2", Point::new(0.0, -20.0))?;
    ui.run(0.5);
    assert_eq!(ui.rect_of("underlay")?, ui.rect_of("row-2")?);
    assert_eq!(ui.rect_of("underlay")?.origin.y, 20.0);
    Ok(())
}

#[rouge_core::test]
fn dynamic_rebuild_preserves_virtual_list_and_ordinary_scroll_offsets() -> TestResult {
    let version = signal(false);
    let scroller = scroll_handle();
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(220.0, 100.0).build(move || {
        let branch = dynamic(move || {
            let color = if version.get() {
                Color::RED
            } else {
                Color::BLUE
            };
            div()
                .size_full()
                .flex()
                .child(
                    virtual_list(|| 100, 20.0, move |_| div().size_full().bg(color))
                        .handle(handle)
                        .w(100.0)
                        .h_full(),
                )
                .child(
                    scroll()
                        .scroll_handle(scroller)
                        .w(100.0)
                        .h_full()
                        .child(div().h(1000.0).bg(color)),
                )
        });
        div().size_full().child(branch)
    });
    handle.scroll_to(Point::new(0.0, 435.0));
    scroller.scroll_to(Point::new(0.0, 250.0));
    ui.advance(0.0);
    assert_eq!(handle.scroll_handle().offset().y, 435.0);
    assert_eq!(scroller.offset().y, 250.0);
    version.set(true);
    assert_eq!(
        handle.row_top(30),
        0.0,
        "disposed row memos are not read between builds"
    );
    ui.advance(0.0);
    assert_eq!(handle.scroll_handle().offset().y, 435.0);
    assert_eq!(handle.top_row().get(), 22);
    assert_eq!(scroller.offset().y, 250.0);
    assert_eq!(handle.row_top(30), 600.0);
    assert!(handle.row_bounds(22).is_some());
    handle.scroll_to_row(30, Align::Top);
    ui.advance(0.0);
    assert_eq!(handle.scroll_handle().offset().y, 600.0);
    Ok(())
}

#[rouge_core::test]
fn scrolling_moves_content_in_the_compositor_and_clamps() -> TestResult {
    let mut ui = scroller(scroll_handle(), bands);
    assert_eq!(ui.pixel(50, 50)?, RED);
    let stats = ui.stats();

    ui.scroll(Point::new(0.0, -60.0));
    assert_eq!(
        ui.next_frame(),
        Wake::Idle,
        "nothing to scroll without a pointer over it"
    );
    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll(Point::new(0.0, -60.0));
    assert_eq!(ui.next_frame(), Wake::Now);
    ui.update();
    let img = ui.render()?;
    assert_eq!((img.pixel(50, 30), img.pixel(50, 50)), (RED, BLUE));
    only_composited(ui.stats() - stats)?;

    ui.scroll(Point::new(0.0, -1000.0));
    ui.update();
    let img = ui.render()?;
    assert_eq!(
        (img.pixel(50, 10), img.pixel(50, 90)),
        (GREEN, GREEN),
        "clamped at the end"
    );
    ui.scroll(Point::new(0.0, 5000.0));
    ui.update();
    assert_eq!(ui.pixel(50, 90)?, RED, "and at the start");
    Ok(())
}

#[rouge_core::test]
fn scrolled_content_is_clipped_to_the_container_but_its_own_paint_stays_put() -> TestResult {
    let mut ui = TestUi::canvas(|| {
        let container = scroll()
            .absolute()
            .left(20.0)
            .top(20.0)
            .size(50.0)
            .p(5.0)
            .bg(Color::BLACK);
        div().size_full().child(container.child(bands()))
    });
    ui.pointer_moved(Point::new(40.0, 40.0));
    ui.scroll(Point::new(0.0, -30.0));
    ui.update();
    let img = ui.render()?;
    assert_eq!(img.pixel(40, 40), RED);
    assert_eq!(
        img.pixel(40, 10),
        WHITE,
        "content does not leak above the container"
    );
    assert_eq!(img.pixel(40, 80), WHITE, "or below it");
    assert_eq!(
        img.pixel(22, 40),
        BLACK,
        "the container's own background does not scroll"
    );
    Ok(())
}

#[rouge_core::test]
fn hit_testing_follows_scrolled_content() {
    let clicked = signal(Vec::new());
    let mut ui = TestUi::canvas(move || {
        let row = move |i: u32| {
            div()
                .h(50.0)
                .on_click(move |_| clicked.update(|c| c.push(i)))
        };
        div()
            .size_full()
            .child(scroll().w(100.0).h(100.0).children((0..6).map(row)))
    });
    ui.click(Point::new(10.0, 10.0));
    ui.pointer_moved(Point::new(10.0, 10.0));
    ui.scroll(Point::new(0.0, -120.0));
    ui.click(Point::new(10.0, 10.0));
    ui.click(Point::new(10.0, 90.0));
    ui.click(Point::new(150.0, 10.0));
    assert_eq!(clicked.get_untracked(), [0, 2, 4]);
}

#[rouge_core::test]
fn a_scroller_at_its_limit_hands_the_wheel_to_its_ancestor() {
    let outer = scroll_handle();
    let inner = scroll_handle();
    let mut ui = TestUi::canvas(move || {
        let nested = scroll().h(50.0).scroll_handle(inner).child(div().h(80.0));
        scroll()
            .size_full()
            .scroll_handle(outer)
            .child(nested)
            .child(div().h(200.0))
    });
    let offsets = || (inner.offset().y, outer.offset().y);
    ui.pointer_moved(Point::new(10.0, 10.0));
    ui.scroll(Point::new(0.0, -20.0));
    ui.update();
    assert_eq!(offsets(), (20.0, 0.0));
    ui.scroll(Point::new(0.0, -20.0));
    ui.update();
    assert_eq!(offsets(), (30.0, 0.0));
    ui.scroll(Point::new(0.0, -20.0));
    ui.update();
    assert_eq!(offsets(), (30.0, 20.0));
}

#[rouge_core::test]
fn scroll_handlers_can_veto_the_default_scroll() -> TestResult {
    let mut ui = TestUi::canvas(|| {
        let container = scroll()
            .w(100.0)
            .h(100.0)
            .on_scroll(ScrollEvent::stop_propagation);
        div().size_full().child(container.child(bands()))
    });
    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll(Point::new(0.0, -60.0));
    ui.update();
    assert_eq!(ui.pixel(50, 50)?, RED);
    Ok(())
}

#[rouge_core::test]
fn scroll_state_reports_offset_and_extents_once_per_frame() {
    let handle = scroll_handle();
    let (runs, bump) = counter();
    let mut ui = TestUi::canvas(move || {
        effect(move || {
            handle.offset();
            handle.extent();
            bump();
        });
        div().size_full().child(
            scroll()
                .w(100.0)
                .h(80.0)
                .border(2.0)
                .scroll_handle(handle)
                .child(bands()),
        )
    });
    let seen = handle.extent();
    assert_eq!(seen.viewport, Size::new(96.0, 76.0), "the padding box");
    assert_eq!(seen.content, Size::new(96.0, 300.0));
    assert_eq!(runs.get(), 2, "initial run, then one update after layout");

    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll(Point::new(0.0, -10.0));
    ui.scroll(Point::new(0.0, -10.0));
    ui.scroll(Point::new(0.0, -10.0));
    assert_eq!(
        handle.offset(),
        Point::new(0.0, 30.0),
        "live on demand before publish"
    );
    assert_eq!(
        runs.get(),
        2,
        "three wheel events wake no observer on their own"
    );
    ui.update();
    assert_eq!(handle.offset(), Point::new(0.0, 30.0));
    assert_eq!(runs.get(), 3, "three wheel events, one update");
}

#[rouge_core::test]
fn virtual_list_mounts_only_the_rows_near_the_viewport() -> TestResult {
    let (mut ui, mounted, _, _) = rows(100_000);
    assert_eq!(
        *mounted.borrow(),
        (0..16).collect(),
        "viewport plus overscan"
    );
    assert_eq!(ui.pixel(10, 5)?, RED);
    assert_eq!(ui.pixel(10, 25)?, BLUE);
    let elements = ui.stats().elements;

    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll(Point::new(0.0, -40.0));
    ui.update();
    assert_eq!(
        *mounted.borrow(),
        (0..16).collect(),
        "small scrolls stay inside the overscan"
    );
    let passes = ui.passes();
    ui.scroll(Point::new(0.0, -20.0));
    ui.update();
    assert_eq!(ui.passes(), passes, "and cost no layout or paint");

    ui.scroll(Point::new(0.0, -1_000_000.0 + 60.0));
    ui.update();
    assert_eq!(
        *mounted.borrow(),
        (49_992..50_016).collect(),
        "rows far away were swapped in"
    );
    assert!(ui.stats().elements <= elements + 16, "the tree stays small");
    let img = ui.render()?;
    assert_eq!(
        (img.pixel(10, 5), img.pixel(10, 25)),
        (RED, BLUE),
        "row 50000 is at the top"
    );

    ui.scroll(Point::new(0.0, -10_000_000.0));
    ui.update();
    assert_eq!(
        mounted.borrow().last(),
        Some(&99_999),
        "clamped to the last row"
    );
    assert_eq!(ui.pixel(10, 95)?, BLUE, "which sits at the bottom edge");
    Ok(())
}

#[rouge_core::test]
fn virtual_list_follows_its_count() {
    let (mut ui, mounted, count, _) = rows(3);
    assert_eq!(*mounted.borrow(), (0..3).collect());
    count.set(5);
    ui.update();
    assert_eq!(*mounted.borrow(), (0..5).collect());
    count.set(1);
    ui.update();
    assert_eq!(*mounted.borrow(), (0..1).collect());
}

#[rouge_core::test]
fn virtual_list_places_rows_of_differing_heights() -> TestResult {
    let (mut ui, handle) = sections();
    assert_eq!(
        handle.extent().content.height,
        100.0 * 40.0 + 900.0 * 20.0,
        "the content is as tall as every row together"
    );
    let img = ui.render()?;
    assert_eq!(
        (img.pixel(10, 35), img.pixel(10, 45)),
        (RED, BLUE),
        "the header row is twice as tall as the rows after it"
    );

    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll(Point::new(0.0, -(40.0 + 9.0 * 20.0) * 50.0));
    ui.update();
    let img = ui.render()?;
    assert_eq!(
        (img.pixel(10, 35), img.pixel(10, 45)),
        (RED, BLUE),
        "the fiftieth header is found by its offset, not its index"
    );
    Ok(())
}

#[rouge_core::test]
fn writing_the_scroll_state_scrolls_to_that_offset() -> TestResult {
    let (mut ui, handle) = sections();
    handle.scroll_to(Point::new(0.0, 200.0));
    ui.update();
    assert_eq!(handle.offset(), Point::new(0.0, 200.0));
    let img = ui.render()?;
    assert_eq!(
        (img.pixel(10, 15), img.pixel(10, 25)),
        (BLUE, RED),
        "the second header sits one row below the top"
    );

    handle.scroll_to(Point::new(0.0, 1.0e9));
    ui.update();
    let extent = handle.extent();
    assert_eq!(
        handle.offset().y,
        extent.content.height - extent.viewport.height,
        "an offset past the end is clamped"
    );
    Ok(())
}

#[rouge_core::test]
fn an_offset_written_before_the_content_grows_lands_after_the_next_layout() {
    let handle = scroll_handle();
    let height = signal(150.0);
    let mut ui = TestUi::canvas(move || {
        let container = scroll().w(100.0).h(100.0).scroll_handle(handle);
        div().size_full().child(container.child(div().h(height)))
    });
    ui.update();
    height.set(400.0);
    handle.scroll_to(Point::new(0.0, 250.0));
    ui.update();
    assert_eq!(
        handle.offset().y,
        250.0,
        "the target is clamped against the new extent, not the old one"
    );
    handle.scroll_to(Point::new(0.0, 100.0));
    ui.update();
    height.set(900.0);
    ui.update();
    assert_eq!(
        handle.offset().y,
        100.0,
        "a target that already landed is not re-applied by later layouts"
    );
}

#[rouge_core::test]
fn virtual_list_reports_the_rows_in_view() {
    let visible = signal(0..0);
    let mut ui = TestUi::canvas(move || {
        let list = virtual_list(|| 1000, 20.0, |_| div().size_full())
            .track_rows(visible)
            .w(100.0)
            .h(100.0);
        div().size_full().child(list)
    });
    ui.update();
    assert_eq!(visible.get_untracked(), 0..5);
    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll(Point::new(0.0, -50.0));
    ui.update();
    assert_eq!(visible.get_untracked(), 2..8, "partly visible rows count");
}

#[rouge_core::test]
fn dragged_scrolling_rubber_bands_then_springs_back() -> TestResult {
    let handle = scroll_handle();
    let mut ui = scroller(handle, bands);
    ui.render()?;
    let stats = ui.stats();
    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll_drag(Point::new(30.0, 30.0));
    ui.advance(0.0);
    assert_eq!(handle.offset().x, 0.0, "nothing to scroll sideways");
    assert_eq!(handle.offset().y, -30.0, "pulled past the top");
    ui.scroll_drag(Point::new(0.0, 30.0));
    ui.advance(0.0);
    let pulled = handle.offset().y;
    assert!(
        pulled < -30.0 && pulled > -45.0,
        "further pulling meets resistance: {pulled}"
    );
    let img = ui.render()?;
    assert_eq!(
        (img.pixel(50, 10), img.pixel(50, 50)),
        (WHITE, RED),
        "the content follows the finger"
    );
    assert_eq!(ui.next_frame(), Wake::Idle, "and holds while it is held");

    ui.scroll_release();
    assert_eq!(ui.next_frame(), Wake::Now);
    ui.run(3.0);
    assert!(handle.offset().y.abs() < 0.01, "sprung back to the top");
    assert_eq!(ui.pixel(50, 10)?, RED);
    assert_eq!(ui.next_frame(), Wake::Idle);
    only_composited(ui.stats() - stats)?;
    Ok(())
}

#[rouge_core::test]
fn a_shrinking_extent_turns_a_glide_into_a_bounce() -> TestResult {
    let handle = scroll_handle();
    let height = signal(1000.0_f32);
    let mut ui = TestUiBuilder::default()
        .size(100.0, 100.0)
        .clear(Color::WHITE)
        .build(move || {
            scroll()
                .size_full()
                .scroll_handle(handle)
                .child(div().w_full().h(move || height.get()).bg(Color::RED))
        });
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 400.0, 0.05);
    ui.run(0.2);
    height.set(150.0);
    ui.advance(0.0);
    assert!(ui.is_animating(), "still moving");
    ui.run(5.0);
    assert!((handle.offset().y - 50.0).abs() < 0.01);
    assert!(!ui.is_animating());
    Ok(())
}

#[rouge_core::test]
fn releasing_a_scroll_drag_keeps_the_finger_momentum() {
    let handle = scroll_handle();
    let mut ui = scroller(handle, bands);
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 200.0, 0.05);
    ui.run(0.1);
    let coasting = handle.offset().y;
    assert!(
        coasting > 30.0 && coasting < 60.0,
        "still moving after release: {coasting}"
    );
    ui.run(5.0);
    let rest = handle.offset().y;
    assert!(
        (rest - 119.5).abs() < 0.2,
        "20 dragged plus 200/2 of momentum: {rest}"
    );
    assert_eq!(ui.next_frame(), Wake::Idle);
}

#[rouge_core::test]
fn a_flick_into_the_end_bounces_past_it_once_and_settles_without_more_input() {
    let handle = scroll_handle();
    let mut ui = scroller(handle, bands);
    ui.pointer_moved(Point::new(50.0, 50.0));
    for _ in 0..5 {
        ui.scroll_drag(Point::new(0.0, -30.0));
        ui.advance(FRAME);
    }
    ui.scroll_release();
    let mut trace = Vec::new();
    for _ in 0..60 {
        ui.advance(FRAME);
        trace.push(handle.offset().y);
    }
    let peak = trace.iter().copied().fold(f32::MIN, f32::max);
    assert!(
        peak > 220.0 && peak < 260.0,
        "the finger's speed carries it past the end: {peak}"
    );
    let at_peak = trace.iter().position(|y| *y == peak).unwrap_or_default();
    assert!(
        at_peak < 10 && trace[at_peak + 10] < peak - 15.0,
        "and it turns straight back instead of being held: {trace:?}"
    );
    assert!(
        (handle.offset().y - 200.0).abs() < 0.5,
        "settled on the end within a second: {trace:?}"
    );
    ui.run(1.0);
    assert_eq!(handle.offset().y, 200.0);
    assert_eq!(ui.next_frame(), Wake::Idle);
}

#[rouge_core::test]
fn a_scroll_drag_held_still_before_lifting_does_not_coast() {
    let handle = scroll_handle();
    let mut ui = scroller(handle, bands);
    ui.pointer_moved(Point::new(50.0, 50.0));
    for _ in 0..5 {
        ui.scroll_drag(Point::new(0.0, -10.0));
        ui.advance(FRAME);
    }
    ui.advance(0.2);
    ui.scroll_release();
    ui.run(1.0);
    assert_eq!(handle.offset().y, 50.0, "stays where it was let go");
    assert_eq!(ui.next_frame(), Wake::Idle);
}

#[rouge_core::test]
fn list_handle_scrolls_to_each_alignment_and_exposes_mounted_bounds() -> TestResult {
    let handle = virtual_list_handle();
    let mut ui = TestUi::new(move || {
        virtual_list(|| 100, 20.0, |_| div().size_full())
            .handle(handle)
            .w(100.0)
            .h(100.0)
    });
    for (align, offset, top) in [
        (Align::Top, 400.0, 0.0),
        (Align::Center, 360.0, 40.0),
        (Align::Bottom, 320.0, 80.0),
    ] {
        handle.scroll_to_row(20, align);
        ui.advance(0.0);
        assert_eq!(handle.scroll_handle().offset().y, offset);
        let bounds = handle.row_bounds(20).ok_or("row is mounted")?;
        assert_eq!(bounds.origin.y, top);
        assert_eq!(ui.bounds_at(bounds.center()), Some(bounds));
    }
    handle.scroll_to_row(19, Align::Visible);
    ui.advance(0.0);
    assert_eq!(handle.scroll_handle().offset().y, 320.0);
    handle.scroll_to_row(10, Align::Visible);
    ui.advance(0.0);
    assert_eq!(handle.scroll_handle().offset().y, 200.0);
    handle.scroll_to_row(20, Align::Visible);
    ui.advance(0.0);
    assert_eq!(handle.scroll_handle().offset().y, 320.0);
    assert_eq!(handle.row_top(20), 400.0);
    assert_eq!(handle.row_bounds(99), None);
    handle.scroll_to_row(1000, Align::Top);
    ui.advance(0.0);
    assert_eq!(handle.scroll_handle().offset().y, 1900.0);
    Ok(())
}

#[rouge_core::test]
fn list_reveal_leaves_space_for_an_overlay_at_the_top() -> TestResult {
    let handle = virtual_list_handle();
    let mut ui = TestUi::new(move || {
        virtual_list(|| 100, 20.0, |_| div().h(20.0))
            .measure_rows()
            .handle(handle)
            .w(100.0)
            .h(100.0)
    });
    handle.scroll_to_row(20, Align::Top);
    ui.advance(0.0);
    handle.reveal_row(20, 32.0);
    ui.advance(0.0);
    assert_eq!(
        handle.row_bounds(20).ok_or("row is mounted")?.origin.y,
        32.0
    );
    handle.reveal_row(80, 32.0);
    ui.advance(0.0);
    assert_eq!(
        handle.row_bounds(80).ok_or("row is mounted")?.origin.y,
        80.0
    );
    handle.reveal_row(0, 32.0);
    ui.advance(0.0);
    assert_eq!(handle.row_bounds(0).ok_or("row is mounted")?.origin.y, 0.0);
    Ok(())
}

#[rouge_core::test]
fn top_row_reports_the_first_fully_visible_row_once_after_wheel_scrolling() {
    let handle = virtual_list_handle();
    let mut ui = TestUi::new(move || {
        virtual_list(|| 100, 20.0, |_| div())
            .handle(handle)
            .size_full()
    });
    let top = handle.top_row();
    let (runs, bump) = counter();
    effect(move || {
        top.get();
        bump();
    });
    ui.pointer_moved(Point::new(10.0, 10.0));
    ui.scroll(Point::new(0.0, -20.0));
    ui.scroll(Point::new(0.0, -21.0));
    assert_eq!(top.get(), 0);
    ui.advance(0.0);
    assert_eq!(top.get(), 3);
    assert_eq!(runs.get(), 2);
}

#[rouge_core::test]
fn estimated_heights_resample_only_mounted_rows_and_preserve_the_anchor() {
    let (mounted, offscreen) = (signal(20.0), signal(20.0));
    let (runs, bump) = counter();
    let handle = virtual_list_handle();
    let mut ui = TestUi::new(move || {
        let height = move |index| {
            bump();
            match index {
                0 => offscreen.get(),
                19 => mounted.get(),
                _ => 20.0,
            }
        };
        virtual_list((|| 100).estimated(height), 20.0, |_| div().size_full())
            .handle(handle)
            .size_full()
    });
    handle.scroll_to(Point::new(0.0, 405.0));
    ui.advance(0.0);
    assert_eq!(handle.top_row().get(), 21);
    let before = runs.get();
    mounted.set(40.0);
    ui.advance(0.0);
    let sampled = runs.get() - before;
    assert!(
        sampled < 50,
        "only the mounted rows were sampled: {sampled}"
    );
    assert_eq!(handle.top_row().get(), 21);
    assert_eq!(handle.scroll_handle().offset().y, 425.0);
    assert_eq!(handle.row_top(20), 420.0);
    let before = runs.get();
    offscreen.set(40.0);
    ui.advance(0.0);
    assert_eq!(
        runs.get(),
        before,
        "a row that is not mounted is not sampled"
    );
    assert_eq!(handle.row_top(20), 420.0);
    handle.scroll_to(Point::ZERO);
    ui.advance(0.0);
    assert_eq!(handle.row_top(1), 40.0, "until it mounts again");
}

#[rouge_core::test]
fn rows_from_a_superseded_presentation_are_not_mounted() {
    let count = signal(1);
    let mut ui = TestUi::canvas(move || {
        virtual_list(
            (move || count.get()).keyed(|index| index),
            20.0,
            move |index| {
                assert!(index < count.get_untracked());
                div().size_full()
            },
        )
        .size_full()
    });
    count.set(100);
    count.set(1);
    ui.update();
}

#[rouge_core::test]
fn keyed_rows_refresh_the_view_and_pointer_target_at_the_same_index() -> TestResult {
    let replacement = signal(false);
    let clicked = signal(None);
    let mut ui = TestUi::canvas(move || {
        let identity = move |index| {
            let replaced = replacement.get() && (index == 0 || index == 50);
            (if replaced && index == 50 { 1000 } else { index }, replaced)
        };
        virtual_list((|| 100).keyed(identity), 20.0, move |index| {
            if replacement.get_untracked() && (index == 0 || index == 50) {
                div()
                    .size_full()
                    .bg(Color::BLUE)
                    .on_click(move |_| clicked.set(Some((index, true))))
            } else {
                div()
                    .size_full()
                    .bg(Color::RED)
                    .on_click(move |_| clicked.set(Some((index, false))))
            }
        })
        .size_full()
    });
    assert_eq!(ui.pixel(10, 10)?, RED);
    replacement.set(true);
    ui.update();
    assert_eq!(ui.pixel(10, 10)?, BLUE);
    ui.click_at(10.0, 10.0);
    assert_eq!(clicked.get(), Some((0, true)));
    ui.scroll(Point::new(0.0, -1000.0));
    ui.update();
    assert_eq!(ui.pixel(10, 10)?, BLUE);
    ui.click_at(10.0, 10.0);
    assert_eq!(clicked.get(), Some((50, true)));
    Ok(())
}

#[rouge_core::test]
fn keyed_edits_keep_mounted_rows_their_focus_and_a_partial_anchor() -> TestResult {
    let KeyedRows {
        mut ui,
        model,
        handle,
        mounts,
        pressed,
    } = keyed_rows(0..100).build();
    handle.scroll_to(Point::new(0.0, 405.0));
    ui.update();
    ui.click_on("id-22")?;
    let before = mounts.get();
    model.prepend((Id(100), 20.0));
    ui.update();
    assert_eq!(mounts.get() - before, 1);
    ui.press("enter");
    assert_eq!(pressed.get(), Some((22, 23)));
    batch(|| {
        model.move_to(&Id(22), 21);
        model.remove(&Id(0));
        model.update(&Id(22), |row| row.1 = 45.0);
    });
    ui.update();
    let anchor = handle.row_bounds(21).ok_or("anchor remains mounted")?;
    assert_eq!(anchor.origin.y, -5.0);
    assert_eq!(handle.row_top(21) - handle.row_top(20), 45.0);
    ui.press("enter");
    assert_eq!(pressed.get(), Some((22, 20)));
    batch(|| {
        model.remove(&Id(20));
        model.remove(&Id(21));
        model.move_to(&Id(23), 24);
    });
    ui.update();
    let successor = handle.row_bounds(24).ok_or("successor is mounted")?;
    assert_eq!(successor.origin.y, -5.0);
    assert!(ui.has_focus());
    Ok(())
}

#[test]
fn prepending_to_a_measured_keyed_list_reads_keys_near_the_viewport_only() {
    let [small, large] = [1_000, 100_000].map(|count| {
        let _rt = Runtime::new().enter();
        let KeyedRows {
            mut ui,
            model,
            handle,
            ..
        } = keyed_rows(0..count)
            .height(|id| if id % 3 == 0 { 35.0 } else { 20.0 })
            .build();
        handle.scroll_to_row(count / 2, Align::Top);
        ui.update();
        let before = KEY_READS.get();
        for id in count..count + 8 {
            model.prepend((Id(id), 20.0));
            ui.update();
        }
        let top = handle.top_row().get();
        assert_eq!(
            model
                .order()
                .with_untracked(|order| order.get(top).cloned()),
            Some(Id(count / 2))
        );
        KEY_READS.get() - before
    });
    assert!(
        small > 0 && large < 2 * small,
        "{small} and {large} key reads for eight prepends"
    );
}

#[rouge_core::test]
fn reinserting_a_key_in_a_batch_mounts_the_new_entry() -> TestResult {
    let KeyedRows {
        mut ui,
        model,
        handle,
        mounts,
        ..
    } = keyed_rows(1..3)
        .height(|id| if id == 1 { 40.0 } else { 20.0 })
        .build();
    assert_eq!(handle.row_top(1), 40.0);
    let before = mounts.get();
    batch(|| {
        model.remove(&Id(1));
        model.prepend((Id(1), 30.0));
    });
    ui.update();
    assert_eq!(mounts.get() - before, 1);
    let replacement = handle.row_bounds(0).ok_or("replacement mounted")?;
    assert_eq!(replacement.size.height, 30.0);
    Ok(())
}

#[rouge_core::test]
fn a_key_reinserted_out_of_view_forgets_the_height_measured_for_its_old_entry() -> TestResult {
    let KeyedRows {
        mut ui,
        model,
        handle,
        ..
    } = keyed_rows(0..100)
        .height(|id| if id == 1 { 100.0 } else { 20.0 })
        .build();
    assert_eq!(handle.row_top(2), 120.0);
    handle.scroll_to(Point::new(0.0, 1500.0));
    ui.update();
    batch(|| {
        model.remove(&Id(1));
        model.prepend((Id(1), 30.0));
        model.move_to(&Id(1), 1);
    });
    ui.update();
    assert!(
        handle.row_bounds(1).is_none(),
        "the new entry is not mounted"
    );
    assert_eq!(handle.row_top(2), 40.0, "so it is estimated");
    Ok(())
}

#[rouge_core::test]
fn keyed_anchor_survives_reorder_and_falls_forward_when_removed() -> TestResult {
    let ids = keyed_list(|id: &usize| *id);
    ids.extend(0..100);
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        virtual_list(ids, 20.0, |_| div().size_full())
            .handle(handle)
            .size_full()
    });
    handle.scroll_to(Point::new(0.0, 405.0));
    ui.update();
    batch(|| {
        ids.prepend(101);
        ids.prepend(100);
    });
    ui.update();
    assert_eq!(handle.scroll_handle().offset().y, 445.0);
    batch(|| {
        ids.move_to(&20, 40);
        ids.move_to(&38, 22);
    });
    ui.update();
    assert_eq!(
        handle
            .row_bounds(40)
            .ok_or("reordered anchor is mounted")?
            .origin
            .y,
        -5.0
    );
    batch(|| {
        ids.remove(&20);
        ids.remove(&39);
        ids.move_to(&40, 50);
        ids.move_to(&50, 40);
    });
    ui.update();
    assert_eq!(
        handle
            .row_bounds(50)
            .ok_or("surviving successor is mounted")?
            .origin
            .y,
        -5.0
    );
    Ok(())
}

#[rouge_core::test]
fn estimates_use_the_current_presentation_and_keep_the_keyed_anchor() -> TestResult {
    let model = keyed_list(|(id, _): &(usize, f32)| *id);
    model.extend((0..100).map(|id| (id, 20.0)));
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        let height = move |index| {
            let key = model.order().with(|order| order.get(index).copied());
            key.and_then(|key| model.with(&key, |row| row.1))
                .unwrap_or_default()
        };
        virtual_list(model.estimated(height), 20.0, |_| div().size_full())
            .handle(handle)
            .size_full()
    });
    handle.scroll_to(Point::new(0.0, 405.0));
    ui.update();
    batch(|| {
        model.retain(|(id, _)| *id < 50);
        model.prepend((100, 150.0));
    });
    ui.update();
    assert_eq!(handle.row_top(21), 550.0);
    assert_eq!(
        handle.row_bounds(21).ok_or("anchor is mounted")?.origin.y,
        -5.0
    );
    Ok(())
}

#[rouge_core::test]
fn measured_rows_keep_the_partial_anchor_and_align_using_actual_heights() -> TestResult {
    let expanded = signal(false);
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        virtual_list(
            || 100,
            20.0,
            move |index| {
                div().h(move || match index {
                    19 if expanded.get() => 50.0,
                    70 => 60.0,
                    _ => 20.0,
                })
            },
        )
        .measure_rows()
        .handle(handle)
        .size_full()
    });
    handle.scroll_to(Point::new(0.0, 405.0));
    ui.update();
    expanded.set(true);
    ui.update();
    assert_eq!(handle.row_top(20), 430.0);
    assert_eq!(handle.scroll_handle().offset().y, 435.0);
    assert_eq!(
        handle.row_bounds(20).ok_or("anchor is mounted")?.origin.y,
        -5.0
    );
    handle.scroll_to_row(70, Align::Center);
    ui.update();
    let row = handle.row_bounds(70).ok_or("centered row is mounted")?;
    assert_eq!(row.size.height, 60.0);
    assert_eq!(row.origin.y, 20.0);
    handle.scroll_to_row(70, Align::Bottom);
    ui.update();
    assert_eq!(
        handle
            .row_bounds(70)
            .ok_or("bottom-aligned row is mounted")?
            .origin
            .y,
        40.0
    );
    assert!(
        !ui.update(),
        "measurement settles without keeping the list dirty"
    );
    Ok(())
}

#[rouge_core::test]
fn a_row_request_aligns_to_the_height_a_row_has_once_remounted_not_its_cached_one() -> TestResult {
    let tall = signal(true);
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        virtual_list(
            || 200,
            20.0,
            move |index| div().h(move || if index == 5 && tall.get() { 80.0 } else { 20.0 }),
        )
        .measure_rows()
        .handle(handle)
        .size_full()
    });
    assert_eq!(handle.row_top(6), 180.0);
    handle.scroll_to(Point::new(0.0, 2000.0));
    ui.update();
    for (align, height, top) in [
        (Align::Bottom, 20.0, 80.0),
        (Align::Center, 80.0, 10.0),
        (Align::Bottom, 80.0, 20.0),
    ] {
        assert!(handle.row_bounds(5).is_none());
        tall.set(height == 80.0);
        handle.scroll_to_row(5, align);
        ui.update();
        let row = handle.row_bounds(5).ok_or("requested row is mounted")?;
        assert_eq!((row.size.height, row.origin.y), (height, top));
        assert!(!ui.update(), "the request settles");
        handle.scroll_handle().scroll_to(Point::new(0.0, 2000.0));
        ui.update();
        assert_eq!(handle.scroll_handle().offset().y, 2000.0);
    }
    Ok(())
}

#[rouge_core::test]
fn a_row_that_grows_is_measured_and_laid_out_again_before_the_frame_is_painted() -> TestResult {
    let grown = signal(false);
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        virtual_list(
            || 100,
            20.0,
            move |index| {
                div().h(move || {
                    if index == 2 && grown.get() {
                        60.0
                    } else {
                        20.0
                    }
                })
            },
        )
        .measure_rows()
        .handle(handle)
        .size_full()
    });
    let ((), work) = ui.measure(|_| grown.set(true))?;
    work.at_most(&[("layouts", 2), ("paints", 1)])?;
    assert_eq!(handle.row_top(3), 100.0);
    assert_eq!(handle.scroll_handle().extent().content.height, 2040.0);
    Ok(())
}

#[rouge_core::test]
fn hiding_a_measured_list_and_showing_it_again_keeps_its_measured_heights() {
    let hide = signal(false);
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        let row = |index: usize| div().h(if index.is_multiple_of(2) { 30.0 } else { 20.0 });
        let list = virtual_list(|| 200, 20.0, row)
            .measure_rows()
            .handle(handle)
            .size_full();
        div()
            .size_full()
            .when(move || hide.get(), Styled::hidden)
            .child(list)
    });
    handle.scroll_to_row(40, Align::Top);
    ui.update();
    let measured = [1, 41, 50].map(|row| handle.row_top(row));
    assert_eq!(
        measured[0], 30.0,
        "the first row was measured on the first screen"
    );
    hide.set(true);
    ui.update();
    assert_eq!([1, 41, 50].map(|row| handle.row_top(row)), measured);
    hide.set(false);
    ui.update();
    assert_eq!([1, 41, 50].map(|row| handle.row_top(row)), measured);
}

#[rouge_core::test]
fn a_measured_list_inside_a_row_of_another_measures_only_its_own_rows() {
    let grown = signal(false);
    let (outer, inner) = (virtual_list_handle(), virtual_list_handle());
    let mut ui = TestUiBuilder::default().size(100.0, 200.0).build(move || {
        virtual_list(
            || 100,
            20.0,
            move |index| {
                if index == 0 {
                    let height = move |index| {
                        if index == 1 && grown.get() {
                            45.0
                        } else {
                            15.0
                        }
                    };
                    virtual_list(|| 50, 20.0, move |index| div().h(move || height(index)))
                        .measure_rows()
                        .handle(inner)
                        .h(90.0)
                        .into_any()
                } else {
                    div().h(30.0).into_any()
                }
            },
        )
        .measure_rows()
        .handle(outer)
        .size_full()
    });
    assert_eq!([1, 2].map(|row| outer.row_top(row)), [90.0, 120.0]);
    assert_eq!([1, 2].map(|row| inner.row_top(row)), [15.0, 30.0]);
    grown.set(true);
    ui.update();
    assert_eq!([1, 2].map(|row| outer.row_top(row)), [90.0, 120.0]);
    assert_eq!([1, 2].map(|row| inner.row_top(row)), [15.0, 60.0]);
}

#[test]
fn measuring_rows_costs_no_more_reactive_nodes_than_fixed_heights() {
    let [fixed, measured] = [false, true].map(|measuring| {
        let _rt = Runtime::new().enter();
        let handle = virtual_list_handle();
        let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
            let list = virtual_list(|| 10_000, 20.0, |_| div().h(20.0))
                .handle(handle)
                .size_full();
            if measuring { list.measure_rows() } else { list }
        });
        let built = ui.stats().reactive.nodes_created;
        handle.scroll_to_row(5_000, Align::Top);
        ui.update();
        assert_eq!(handle.top_row().get(), 5_000);
        (built, ui.stats().reactive.nodes_created - built)
    });
    assert!(
        measured.0 <= fixed.0 && measured.1 <= fixed.1,
        "nodes to build and to remount: fixed {fixed:?}, measured {measured:?}"
    );
}

#[rouge_core::test]
fn measured_list_reflows_wrapped_text() {
    let font = signal(16.0);
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        virtual_list(
            || 200,
            20.0,
            move |index| {
                if index == 0 {
                    text("This paragraph wraps to several lines at a narrow width")
                        .text_size(font)
                        .into_any()
                } else {
                    div().h(20.0).into_any()
                }
            },
        )
        .measure_rows()
        .handle(handle)
        .size_full()
    });
    let narrow = handle.row_top(1);
    assert!(narrow > 20.0);
    ui.set_size(Size::new(250.0, 100.0));
    ui.update();
    let wide = handle.row_top(1);
    assert!(wide < narrow);
    font.set(26.0);
    ui.update();
    assert!(handle.row_top(1) > wide);
    handle.scroll_to_row(100, Align::Top);
    ui.update();
    assert!(handle.row_bounds(0).is_none());
    for width in [100.0, 250.0, 100.0] {
        ui.set_size(Size::new(width, 100.0));
        ui.update();
        assert_eq!(handle.scroll_handle().offset().y, 2000.0);
    }
}

#[rouge_core::test]
fn padding_a_measured_list_at_the_same_width_invalidates_its_offscreen_cache() {
    let padding = signal(0.0);
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(250.0, 100.0).build(move || {
        virtual_list(
            || 200,
            20.0,
            move |index| {
                if index == 0 {
                    text("This paragraph wraps to several lines at a narrow width").into_any()
                } else {
                    div().h(20.0).into_any()
                }
            },
        )
        .measure_rows()
        .handle(handle)
        .size_full()
        .px(move || padding.get())
    });
    let wide = handle.row_top(1);
    assert!(wide > 20.0);
    handle.scroll_to_row(100, Align::Top);
    ui.update();
    assert!(handle.row_bounds(0).is_none());
    assert_eq!(handle.row_top(1), wide);
    padding.set(75.0);
    ui.update();
    assert_eq!(handle.row_top(1), 20.0);
    handle.scroll_to_row(0, Align::Top);
    ui.update();
    assert!(handle.row_top(1) > wide);
}

#[rouge_core::test]
fn offscreen_measurements_follow_identity_but_not_content_revision() {
    let rows = SwappedRows {
        swapped: signal(false),
        changed: signal(false),
    };
    let SwappedRows { swapped, changed } = rows;
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        virtual_list(rows, 20.0, move |index| {
            let special = rows.id(index) == 0;
            div().h(if !special {
                20.0
            } else if changed.get_untracked() {
                30.0
            } else {
                80.0
            })
        })
        .measure_rows()
        .handle(handle)
        .size_full()
    });
    assert_eq!(handle.row_top(1), 80.0);
    handle.scroll_to_row(100, Align::Top);
    ui.update();
    assert!(handle.row_bounds(0).is_none());
    swapped.set(true);
    ui.update();
    assert_eq!(handle.row_top(1), 20.0);
    assert_eq!(handle.row_top(6), 180.0);
    assert!(handle.row_bounds(5).is_none());
    changed.set(true);
    ui.update();
    assert_eq!(handle.row_top(6), 120.0);
    assert_eq!(handle.top_row().get(), 100);
    handle.scroll_to_row(5, Align::Top);
    ui.update();
    assert_eq!(handle.row_top(6), 130.0);
    assert_eq!(handle.top_row().get(), 5);
}

#[rouge_core::test]
fn a_measured_row_estimated_at_zero_still_mounts_and_is_measured() -> TestResult {
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        virtual_list((|| 100).estimated(|_| 0.0), 20.0, |_| div().h(30.0))
            .measure_rows()
            .handle(handle)
            .size_full()
    });
    ui.update();
    let first = handle.row_bounds(0).ok_or("the first row is mounted")?;
    assert_eq!(first.size.height, 30.0);
    assert_eq!(handle.row_top(3), 90.0);
    Ok(())
}

#[rouge_core::test]
fn ten_million_rows_of_one_height_place_and_reveal_any_row() -> TestResult {
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        virtual_list(|| 10_000_000, 16.0, |_| div())
            .handle(handle)
            .size_full()
    });
    assert_eq!(
        handle.scroll_handle().extent().content.height,
        160_000_000.0
    );
    assert_eq!(handle.row_top(9_000_000), 144_000_000.0);
    handle.scroll_to_row(9_000_000, Align::Top);
    ui.update();
    assert_eq!(handle.top_row().get(), 9_000_000);
    let row = handle.row_bounds(9_000_000).ok_or("the row is mounted")?;
    assert_eq!((row.origin.y, row.size.height), (0.0, 16.0));
    assert!(handle.row_bounds(8_000_000).is_none());
    Ok(())
}

#[rouge_core::test]
fn sparse_estimates_in_a_million_rows_offset_every_row_after_them() -> TestResult {
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        let height = |index: usize| if index % 1000 == 999 { 32.0 } else { 16.0 };
        virtual_list((|| 1_000_000).estimated(height), 16.0, |_| div())
            .handle(handle)
            .size_full()
    });
    assert_eq!(handle.row_top(999), 15_984.0);
    assert_eq!(handle.row_top(1000), 16_016.0);
    assert_eq!(handle.row_top(900_000), 14_414_400.0);
    assert_eq!(handle.scroll_handle().extent().content.height, 16_016_000.0);
    handle.scroll_to_row(900_000, Align::Top);
    ui.update();
    assert_eq!(handle.top_row().get(), 900_000);
    let row = handle.row_bounds(900_000).ok_or("the row is mounted")?;
    assert_eq!(row.origin.y, 0.0);
    Ok(())
}

#[rouge_core::test]
fn measured_heights_follow_their_rows_through_prepends_and_removals_in_a_long_list() -> TestResult {
    let KeyedRows {
        mut ui,
        model,
        handle,
        ..
    } = keyed_rows(0..100_000)
        .height(|id| {
            if id < 50_000 && id % 3 == 0 {
                35.0
            } else {
                20.0
            }
        })
        .build();
    for target in [0, 40_000, 99_990] {
        handle.scroll_to_row(target, Align::Top);
        ui.update();
    }
    assert_eq!(
        [40_002, 40_003].map(|row| handle.row_top(row + 1) - handle.row_top(row)),
        [35.0, 20.0],
        "rows measured on an earlier screen keep their heights"
    );
    let probes = [1, 7, 39_999, 40_003, 40_020, 70_000, 99_995, 100_000];
    let before = probes.map(|row| handle.row_top(row));
    let offset = handle.scroll_handle().offset().y;
    batch(|| {
        model.prepend((Id(100_000), 50.0));
        model.prepend((Id(100_001), 20.0));
    });
    ui.update();
    assert_eq!(
        handle.row_top(2),
        40.0,
        "rows prepended out of view are estimated"
    );
    assert_eq!(probes.map(|row| handle.row_top(row + 2) - 40.0), before);
    assert_eq!(handle.scroll_handle().offset().y, offset + 40.0);
    model.remove(&Id(40_002));
    ui.update();
    let shifted = probes.map(|row| {
        if row > 40_002 {
            handle.row_top(row + 1) - 40.0 + 35.0
        } else {
            handle.row_top(row + 2) - 40.0
        }
    });
    assert_eq!(shifted, before, "a removed row takes only its own height");
    assert_eq!(
        handle.scroll_handle().extent().content.height,
        handle.row_top(100_001)
    );
    Ok(())
}

#[rouge_core::test]
fn hidden_rows_and_zero_viewports_do_not_mount_offscreen_content() {
    let count = signal(100_000);
    let visible = signal(0..0);
    let (mounts, bump) = counter();
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        virtual_list(
            (move || count.get()).estimated(|i| if i == 0 || i == 99_999 { 20.0 } else { 0.0 }),
            0.0,
            move |_| {
                bump();
                div().size_full()
            },
        )
        .track_rows(visible)
        .handle(handle)
        .size_full()
    });
    assert_eq!(mounts.get(), 2);
    assert_eq!(handle.scroll_handle().extent().content.height, 100.0);
    assert!(handle.row_bounds(1).is_none());
    ui.set_size(Size::new(100.0, 0.0));
    ui.update();
    assert!(visible.get().is_empty());
    assert!(handle.row_bounds(0).is_none());
    batch(|| {
        count.set(0);
        handle.scroll_to_row(10, Align::Top);
    });
    ui.set_size(Size::new(100.0, 100.0));
    ui.update();
    assert!(visible.get().is_empty());
    assert_eq!(handle.top_row().get(), 0);
    assert_eq!(handle.row_top(100), 0.0);
    assert_eq!(mounts.get(), 2);
}

#[rouge_core::test]
fn scrolling_a_large_measured_list_only_identifies_and_mounts_nearby_rows() {
    let (identities, identify) = counter();
    let (mounts, mount) = counter();
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        let rows = (|| 100_000).keyed(move |index| {
            identify();
            index
        });
        virtual_list(rows, 20.0, move |index| {
            mount();
            div().h(if index % 2 == 0 { 20.0 } else { 24.0 })
        })
        .measure_rows()
        .handle(handle)
        .size_full()
    });
    let built = identities.get();
    assert!(built <= 100, "{built} keys were read to build the list");
    assert!(mounts.get() <= 24);
    let nodes = ui.stats().elements;
    for target in [50_000, 98_000, 20_000, 50_000] {
        let before = mounts.get();
        handle.scroll_to_row(target, Align::Top);
        ui.update();
        assert_eq!(handle.top_row().get(), target);
        assert!(mounts.get() - before <= 32);
        assert!(ui.stats().elements <= nodes + 32);
        assert!(handle.row_bounds(target).is_some());
    }
    let read = identities.get();
    assert!(read <= 1_000, "{read} keys were read across four jumps");
}

#[rouge_core::test]
fn sticky_layers_pin_within_their_range_of_the_scroll_offset() {
    let sticky = Link::Sticky {
        lo: 100.0,
        hi: 300.0,
    };
    assert_eq!(
        linked_y(sticky, [0.0, 200.0, 500.0]),
        [Some(100.0), Some(0.0), Some(-200.0)]
    );
}

#[rouge_core::test]
fn linear_links_translate_by_a_clamped_multiple_of_the_offset() {
    let linear = Link::Linear {
        factor: 0.25,
        max: 40.0,
        horizontal: false,
    };
    assert_eq!(
        linked_y(linear, [0.0, 100.0, 800.0]),
        [Some(0.0), Some(25.0), Some(40.0)]
    );
}

#[rouge_core::test]
fn scrolling_swaps_rows_in_and_out_in_the_same_frame() {
    let mut ui = TestUiBuilder::default().size(200.0, 130.0).build(|| {
        virtual_list(
            || 1000,
            20.0,
            |index| text(format!("row {index}")).into_any(),
        )
        .size_full()
    });
    ui.pointer_moved(Point::new(100.0, 60.0));
    ui.scroll(Point::new(0.0, -400.0));
    ui.advance(0.0);
    let mut swaps = 0;
    for _ in 0..80 {
        let before = ui.stats();
        ui.scroll(Point::new(0.0, -20.0));
        ui.advance(0.016);
        let frame = ui.stats() - before;
        assert_eq!(
            frame.elements_created > 0,
            frame.elements_removed > 0,
            "rows mount and unmount together: {frame:?}"
        );
        swaps += usize::from(frame.elements_created > 0);
    }
    assert!(swaps > 0 && swaps < 40, "{swaps} frames swapped rows");
}

#[rouge_core::test]
fn scrolling_within_mounted_rows_does_no_layout_paint_or_building() {
    let mut ui = TestUiBuilder::default().size(200.0, 200.0).build(|| {
        virtual_list(
            || 1000,
            20.0,
            |index| text(format!("row {index}")).into_any(),
        )
        .size_full()
    });
    ui.pointer_moved(Point::new(100.0, 100.0));
    ui.advance(0.0);
    let mut quiet = 0;
    for _ in 0..60 {
        let before = ui.stats();
        ui.scroll(Point::new(0.0, -7.0));
        ui.advance(0.016);
        let frame = ui.stats() - before;
        if frame.elements_created + frame.elements_removed > 0 {
            continue;
        }
        quiet += 1;
        assert_eq!(
            (
                frame.layouts,
                frame.layer_paints,
                frame.reactive.nodes_created
            ),
            (0, 0, 0),
            "{frame:?}"
        );
        assert!(
            frame.reactive.effects_run + frame.reactive.memos_run <= 8,
            "{frame:?}"
        );
    }
    assert!(quiet > 30, "{quiet} quiet frames");
}

#[rouge_core::test]
fn a_following_list_sticks_to_its_end_until_scrolled_up_and_resumes_at_the_bottom() {
    let (count, following) = (signal(20_usize), signal(true));
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        virtual_list(
            move || count.get(),
            20.0,
            |index| div().test_id(format!("row-{index}")).h(20.0),
        )
        .follow_end(following)
        .size_full()
    });
    let bottom = |ui: &mut TestUi, index: usize| {
        ui.advance(0.0);
        ui.bounds_of(&format!("row-{index}"))
            .map(|bounds| bounds.max().y)
    };
    assert_eq!(bottom(&mut ui, 19), Some(100.0));
    count.set(25);
    assert_eq!(bottom(&mut ui, 24), Some(100.0), "new rows stay in view");
    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll(Point::new(0.0, 60.0));
    ui.advance(0.0);
    assert!(!following.get(), "scrolling up stops following");
    count.set(30);
    assert_ne!(
        bottom(&mut ui, 29),
        Some(100.0),
        "and new rows no longer pull the list"
    );
    following.set(true);
    assert_eq!(bottom(&mut ui, 29), Some(100.0));
}

#[rouge_core::test]
fn a_fling_keeps_its_momentum_when_rows_measured_above_it_reanchor_the_list() -> TestResult {
    let handle = virtual_list_handle();
    let mut ui = TestUi::new(move || {
        virtual_list(|| 400, 20.0, |_| div().h(50.0))
            .measure_rows()
            .handle(handle)
            .w(100.0)
            .h(100.0)
    });
    handle.scroll_to_row(200, Align::Top);
    ui.run(0.1);
    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll_drag(Point::new(0.0, 10.0));
    ui.advance(0.05);
    ui.scroll_drag(Point::new(0.0, 50.0));
    ui.scroll_release();
    ui.run(0.25);
    let coasting = handle.top_row().get_untracked();
    assert!(coasting < 199, "the flick moved up the list: {coasting}");
    ui.run(4.0);
    let rest = handle.top_row().get_untracked();
    assert!(
        rest + 4 <= coasting,
        "1000px/s coasts 500px in all, past the rows measured on the way: {coasting} then {rest}"
    );
    assert_eq!(ui.next_frame(), Wake::Idle);
    Ok(())
}

#[rouge_core::test]
fn a_fling_keeps_a_virtual_list_mounting_rows_until_it_settles_without_more_input() {
    let (mut ui, mounted, _, _) = rows(100_000);
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 2000.0, 0.05);
    let mut frames = 0;
    while let Some(wait) = until_woken(&ui)
        && frames < 600
    {
        ui.advance(wait);
        frames += 1;
    }
    let first = mounted.borrow().first().copied().unwrap_or_default();
    assert!(
        first >= 30,
        "rows were swapped in as it coasted, not only when input arrived: {first}"
    );
    assert!(frames < 600, "and the UI went idle once it settled");
}

#[rouge_core::test]
fn a_fling_through_a_virtual_list_wakes_the_ui_only_where_its_mounted_rows_run_out() -> TestResult {
    let (mut ui, mounted, _, list) = rows(100_000);
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 2000.0, 0.05);
    ui.advance(0.0);
    let Wake::At(wake) = ui.next_frame() else {
        return Err(format!("the list asked for every frame: {:?}", ui.busy()).into());
    };
    assert!(
        wake > ui.time() + FRAME,
        "the first wake waits for the fence: {wake} at {}",
        ui.time()
    );
    let coast = coast(&mut ui, &mounted, list, 100_000)?;
    assert_eq!(
        (coast.followed, coast.late),
        (0, 0),
        "no frame asked for the UI thread, and each remount was scheduled: {coast:?}"
    );
    assert!(
        coast.remounts > 2 && coast.remounts * 4 < coast.frames,
        "{coast:?}"
    );
    let first = mounted.borrow().first().copied().unwrap_or_default();
    assert!(first >= 30, "rows were swapped in as it coasted: {first}");
    Ok(())
}

#[rouge_core::test]
fn a_fling_into_the_end_of_a_virtual_list_keeps_its_rows_mounted_through_the_bounce() -> TestResult
{
    let (mut ui, mounted, _, list) = rows(60);
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 4000.0, 0.05);
    ui.advance(0.0);
    let coast = coast(&mut ui, &mounted, list, 60)?;
    assert_eq!((coast.followed, coast.late), (0, 0), "{coast:?}");
    assert_eq!(
        list.scroll_handle().offset().y,
        1100.0,
        "it came to rest at the end"
    );
    assert_eq!(mounted.borrow().last(), Some(&59));
    Ok(())
}

#[rouge_core::test]
fn an_effect_reading_a_virtual_lists_offset_still_updates_every_frame() {
    let (mut ui, _, _, list) = rows(100_000);
    let seen = signal(0.0);
    effect(move || seen.set(list.scroll_handle().offset().y));
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 2000.0, 0.05);
    for _ in 0..10 {
        assert_eq!(ui.next_frame(), Wake::Now);
        let before = seen.get_untracked();
        ui.advance(FRAME);
        assert!(seen.get_untracked() > before, "{before} each frame");
    }
}

#[rouge_core::test]
fn an_effect_watching_a_virtual_lists_top_row_wakes_once_for_each_row_it_passes() -> TestResult {
    let (mut ui, _, _, list) = rows(100_000);
    let (top, (runs, bump)) = (list.top_row(), counter());
    effect(move || {
        top.get();
        bump();
    });
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 300.0, 0.05);
    ui.advance(0.0);
    let (mut frames, mut quiet) = (0, 0);
    while ui.is_animating() && frames < 600 {
        assert_ne!(ui.next_frame(), Wake::Now, "{:?}", ui.busy());
        let (row, ran) = (top.get_untracked(), runs.get());
        let (_, work) = ui.measure(|ui| ui.advance(FRAME))?;
        frames += 1;
        let y = list.scroll_handle().offset().y;
        assert_eq!(top.get_untracked(), (y / 20.0).ceil() as usize, "at {y}");
        if top.get_untracked() == row {
            work.at_most(&[("layouts", 0), ("paints", 0), ("reactive.effects_run", 0)])?;
            assert_eq!(runs.get(), ran);
            quiet += 1;
        } else {
            assert_eq!(runs.get(), ran + 1, "one wake for the row at {y}");
        }
    }
    let passed = top.get_untracked() as u32;
    assert!(passed >= 5, "the fling passed several rows: {passed}");
    assert!(runs.get() <= passed + 1, "{} runs", runs.get());
    assert!(quiet > frames / 2, "{quiet} quiet frames of {frames}");
    Ok(())
}

#[rouge_core::test]
fn reading_a_virtual_lists_top_row_once_leaves_its_fling_on_the_compositor() {
    let (mut ui, _, _, list) = rows(100_000);
    assert_eq!(list.top_row().get_untracked(), 0);
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 2000.0, 0.05);
    ui.advance(0.0);
    assert_ne!(ui.next_frame(), Wake::Now, "{:?}", ui.busy());
    ui.advance(0.1);
    assert_ne!(ui.next_frame(), Wake::Now, "{:?}", ui.busy());
    assert!(
        list.top_row().get_untracked() > 5,
        "an untracked read still sees the live row"
    );
}

#[test]
fn a_large_virtual_list_builds_and_updates_without_work_for_every_row() {
    let [small, large] = [1_000, 100_000].map(|count| {
        let _rt = Runtime::new().enter();
        let (keys, key) = counter();
        let (estimates, estimate) = counter();
        let tall = signal(3_usize);
        let handle = virtual_list_handle();
        let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
            let rows = (move || count)
                .keyed(move |index| {
                    key();
                    index
                })
                .estimated(move |index| {
                    estimate();
                    if index == tall.get() { 40.0 } else { 20.0 }
                });
            virtual_list(rows, 20.0, |_| div().size_full())
                .handle(handle)
                .size_full()
        });
        let built = ui.stats().reactive.nodes_created;
        assert_eq!(handle.row_top(4), 100.0);
        let before = (keys.get(), estimates.get(), ui.stats().reactive);
        tall.set(5);
        ui.update();
        assert_eq!(handle.row_top(6), 140.0);
        let after = ui.stats().reactive - before.2;
        let reads = (keys.get() - before.0, estimates.get() - before.1);
        (built, reads, after.nodes_created)
    });
    assert_eq!(small.1, large.1, "keys and estimates read for one update");
    assert!(large.1.0 + large.1.1 < 100, "{:?}", large.1);
    assert!(
        large.0 <= small.0 + 16 && large.2 <= small.2,
        "reactive nodes for 1,000 and 100,000 rows: {small:?} {large:?}"
    );
}

#[rouge_core::test]
fn a_pinned_row_stays_mounted_in_place_while_the_list_scrolls_far_away() -> TestResult {
    let (mounts, mounted) = counter();
    let pinned = signal(3_usize);
    let handle = virtual_list_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        let row = move |index: usize| {
            if index == 3 {
                mounted();
            }
            div().test_id(format!("row-{index}")).h(20.0)
        };
        virtual_list(|| 10_000, 20.0, row)
            .pinned(move || vec![pinned.get()])
            .handle(handle)
            .size_full()
    });
    assert_eq!(ui.rect_of("row-3")?.origin.y, 60.0);
    handle.scroll_to_row(5_000, Align::Top);
    ui.advance(0.0);
    assert_eq!(handle.top_row().get(), 5_000);
    assert_eq!(ui.rect_of("row-3")?.origin.y, 60.0 - 5_000.0 * 20.0);
    assert_eq!(ui.rect_of("row-5000")?.origin.y, 0.0);
    assert!(ui.rect_of("row-30").is_err(), "only the pinned row stays");
    let (scroll_back, elements) = (Point::new(0.0, 0.0), ui.stats().elements);
    handle.scroll_to(scroll_back);
    ui.advance(0.0);
    assert_eq!(ui.rect_of("row-3")?.origin.y, 60.0);
    assert_eq!(mounts.get(), 1, "the pinned row never remounted");
    assert!(ui.stats().elements <= elements);

    pinned.set(9_000);
    ui.advance(0.0);
    assert_eq!(ui.rect_of("row-9000")?.origin.y, 9_000.0 * 20.0);
    Ok(())
}

#[rouge_core::test]
fn a_fixed_link_holds_a_child_still_on_x_while_its_scroller_pans() -> TestResult {
    let (clicks, clicked) = counter();
    let handle = scroll_handle();
    let mut ui = TestUiBuilder::default().size(100.0, 100.0).build(move || {
        let fixed = Link::Fixed { x: true, y: false };
        let gutter = div()
            .test_id("gutter")
            .absolute()
            .left(0.0)
            .top(20.0)
            .w(20.0)
            .h(20.0)
            .linked(handle, fixed)
            .on_click(move |_| clicked());
        let wide = div()
            .test_id("wide")
            .relative()
            .w(400.0)
            .h(400.0)
            .child(gutter);
        scroll().size_full().scroll_handle(handle).child(wide)
    });
    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll(Point::new(-60.0, -30.0));
    ui.advance(0.0);
    assert_eq!(handle.offset(), Point::new(60.0, 30.0));
    assert_eq!(ui.rect_of("wide")?.origin, Point::new(-60.0, -30.0));
    assert_eq!(ui.rect_of("gutter")?.origin, Point::new(0.0, -10.0));
    ui.click(Point::new(10.0, -5.0 + 10.0));
    assert_eq!(clicks.get(), 1, "hits land where it is drawn");
    Ok(())
}

#[rouge_core::test]
fn an_axis_locked_drag_leaves_the_other_axis_to_a_touch_pan() {
    let (mut ui, handle, dragged) = swipe_row_in_a_scroller(DragAxis::Horizontal);
    ui.swipe(Point::new(50.0, 80.0), Point::new(50.0, 30.0));
    assert_eq!(dragged.get_untracked(), 0.0, "a vertical pan is not a drag");
    assert!(handle.offset().y > 0.0, "it scrolls the list");
    ui.run(5.0);
    let rested = handle.offset().y;
    ui.swipe(Point::new(80.0, 50.0), Point::new(30.0, 50.0));
    assert_eq!(dragged.get_untracked(), -50.0, "a sideways swipe drags");
    assert_eq!(handle.offset().y, rested, "and scrolls nothing");
}

#[rouge_core::test]
fn an_axis_locked_drag_yields_to_a_scroller_that_can_still_move() {
    let (mut ui, handle, dragged) = swipe_row_in_a_scroller(DragAxis::Vertical);
    ui.swipe(Point::new(50.0, 80.0), Point::new(50.0, 30.0));
    assert_eq!(dragged.get_untracked(), 0.0);
    assert!(handle.offset().y > 0.0, "the list scrolls first");
    handle.scroll_to(Point::ZERO);
    ui.run(5.0);
    ui.swipe(Point::new(50.0, 30.0), Point::new(50.0, 80.0));
    assert_eq!(
        (dragged.get_untracked(), handle.offset().y),
        (50.0, 0.0),
        "at its top edge the list cannot move down, so the drag takes the pull"
    );
}

#[rouge_core::test]
fn a_touch_pan_scrolls_without_clicking_and_flings_on_release() {
    let (mut ui, handle, clicks) = touch_scroller();
    ui.touch(TouchPhase::Start, Point::new(50.0, 80.0));
    for y in [70.0, 50.0, 30.0] {
        ui.advance(0.01);
        ui.touch(TouchPhase::Move, Point::new(50.0, y));
    }
    ui.advance(0.0);
    assert_eq!(handle.offset().y, 50.0, "content follows the finger");
    ui.touch(TouchPhase::End, Point::new(50.0, 30.0));
    ui.run(0.1);
    assert!(
        handle.offset().y > 50.0,
        "keeps moving after the finger lifts"
    );
    ui.run(5.0);
    assert_eq!(clicks.get(), 0, "a pan is not a tap");
    assert_eq!(ui.next_frame(), Wake::Idle);
}

#[rouge_core::test]
fn a_scroll_handle_reads_live_fling_offset_without_waking_the_ui_unless_followed() {
    let (handle, watching, seen) = (scroll_handle(), signal(false), signal(Point::ZERO));
    let mut ui = TestUi::canvas(move || {
        div()
            .size_full()
            .child(
                scroll()
                    .w(100.0)
                    .h(100.0)
                    .scroll_handle(handle)
                    .child(bands()),
            )
            .child(show(
                move || watching.get(),
                move || {
                    effect(move || seen.set(handle.offset()));
                    div()
                },
            ))
    });
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 200.0, 0.05);
    ui.advance(FRAME);
    assert_eq!(
        ui.next_frame(),
        Wake::Idle,
        "unfollowed scroll flings run on the compositor"
    );
    ui.advance(0.1);
    let live = handle.offset().y;
    assert!(
        live > 30.0 && live < 65.0,
        "pull-on-read offset is exact mid-fling: {live}"
    );
    assert_eq!(ui.next_frame(), Wake::Idle);

    watching.set(true);
    ui.advance(FRAME);
    assert_eq!(
        ui.next_frame(),
        Wake::Now,
        "an observed offset opts into per-frame updates"
    );
    ui.advance(FRAME);
    assert!(seen.get_untracked().y > live);

    watching.set(false);
    ui.advance(FRAME);
    assert_eq!(
        ui.next_frame(),
        Wake::Idle,
        "disposing the follower scope returns the fling to the compositor"
    );
}

#[rouge_core::test]
fn a_fenced_reader_sleeps_through_a_fling_and_wakes_on_the_frame_it_crosses() {
    let handle = scroll_handle();
    let mut ui = scroller(handle, || div().h(4000.0));
    let (past, (runs, bump)) = (handle.y_above(150.0), counter());
    effect(move || {
        past.get();
        bump();
    });
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 1000.0, 0.05);
    ui.advance(0.0);
    let crossings = follow_fenced(&mut ui, &runs, || handle.offset().y > 150.0);
    assert_eq!(crossings, 1, "it woke once, on the frame it crossed");
    assert!(past.get_untracked());
    assert_eq!(runs.get(), 2);
}

#[rouge_core::test]
fn a_fenced_reader_wakes_for_a_bounce_that_overshoots_its_threshold_and_again_as_it_returns() {
    let handle = scroll_handle();
    let mut ui = scroller(handle, || div().h(600.0));
    let (past, (runs, bump)) = (handle.y_above(510.0), counter());
    effect(move || {
        past.get();
        bump();
    });
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 4000.0, 0.05);
    ui.advance(0.0);
    let crossings = follow_fenced(&mut ui, &runs, || handle.offset().y > 510.0);
    assert_eq!(crossings, 2, "out past the end and back again");
    assert_eq!(handle.offset().y, 500.0, "it came to rest at the end");
    assert!(!past.get_untracked());
    assert_eq!(runs.get(), 3);
}

#[rouge_core::test]
fn a_fenced_reader_wakes_when_a_horizontal_fling_crosses_its_x_fence() {
    let handle = scroll_handle();
    let mut ui = scroller(handle, || div().w(4000.0).h(100.0));
    let (runs, bump) = counter();
    let past = handle.fenced_memo(|offset| {
        let past = offset.x > 150.0;
        let span = if past {
            SpanFence::above(150.0_f32.next_up())
        } else {
            SpanFence::below(150.0)
        };
        (past, RectFence::horizontal(span))
    });
    effect(move || {
        past.get();
        bump();
    });
    ui.pointer_moved(Point::new(50.0, 50.0));
    ui.scroll_drag(Point::new(-10.0, 0.0));
    ui.advance(0.05);
    ui.scroll_drag(Point::new(-50.0, 0.0));
    ui.scroll_release();
    ui.advance(0.0);
    let crossings = follow_fenced(&mut ui, &runs, || handle.offset().x > 150.0);
    assert_eq!(crossings, 1);
    assert!(past.get_untracked());
}

#[rouge_core::test]
fn a_fenced_reader_that_nothing_observes_any_more_stops_waking_the_ui() -> TestResult {
    let handle = scroll_handle();
    let mut ui = scroller(handle, || div().h(4000.0));
    let past = handle.y_above(300.0);
    assert!(!past.get_untracked());
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 1000.0, 0.05);
    ui.advance(0.0);
    let (frames, fling) = ui.measure(|ui| {
        let mut frames = 0;
        while ui.is_animating() && frames < 600 {
            assert_eq!(ui.next_frame(), Wake::Idle, "at {}", handle.offset().y);
            ui.advance(FRAME);
            frames += 1;
        }
        frames
    })?;
    assert!(frames < 600);
    fling.at_most(&[("layouts", 0), ("paints", 0), ("reactive.effects_run", 0)])?;
    assert!(handle.offset().y > 300.0, "the fling crossed the fence");
    assert!(past.get_untracked(), "an untracked read still sees it");
    Ok(())
}

#[rouge_core::test]
fn a_fenced_reader_whose_scope_is_disposed_never_wakes_the_ui_again() {
    let (handle, shown, runs) = (scroll_handle(), signal(true), signal(0));
    let mut ui = TestUi::canvas(move || {
        let container = scroll().w(100.0).h(100.0).scroll_handle(handle);
        div()
            .size_full()
            .child(container.child(div().h(4000.0)))
            .child(show(
                move || shown.get(),
                move || {
                    let past = handle.y_above(150.0);
                    effect(move || {
                        past.get();
                        runs.update(|runs| *runs += 1);
                    });
                    div()
                },
            ))
    });
    assert_eq!(runs.get_untracked(), 1);
    shown.set(false);
    ui.advance(FRAME);
    ui.pointer_moved(Point::new(50.0, 50.0));
    flick(&mut ui, 1000.0, 0.05);
    ui.advance(FRAME);
    assert_eq!(ui.next_frame(), Wake::Idle, "{:?}", ui.busy());
    ui.run(4.0);
    assert!(
        handle.offset().y > 150.0,
        "the fling crossed where the fence was"
    );
    assert_eq!(runs.get_untracked(), 1);
}

#[rouge_core::test]
fn a_scroll_handle_read_after_its_scope_is_disposed_reads_as_resting() -> TestResult {
    let (shown, kept) = (signal(true), Rc::new(Cell::new(None)));
    let keep = kept.clone();
    let mut ui = TestUi::canvas(move || {
        let keep = keep.clone();
        show(
            move || shown.get(),
            move || {
                let handle = scroll_handle();
                keep.set(Some(handle));
                scroll()
                    .w(100.0)
                    .h(100.0)
                    .scroll_handle(handle)
                    .child(div().h(400.0))
            },
        )
    });
    let handle = kept.get().ok_or("the handle was built")?;
    handle.scroll_to(Point::new(0.0, 50.0));
    ui.advance(0.0);
    assert_eq!(handle.offset().y, 50.0);
    shown.set(false);
    ui.advance(FRAME);
    let (below, at) = (handle.y_below(0.0), signal(Point::ZERO));
    effect(move || at.set(handle.offset()));
    handle.scroll_to(Point::new(0.0, 80.0));
    ui.advance(FRAME);
    assert_eq!(
        (handle.offset(), handle.extent(), at.get_untracked()),
        (Point::ZERO, ScrollExtent::default(), Point::ZERO)
    );
    assert!(!below.get_untracked());
    assert_eq!(ui.next_frame(), Wake::Idle, "{:?}", ui.busy());
    Ok(())
}

fn until_woken(ui: &TestUi) -> Option<f64> {
    match ui.next_frame() {
        Wake::Idle => None,
        Wake::Now => Some(FRAME),
        Wake::At(at) => Some((at - ui.time()).max(0.0)),
    }
}

fn follow_fenced(ui: &mut TestUi, runs: &Cell<u32>, outside: impl Fn() -> bool) -> u32 {
    let (mut crossings, mut was, mut frames) = (0, outside(), 0);
    while ui.is_animating() && frames < 600 {
        let wake = ui.next_frame();
        assert_ne!(wake, Wake::Now, "{:?}", ui.busy());
        let ran = runs.get();
        ui.advance(FRAME);
        frames += 1;
        let now = outside();
        if now == was {
            assert_eq!(runs.get(), ran, "no wake inside the fence");
        } else {
            assert_eq!(runs.get(), ran + 1, "one wake on the crossing frame");
            assert!(
                matches!(wake, Wake::At(at) if at <= ui.time()),
                "the crossing was scheduled: {wake:?} at {}",
                ui.time()
            );
            crossings += 1;
        }
        was = now;
    }
    crossings
}

fn flick(ui: &mut TestUi, speed: f32, over: f64) {
    ui.scroll_drag(Point::new(0.0, -10.0));
    ui.advance(over);
    ui.scroll_drag(Point::new(0.0, -speed * over as f32));
    ui.scroll_release();
}

fn scroller<T: View>(handle: ScrollHandle, content: impl FnOnce() -> T + 'static) -> TestUi {
    TestUi::canvas(move || {
        let container = scroll().w(100.0).h(100.0).scroll_handle(handle);
        div().size_full().child(container.child(content()))
    })
}

fn swipe_row_in_a_scroller(axis: DragAxis) -> (TestUi, ScrollHandle, Signal<f32>) {
    let (handle, dragged) = (scroll_handle(), signal(0.0));
    let ui = scroller(handle, move || {
        view! {
            <div h=1000.0 drag_axis=axis
                 on_drag={move |event: &DragEvent| {
                     let travel = event.translation;
                     dragged.set(if travel.x.abs() > travel.y.abs() {
                         travel.x
                     } else {
                         travel.y
                     });
                 }}/>
        }
    });
    (ui, handle, dragged)
}

fn touch_scroller() -> (TestUi, ScrollHandle, Signal<u32>) {
    let (handle, clicks) = (scroll_handle(), signal(0u32));
    let ui = scroller(handle, move || {
        view! { <div h=1000.0 on_click={move |_| clicks.update(|c| *c += 1)}/> }
    });
    (ui, handle, clicks)
}

fn bands() -> impl View {
    let band = |color| div().h(100.0).bg(color);
    div()
        .child(band(Color::RED))
        .child(band(Color::BLUE))
        .child(band(Color::GREEN))
}

fn rows(count: usize) -> (TestUi, Mounted, Signal<usize>, VirtualListHandle) {
    let mounted = Mounted::default();
    let (count, list) = (signal(count), virtual_list_handle());
    let log = mounted.clone();
    let ui = TestUi::canvas(move || {
        let row = move |index: usize| {
            log.borrow_mut().insert(index);
            let log = log.clone();
            on_cleanup(move || {
                log.borrow_mut().remove(&index);
            });
            div().size_full().bg(if index.is_multiple_of(2) {
                Color::RED
            } else {
                Color::BLUE
            })
        };
        div().size_full().child(
            virtual_list(move || count.get(), 20.0, row)
                .handle(list)
                .w(100.0)
                .h(100.0),
        )
    });
    (ui, mounted, count, list)
}

fn sections() -> (TestUi, ScrollHandle) {
    let handle = scroll_handle();
    let ui = TestUi::canvas(move || {
        let header = |index: usize| index.is_multiple_of(10);
        let row = move |index: usize| {
            let color = if header(index) {
                Color::RED
            } else {
                Color::BLUE
            };
            div().size_full().bg(color)
        };
        let height = move |index: usize| if header(index) { 40.0 } else { 20.0 };
        div().size_full().child(
            virtual_list((|| 1000).estimated(height), 20.0, row)
                .scroll_handle(handle)
                .w(100.0)
                .h(100.0),
        )
    });
    (ui, handle)
}

type Mounted = Rc<RefCell<BTreeSet<usize>>>;

fn linked_y(link: Link, offsets: [f32; 3]) -> [Option<f32>; 3] {
    let (mut ui, handle) = TestUiBuilder::default().build_with(|| {
        let handle = scroll_handle();
        let view = div()
            .relative()
            .size_full()
            .child(
                div()
                    .test_id("linked")
                    .absolute()
                    .top(0.0)
                    .w(50.0)
                    .h(20.0)
                    .linked(handle, link),
            )
            .child(
                scroll()
                    .size_full()
                    .scroll_handle(handle)
                    .child(div().h(1000.0)),
            );
        (view, handle)
    });
    offsets.map(|offset| {
        handle.scroll_to(Point::new(0.0, offset));
        ui.advance(0.0);
        ui.bounds_of("linked").map(|bounds| bounds.origin.y)
    })
}

thread_local! {
    static KEY_READS: Cell<usize> = const { Cell::new(0) };
}

#[derive(Debug, PartialEq, Eq)]
struct Id(usize);

impl Clone for Id {
    fn clone(&self) -> Self {
        KEY_READS.set(KEY_READS.get() + 1);
        Id(self.0)
    }
}

impl Hash for Id {
    fn hash<T: Hasher>(&self, state: &mut T) {
        KEY_READS.set(KEY_READS.get() + 1);
        self.0.hash(state);
    }
}

struct KeyedRows {
    ui: TestUi,
    model: KeyedList<Id, (Id, f32)>,
    handle: VirtualListHandle,
    mounts: Rc<Cell<u32>>,
    pressed: Signal<Option<(usize, usize)>>,
}

struct KeyedRowsBuilder {
    ids: Range<usize>,
    height: fn(usize) -> f32,
}

fn keyed_rows(ids: Range<usize>) -> KeyedRowsBuilder {
    KeyedRowsBuilder {
        ids,
        height: |_| 20.0,
    }
}

impl KeyedRowsBuilder {
    fn height(mut self, height: fn(usize) -> f32) -> Self {
        self.height = height;
        self
    }

    fn build(self) -> KeyedRows {
        let model = keyed_list(|(id, _): &(Id, f32)| id.clone());
        model.extend(self.ids.map(|id| (Id(id), (self.height)(id))));
        let handle = virtual_list_handle();
        let (mounts, mount) = counter();
        let pressed = signal(None);
        let ui = TestUiBuilder::default().size(100.0, 100.0).build(|| {
            virtual_list(model, 20.0, move |index| {
                mount();
                let key = model
                    .order()
                    .with_untracked(|order| order.get(index).cloned());
                let Some(Id(id)) = key else {
                    return div();
                };
                let position = virtual_row_index();
                let height = model.select(Id(id), |row| row.1);
                div()
                    .test_id(format!("id-{id}"))
                    .focusable()
                    .h(move || height.get())
                    .on_key_down(move |_| pressed.set(Some((id, position.get()))))
            })
            .measure_rows()
            .handle(handle)
            .size_full()
        });
        KeyedRows {
            ui,
            model,
            handle,
            mounts,
            pressed,
        }
    }
}

#[derive(Clone, Copy)]
struct SwappedRows {
    swapped: Signal<bool>,
    changed: Signal<bool>,
}

impl SwappedRows {
    fn id(self, index: usize) -> usize {
        match (self.swapped.get(), index) {
            (true, 0) => 5,
            (true, 5) => 0,
            _ => index,
        }
    }

    fn revision(self, id: usize) -> u64 {
        u64::from(id == 0 && self.changed.get())
    }
}

impl VirtualSource for SwappedRows {
    type Key = (usize, u64);

    fn len(&self) -> usize {
        200
    }

    fn key(&self, index: usize) -> Option<(usize, u64)> {
        let id = self.id(index);
        Some((id, self.revision(id)))
    }

    fn index_of(&self, &(id, revision): &(usize, u64)) -> Option<usize> {
        (self.revision(id) == revision).then(|| self.id(id))
    }
}

const FRAME: f64 = 1.0 / 60.0;

#[derive(Debug)]
struct Coast {
    frames: usize,
    followed: usize,
    remounts: usize,
    late: usize,
}

fn coast(
    ui: &mut TestUi,
    mounted: &Mounted,
    list: VirtualListHandle,
    count: usize,
) -> Result<Coast, String> {
    let mut coast = Coast {
        frames: 0,
        followed: 0,
        remounts: 0,
        late: 0,
    };
    while ui.is_animating() && coast.frames < 600 {
        let wake = ui.next_frame();
        coast.followed += usize::from(wake == Wake::Now);
        let before = mounted.borrow().first().copied();
        ui.advance(FRAME);
        coast.frames += 1;
        let remounted = mounted.borrow().first().copied() != before;
        coast.remounts += usize::from(remounted);
        coast.late += usize::from(remounted && !matches!(wake, Wake::At(at) if at <= ui.time()));
        let y = list.scroll_handle().offset().y.max(0.0);
        let top = (y / 20.0) as usize;
        let bottom = (((y + 99.0) / 20.0) as usize).min(count - 1);
        if let Some(blank) = (top..=bottom).find(|row| !mounted.borrow().contains(row)) {
            return Err(format!("row {blank} is in view at {y} but not mounted"));
        }
    }
    Ok(coast)
}
