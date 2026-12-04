use crate::common::{open, sample, text_of};
use rouge::core::testing::TestResult;
use rouge::reactive::Runtime;

#[test]
fn a_control_read_in_a_closure_changes_the_story_without_building_it_again() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = open(sample());
    ui.click_on("count")?;
    assert_eq!(text_of(&mut ui, "count"), "Count 1");
    ui.double_click_on("control-label")?;
    ui.type_text("Taps");
    assert_eq!(text_of(&mut ui, "count"), "Taps 1", "the count survived");
    Ok(())
}

#[test]
fn a_control_read_in_a_dynamic_view_builds_only_that_view_again() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = open(sample());
    ui.click_on("count")?;
    assert_eq!(text_of(&mut ui, "variant"), "Primary");
    ui.click_on("control-variant-secondary")?;
    assert_eq!(text_of(&mut ui, "variant"), "Secondary");
    assert_eq!(
        text_of(&mut ui, "count"),
        "Count 1",
        "the rest of the story stayed"
    );
    Ok(())
}

#[test]
fn a_control_keeps_its_value_while_another_story_is_shown() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = open(sample());
    ui.click_on("control-disabled")?;
    ui.click_on("story-buttons-plain")?;
    ui.run(1.0);
    assert!(
        ui.rect_of("control-disabled").is_err(),
        "that story has no controls"
    );
    ui.click_on("story-buttons-counter")?;
    ui.run(1.0);
    ui.click_on("count")?;
    assert_eq!(
        text_of(&mut ui, "count"),
        "Count 0",
        "the button is still disabled"
    );
    Ok(())
}

#[test]
fn an_action_is_listed_each_time_the_story_reports_it() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = open(sample());
    ui.click_on("count")?;
    ui.click_on("count")?;
    ui.click_text("Events")?;
    ui.run(1.0);
    let listed = ui.outline().within("events").to_string();
    assert!(
        listed.contains("1 pressed") && listed.contains("2 pressed"),
        "{listed}"
    );
    ui.click_on("clear-events")?;
    ui.run(1.0);
    assert!(ui.rect_of("events").is_err());
    Ok(())
}
