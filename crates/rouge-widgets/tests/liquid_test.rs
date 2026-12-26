use rouge_core::testing::{TestError, TestResult, TestUi};
use rouge_core::{Color, Div, Point, Styled, View, div, view};
use rouge_reactive::{Signal, signal};
use rouge_widgets::liquid;
use rouge_widgets::testing::component_test;
use rouge_widgets::tokens::MotionScale;

const AWAY: Point = Point { x: 4.0, y: 4.0 };

#[rouge_core::test]
fn a_bead_pours_into_a_panel_around_its_content_and_back() -> TestResult {
    let glass = Glass::new(false);
    let mut ui = glass.stage(MotionScale::Full)?;
    let bead = ui.rect_of("bead")?;
    let edge = Point::new(60.0, bead.center().y);
    let rest = [sample(&mut ui, bead.center())?, sample(&mut ui, edge)?];
    assert_eq!(ui.compositor_frames(1.0)?, 0, "a bead at rest is still");

    ui.click_on("bead")?;
    ui.advance(0.05);
    assert_eq!(sample(&mut ui, edge)?, rest[1], "the glass is on its way");
    ui.run_until_idle()?;
    let panel = ui.rect_of("panel")?;
    assert!(ui.bounds_of("bead").is_none());
    assert!((panel.max().y - bead.max().y).abs() < 1.0, "{panel:?}");
    assert_ne!(sample(&mut ui, edge)?, rest[1], "and reaches the edge");
    assert_eq!(ui.compositor_frames(1.0)?, 0);

    glass.open.set(false);
    ui.pointer_moved(AWAY);
    ui.run_until_idle()?;
    assert!(ui.bounds_of("panel").is_none());
    assert_eq!(ui.rect_of("bead")?, bead);
    assert_eq!(
        [sample(&mut ui, bead.center())?, sample(&mut ui, edge)?],
        rest
    );
    Ok(())
}

#[rouge_core::test]
fn a_drop_travels_along_the_rim_only_while_the_glass_works() -> TestResult {
    let glass = Glass::new(true);
    let mut ui = glass.stage(MotionScale::Full)?;
    let panel = ui.rect_of("panel")?;
    let crest = |ui: &mut TestUi| {
        (0..40)
            .map(|step| Point::new(panel.origin.x + 9.0 * step as f32, panel.origin.y - 6.0))
            .map(|at| sample(ui, at))
            .collect::<Result<Vec<_>, _>>()
    };
    let dry = crest(&mut ui)?;

    glass.working.set(true);
    ui.advance(0.6);
    let before = crest(&mut ui)?;
    ui.advance(0.4);
    let after = crest(&mut ui)?;
    assert!(before != dry && after != dry && before != after);

    glass.working.set(false);
    ui.run_until_idle()?;
    assert_eq!(crest(&mut ui)?, dry, "the drop sinks back in");
    assert_eq!(ui.compositor_frames(1.0)?, 0);
    Ok(())
}

#[rouge_core::test]
fn a_bead_leans_toward_a_close_pointer_and_settles_without_a_late_jump() -> TestResult {
    let glass = Glass::new(false);
    let mut ui = glass.stage(MotionScale::Full)?;
    let bead = ui.rect_of("bead")?;
    let light = |ui: &mut TestUi| {
        (0..14).try_fold(0.0, |sum, step| {
            let at = Point::new(bead.center().x, bead.origin.y - 12.0 + step as f32);
            let [r, g, b, _] = sample(ui, at)?;
            Ok::<_, TestError>(sum + (f32::from(r) + f32::from(g) + f32::from(b)) / 765.0)
        })
    };
    let above = Point::new(bead.center().x, bead.origin.y - 4.0);
    let (rest, page) = (light(&mut ui)?, sample(&mut ui, above)?);
    glass
        .pointer
        .set(Some(Point::new(bead.center().x, bead.origin.y - 20.0)));
    ui.run_until_idle()?;
    assert_ne!(sample(&mut ui, above)?, page);

    glass.pointer.set(Some(AWAY));
    ui.advance(0.3);
    let mut last = light(&mut ui)?;
    for _ in 0..50 {
        ui.advance(1.0 / 60.0);
        let next = light(&mut ui)?;
        assert!((next - last).abs() < 0.1, "jumped from {last} to {next}");
        last = next;
    }
    assert!((last - rest).abs() < 0.01);
    Ok(())
}

#[rouge_core::test]
fn without_a_bead_closed_glass_is_gone_and_lets_clicks_through() -> TestResult {
    let (open, clicked) = (signal(true), signal(false));
    let mut ui = component_test()
        .size(400.0, 200.0)
        .clear(Color::WHITE)
        .build(move || {
            view! {
                <div relative size_full p=20.0 flex col justify_end>
                    <div absolute inset=0.0 on_click={move |_| clicked.set(true)}/>
                    <liquid open><div h=90.0/></liquid>
                </div>
            }
        });
    let at = Point::new(200.0, 150.0);
    ui.run_until_idle()?;
    assert_ne!(sample(&mut ui, at)?, [255; 4]);
    open.set(false);
    ui.run_until_idle()?;
    assert_eq!(sample(&mut ui, at)?, [255; 4]);
    ui.click(at);
    assert!(clicked.get_untracked());
    Ok(())
}

#[rouge_core::test]
fn without_motion_the_panel_is_there_at_once_and_work_is_still() -> TestResult {
    let glass = Glass::new(false);
    glass.working.set(true);
    let mut ui = glass.stage(MotionScale::None)?;
    assert_eq!(ui.compositor_frames(1.0)?, 0);
    ui.click_on("bead")?;
    ui.advance(1.0 / 60.0);
    assert!(ui.bounds_of("panel").is_some() && !ui.is_animating());
    Ok(())
}

#[derive(Clone, Copy)]
struct Glass {
    open: Signal<bool>,
    working: Signal<bool>,
    pointer: Signal<Option<Point>>,
}

impl Glass {
    fn new(open: bool) -> Self {
        Self {
            open: signal(open),
            working: signal(false),
            pointer: signal(None),
        }
    }

    fn view(self) -> Div {
        let Self {
            open,
            working,
            pointer,
        } = self;
        let bead = move || {
            div()
                .size_full()
                .test_id("bead")
                .on_activate(move || open.set(true))
                .into_any()
        };
        view! {
            <div size_full p=20.0 flex col justify_end bg=Color::BLACK>
                <liquid open working pointer bead=Box::new(bead)><div h=90.0 test_id="panel"/></liquid>
            </div>
        }
    }

    fn stage(self, motion: MotionScale) -> Result<TestUi, TestError> {
        let mut ui = component_test().size(400.0, 200.0).build(move || {
            motion.provide();
            self.view()
        });
        ui.run_until_idle()?;
        Ok(ui)
    }
}

fn sample(ui: &mut TestUi, at: Point) -> Result<[u8; 4], TestError> {
    ui.pixel(at.x as u32, at.y as u32)
}
