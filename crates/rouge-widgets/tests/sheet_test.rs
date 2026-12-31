use rouge_core::testing::{TestError, TestResult, TestUi, counter};
use rouge_core::view;
use rouge_core::{InputKind, Point, Styled, WindowCommand, div};
use rouge_reactive::{Signal, signal};
use rouge_widgets::testing::component_test;
use rouge_widgets::{Detent, sheet};

#[rouge_core::test]
fn a_sheet_rises_to_its_first_detent_and_then_idles() -> TestResult {
    let (mut ui, open) = queue([Detent::Medium, Detent::Large]);
    assert_eq!(
        ui.bounds_of("queue"),
        None,
        "nothing is mounted while closed"
    );
    open.set(true);
    ui.advance(0.0);
    assert!(ui.is_animating(), "it slides in");
    ui.run_until_idle()?;
    assert_eq!(top(&mut ui)?, 400.0, "the medium detent is half the window");
    assert_eq!(ui.compositor_frames(1.0)?, 0, "nothing animates at rest");
    Ok(())
}

#[rouge_core::test]
fn a_drag_settles_on_the_nearest_detent_and_a_flick_carries_it_further() -> TestResult {
    let (mut ui, open) = queue([Detent::Medium, Detent::Large]);
    open.set(true);
    ui.run_until_idle()?;
    ui.set_input(InputKind::Touch);
    ui.swipe_over(Point::new(200.0, 410.0), Point::new(200.0, 380.0), 1.0);
    ui.run_until_idle()?;
    assert_eq!(top(&mut ui)?, 400.0, "a short slow drag springs back");
    assert_eq!(impacts(&mut ui), 0);
    ui.swipe_over(Point::new(200.0, 410.0), Point::new(200.0, 100.0), 1.0);
    assert_eq!(impacts(&mut ui), 0, "wait for the sheet to land");
    ui.run_until_idle()?;
    assert_eq!(
        top(&mut ui)?,
        8.0,
        "dragged most of the way, it opens fully"
    );
    assert_eq!(impacts(&mut ui), 1);
    ui.swipe_over(Point::new(200.0, 20.0), Point::new(200.0, 80.0), 0.05);
    ui.run_until_idle()?;
    assert_eq!(
        top(&mut ui)?,
        400.0,
        "a quick flick down drops a detent although it moved only a little"
    );
    assert_eq!(impacts(&mut ui), 1);
    ui.swipe_over(Point::new(200.0, 410.0), Point::new(200.0, 700.0), 0.3);
    ui.run_until_idle()?;
    assert_eq!(impacts(&mut ui), 0);
    assert!(!open.get(), "dragged off the bottom, it closes");
    assert_eq!(ui.bounds_of("queue"), None);
    Ok(())
}

#[rouge_core::test]
fn the_scrim_and_escape_dismiss_without_reaching_the_page() -> TestResult {
    let open = signal(false);
    let (behind, hit_behind) = counter();
    let mut ui = component_test().size(400.0, 800.0).build(move || {
        view! {
            <div size_full on_click={move |_| hit_behind()}>
                <sheet open=open test_id="queue">
                    <div h=120.0/>
                </sheet>
            </div>
        }
    });
    open.set(true);
    ui.run_until_idle()?;
    ui.set_input(InputKind::Touch);
    let outside = Point::new(200.0, 100.0);
    ui.tap(outside);
    ui.advance(0.03);
    ui.tap(outside);
    ui.run_until_idle()?;
    assert_eq!((open.get(), behind.get()), (false, 0), "a scrim tap closes");
    ui.tap(outside);
    assert_eq!(behind.get(), 1, "the dismissed sheet releases the page");
    open.set(true);
    ui.run_until_idle()?;
    ui.press("escape");
    ui.run_until_idle()?;
    assert!(!open.get(), "so does escape");
    Ok(())
}

#[rouge_core::test]
fn a_sheet_without_detents_hugs_its_content() -> TestResult {
    let open = signal(true);
    let mut ui = component_test().size(400.0, 800.0).build(move || {
        view! {
            <sheet open=open test_id="queue">
                <div h=120.0/>
            </sheet>
        }
    });
    ui.run_until_idle()?;
    assert_eq!(
        top(&mut ui)?,
        800.0 - 120.0 - 20.0,
        "content plus the grabber"
    );
    Ok(())
}

#[rouge_core::test]
fn the_grabber_moves_between_detents_from_the_keyboard() -> TestResult {
    let (mut ui, open) = queue([Detent::Medium, Detent::Large]);
    open.set(true);
    ui.run_until_idle()?;
    ui.press("tab");
    ui.press("up");
    ui.run_until_idle()?;
    assert_eq!(top(&mut ui)?, 8.0);
    ui.press("down");
    ui.run_until_idle()?;
    assert_eq!(top(&mut ui)?, 400.0);
    ui.press("down");
    ui.run_until_idle()?;
    assert!(!open.get(), "down from the lowest detent closes");
    Ok(())
}

fn queue(detents: [Detent; 2]) -> (TestUi, Signal<bool>) {
    let open = signal(false);
    let ui = component_test().size(400.0, 800.0).build(move || {
        view! {
            <div size_full>
                <sheet open=open detents=detents test_id="queue">
                    <div flex_1/>
                </sheet>
            </div>
        }
    });
    (ui, open)
}

fn top(ui: &mut TestUi) -> Result<f32, TestError> {
    Ok(ui.rect_of("queue")?.origin.y.round())
}

fn impacts(ui: &mut TestUi) -> usize {
    ui.take_window_commands()
        .iter()
        .filter(|command| matches!(command, WindowCommand::ImpactHaptic))
        .count()
}
