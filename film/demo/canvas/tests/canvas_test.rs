use rouge::core::testing::{TestResult, TestUi};
use rouge::prelude::Point;
use rouge::widgets::testing::component_test;
use tide_canvas::{HOME, Kind, LAYERS, SUBJECT, board, canvas, document};

#[test]
fn the_document_holds_ten_thousand_layers() {
    let layers = document();
    assert_eq!(layers.len(), LAYERS);
    let subject = layers[SUBJECT - 1];
    assert_eq!(subject.kind, Kind::Shape);
    assert!(board(HOME).covers(&subject.rect));
}

#[rouge::test]
fn focus_keeps_the_selection() -> TestResult {
    let mut ui = studio(false);
    ui.click_on(&format!("layer-{SUBJECT}"))?;
    assert_eq!(ui.text_of("selection").as_deref(), Some("Layer 5,027"));
    ui.click_on("focus")?;
    ui.run_until_idle()?;
    assert_eq!(ui.text_of("selection").as_deref(), Some("Layer 5,027"));
    ui.play("expect missing panel")?;
    Ok(())
}

#[rouge::test]
fn the_original_build_loses_the_selection() -> TestResult {
    let mut ui = studio(true);
    ui.click_on(&format!("layer-{SUBJECT}"))?;
    ui.click_on("focus")?;
    ui.run_until_idle()?;
    assert_eq!(ui.text_of("selection").as_deref(), Some("No selection"));
    Ok(())
}

#[rouge::test]
fn panning_costs_no_layout_or_paint() -> TestResult {
    let mut ui = studio(false);
    let before = ui.rect_of(&format!("layer-{SUBJECT}"))?;
    let ((), work) = ui.measure(|ui| {
        ui.drag(Point::new(700.0, 500.0), Point::new(400.0, 380.0));
    })?;
    work.at_most(&[("layouts", 0), ("paints", 0)])?;
    let after = ui.rect_of(&format!("layer-{SUBJECT}"))?;
    assert_eq!(after.origin.x, before.origin.x - 300.0);
    assert_eq!(after.origin.y, before.origin.y - 120.0);
    Ok(())
}

#[rouge::test]
fn zooming_costs_no_layout_or_paint() -> TestResult {
    let mut ui = studio(false);
    let before = ui.rect_of(&format!("layer-{SUBJECT}"))?;
    ui.pointer_moved(Point::new(500.0, 360.0));
    let (_, work) = ui.measure(|ui| ui.pinch(0.5))?;
    work.at_most(&[("layouts", 0), ("paints", 0)])?;
    let after = ui.rect_of(&format!("layer-{SUBJECT}"))?;
    assert_eq!(after.size.width, before.size.width * 0.5);
    Ok(())
}

#[rouge::test]
fn selecting_a_layer_reveals_its_row() -> TestResult {
    let mut ui = studio(false);
    ui.play("expect exists row-1")?;
    ui.play(&format!("expect missing row-{SUBJECT}"))?;
    ui.click_on(&format!("layer-{SUBJECT}"))?;
    ui.run_until_idle()?;
    ui.play(&format!("expect exists row-{SUBJECT}"))?;
    ui.play("expect missing row-1")?;
    Ok(())
}

#[rouge::test]
fn the_layers_panel_mounts_only_visible_rows() -> TestResult {
    let mut ui = studio(false);
    let rows = ui.play("outline --within rows")?;
    let mounted = rows.matches("row-").count();
    assert!(mounted > 0 && mounted < 40, "{mounted} rows are mounted");
    assert_eq!(ui.text_of("total").as_deref(), Some("10,000"));
    Ok(())
}

fn studio(original: bool) -> TestUi {
    component_test()
        .size(1280.0, 720.0)
        .build(move || canvas(original))
}
