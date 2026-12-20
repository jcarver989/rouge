use ampere_studio::workspace;
use rouge::core::testing::TestResult;
use rouge::widgets::testing::component_test;

#[rouge::test]
fn solo_preserves_selected_preset_within_budget() -> TestResult {
    let mut ui = component_test()
        .size(1440.0, 848.0)
        .build(|| workspace(false));

    let (selected, work) = ui.measure(|ui| ui.click_on("line-14"))?;
    selected?;
    work.at_most(&[("layouts", 1), ("paints", 1)])?;

    ui.click_on("solo")?;
    ui.run_until_idle()?;
    assert_eq!(ui.text_of("selection").as_deref(), Some("Preset 14"));
    Ok(())
}
