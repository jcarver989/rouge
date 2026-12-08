use rouge_core::testing::{RED, TestResult, TestUiBuilder, WHITE};
use rouge_core::{
    Color, Placed, Placement, Point, Pose, Rect, Size, Styled, Tween, anchor, div, scroll, show,
};
use rouge_reactive::signal;

#[rouge_core::test]
fn a_follower_rides_its_leaders_fling_in_lockstep_on_the_replica() -> TestResult {
    let leader = anchor();
    let mut ui = TestUiBuilder::default()
        .size(WINDOW.width, WINDOW.height)
        .clear(Color::WHITE)
        .build(move || {
            let target = div()
                .test_id("leader")
                .absolute()
                .left(LEADER.origin.x)
                .top(LEADER.origin.y)
                .w(LEADER.size.width)
                .h(LEADER.size.height)
                .anchor(leader);
            let scroller = scroll()
                .size_full()
                .child(div().w_full().h(2000.0).child(target));
            let follower = div()
                .test_id("follower")
                .absolute()
                .left(0.0)
                .top(0.0)
                .w(PANEL.width)
                .h(PANEL.height)
                .bg(Color::RED)
                .linked(leader, below(LEADER).link());
            div().size_full().child(scroller).child(follower)
        });
    ui.pointer_moved(Point::new(100.0, 150.0));
    ui.scroll_drag(Point::new(0.0, -30.0));
    ui.advance(0.02);
    ui.scroll_drag(Point::new(0.0, -30.0));
    ui.scroll_release();
    let start = ui.rect_of("follower")?.origin.y;
    for step in 0..5 {
        if step > 0 {
            ui.advance(0.05);
        }
        let expected = below(LEADER).origin(ui.rect_of("leader")?);
        let follower = ui.rect_of("follower")?;
        assert!(
            (follower.origin.x - expected.x).abs() < 0.01
                && (follower.origin.y - expected.y).abs() < 0.01,
            "step {step}: {follower:?} vs {expected:?}"
        );
        let img = ui.render()?;
        let x = (follower.origin.x + 10.0) as u32;
        let top = follower.origin.y.round() as i32;
        if top > 1 && top + 2 < WINDOW.height as i32 {
            assert_eq!(
                img.pixel(x, (top - 2) as u32),
                WHITE,
                "above at step {step}"
            );
            assert_eq!(img.pixel(x, (top + 2) as u32), RED, "inside at step {step}");
        }
    }
    assert!(
        ui.rect_of("follower")?.origin.y < start,
        "the follower rode the fling"
    );
    Ok(())
}

#[rouge_core::test]
fn a_link_that_leads_into_its_own_subtree_stays_finite() -> TestResult {
    let child = anchor();
    let mut ui = TestUiBuilder::default()
        .size(WINDOW.width, WINDOW.height)
        .build(move || {
            let inner = div()
                .absolute()
                .left(10.0)
                .top(10.0)
                .w(20.0)
                .h(20.0)
                .anchor(child);
            let follower = div()
                .test_id("follower")
                .absolute()
                .left(0.0)
                .top(0.0)
                .w(80.0)
                .h(60.0)
                .linked(child, below(Rect::new(10.0, 10.0, 20.0, 20.0)).link())
                .child(inner);
            div().size_full().child(follower)
        });
    let rect = ui.rect_of("follower")?;
    assert!(rect.origin.x.is_finite() && rect.origin.y.is_finite());
    ui.render()?;
    Ok(())
}

#[rouge_core::test]
fn a_follower_falls_back_to_the_window_while_its_leader_is_hidden_or_removed() -> TestResult {
    let (shown, mounted, leader) = (signal(true), signal(true), anchor());
    let mut ui = TestUiBuilder::default()
        .size(WINDOW.width, WINDOW.height)
        .build(move || {
            let target = show(
                move || mounted.get(),
                move || {
                    div()
                        .absolute()
                        .left(40.0)
                        .top(100.0)
                        .w(60.0)
                        .h(20.0)
                        .anchor(leader)
                        .when(move || !shown.get(), Styled::hidden)
                },
            );
            let follower = div()
                .test_id("follower")
                .absolute()
                .left(0.0)
                .top(0.0)
                .w(PANEL.width)
                .h(PANEL.height)
                .linked(leader, below(TARGET).link());
            div().size_full().child(target).child(follower)
        });
    let beside = Point::new(40.0, 124.0);
    let fallback = below(TARGET).origin(Rect::ZERO);
    assert_eq!(ui.rect_of("follower")?.origin, beside);
    shown.set(false);
    ui.advance(0.0);
    assert_eq!(ui.rect_of("follower")?.origin, fallback, "hidden");
    shown.set(true);
    ui.advance(0.0);
    assert_eq!(ui.rect_of("follower")?.origin, beside, "shown again");
    mounted.set(false);
    ui.advance(0.0);
    assert_eq!(ui.rect_of("follower")?.origin, fallback, "removed");
    mounted.set(true);
    ui.advance(0.0);
    assert_eq!(
        ui.rect_of("follower")?.origin,
        beside,
        "a new element bound to the same anchor leads again"
    );
    Ok(())
}

#[rouge_core::test]
fn an_exiting_follower_fades_where_it_was_even_when_its_leader_goes_with_it() -> TestResult {
    let (open, leader) = (signal(true), anchor());
    let mut ui = TestUiBuilder::default()
        .size(WINDOW.width, WINDOW.height)
        .clear(Color::WHITE)
        .build(move || {
            let target = show(
                move || open.get(),
                move || {
                    div()
                        .absolute()
                        .left(40.0)
                        .top(100.0)
                        .w(60.0)
                        .h(20.0)
                        .layer()
                        .anchor(leader)
                },
            );
            let follower = show(
                move || open.get(),
                move || {
                    div()
                        .absolute()
                        .left(0.0)
                        .top(0.0)
                        .w(PANEL.width)
                        .h(PANEL.height)
                        .bg(Color::RED)
                        .linked(leader, below(TARGET).link())
                },
            )
            .exit(Pose::new().opacity(0.0), Tween::new(1.0));
            div().size_full().child(target).child(follower)
        });
    ui.advance(0.0);
    open.set(false);
    ui.advance(0.5);
    let fading = ui.pixel(70, 150)?;
    assert!(
        fading != WHITE && fading != RED,
        "half faded beside its old leader: {fading:?}"
    );
    assert_eq!(
        ui.pixel(20, 30)?,
        WHITE,
        "nothing jumped to the window origin"
    );
    Ok(())
}

const WINDOW: Size = Size::new(200.0, 300.0);
const PANEL: Size = Size::new(80.0, 60.0);
const LEADER: Rect = Rect::new(20.0, 250.0, 60.0, 20.0);
const TARGET: Rect = Rect::new(40.0, 100.0, 60.0, 20.0);

fn below(target: Rect) -> Placed {
    Placement::Below.solve(target, PANEL, WINDOW, 4.0, &[])
}
