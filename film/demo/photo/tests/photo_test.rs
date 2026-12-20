use rouge::core::testing::{TestResult, TestUi};
use rouge::prelude::{Point, PointerButton};
use rouge::widgets::testing::component_test;
use std::error::Error;
use tide_photo::{darkroom, photograph};

#[rouge::test]
fn dragging_exposure_updates_only_what_reads_it() -> TestResult {
    let mut ui = editor()?;
    let track = ui.rect_of("exposure")?;
    let at = |part: f32| Point::new(track.origin.x + track.size.width * part, track.center().y);
    ui.pointer_moved(at(0.15));
    ui.pointer_down(PointerButton::Primary);
    ui.advance(0.016);
    let elements = ui.outline().to_string().lines().count();
    let (_, explanation) = ui.explain(|ui| ui.pointer_moved(at(0.6)));
    let told = explanation.to_string();
    assert_eq!(explanation.patches.len(), 5, "{told}");
    assert_eq!(explanation.patched("slider#exposure").count(), 3, "{told}");
    assert_eq!(explanation.patched("text#stops").count(), 1, "{told}");
    assert!(told.contains("layer effect -> composite"), "{told}");
    assert_eq!(ui.outline().to_string().lines().count(), elements);
    assert_eq!(ui.text_of("stops").as_deref(), Some("+0.42 EV"));
    Ok(())
}

#[rouge::test]
fn a_drag_step_costs_one_layout_and_one_paint() -> TestResult {
    let mut ui = editor()?;
    let track = ui.rect_of("exposure")?;
    let at = |part: f32| Point::new(track.origin.x + track.size.width * part, track.center().y);
    ui.pointer_moved(at(0.15));
    ui.pointer_down(PointerButton::Primary);
    ui.advance(0.016);
    let (_, work) = ui.measure(|ui| ui.pointer_moved(at(0.6)))?;
    work.at_most(&[("layouts", 1), ("paints", 1), ("patches", 5)])?;
    Ok(())
}

fn editor() -> Result<TestUi, Box<dyn Error>> {
    let photo = photograph()?;
    Ok(component_test()
        .size(1280.0, 720.0)
        .build(move || darkroom(photo)))
}
