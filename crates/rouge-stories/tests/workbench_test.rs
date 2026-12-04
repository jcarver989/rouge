use crate::common::{open, sample, text_of};
use rouge::core::testing::TestResult;
use rouge::persist::MemoryStorage;
use rouge::reactive::Runtime;
use rouge_stories::Frame;
use std::rc::Rc;

#[test]
fn the_first_story_is_shown_and_choosing_another_replaces_it() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = open(sample());
    assert_eq!(text_of(&mut ui, "title"), "Buttons/Counter");
    ui.rect_of("count")?;
    ui.click_on("story-buttons-plain")?;
    assert_eq!(text_of(&mut ui, "title"), "Buttons/Plain");
    ui.rect_of("plain")?;
    assert!(ui.rect_of("count").is_err());
    Ok(())
}

#[test]
fn stories_are_listed_under_their_group_and_a_group_folds_away() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = open(sample());
    let (group, story) = (
        ui.rect_of("group-buttons")?,
        ui.rect_of("story-buttons-plain")?,
    );
    assert!(story.origin.y > group.origin.y);
    ui.rect_of("story-canvas")?;
    ui.click_on("group-buttons")?;
    ui.run(1.0);
    assert!(ui.rect_of("story-buttons-plain").is_err());
    ui.rect_of("story-layout-presentation")?;
    ui.click_on("group-buttons")?;
    ui.run(1.0);
    ui.rect_of("story-buttons-plain")?;
    Ok(())
}

#[test]
fn typing_in_the_search_field_keeps_only_the_stories_that_match() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = open(sample());
    ui.click_on("search")?;
    ui.type_text("presen");
    ui.run(1.0);
    ui.rect_of("story-layout-presentation")?;
    assert!(ui.rect_of("story-buttons-plain").is_err());
    assert!(ui.rect_of("story-canvas").is_err());
    Ok(())
}

#[test]
fn a_phone_frame_with_touch_input_gives_the_story_a_compact_touch_presentation() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = open(sample());
    ui.click_on("story-layout-presentation")?;
    assert_eq!(text_of(&mut ui, "presentation"), "Pointer Regular");
    ui.click_on("frame-phone")?;
    assert_eq!(text_of(&mut ui, "presentation"), "Pointer Compact");
    let stage = ui.rect_of("stage")?;
    assert_eq!((stage.size.width, stage.size.height), (390.0, 844.0));
    ui.click_on("input-touch")?;
    assert_eq!(text_of(&mut ui, "presentation"), "Touch Compact");
    ui.click_on("frame-fit")?;
    assert_eq!(text_of(&mut ui, "presentation"), "Touch Regular");
    Ok(())
}

#[test]
fn the_appearance_switch_changes_the_palette_the_story_draws_with() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = open(sample());
    ui.click_on("story-canvas")?;
    let light = text_of(&mut ui, "canvas");
    ui.click_on("appearance-dark")?;
    assert_ne!(text_of(&mut ui, "canvas"), light);
    ui.click_on("appearance-light")?;
    assert_eq!(text_of(&mut ui, "canvas"), light);
    Ok(())
}

#[test]
fn a_saved_story_and_its_saved_settings_are_restored() -> TestResult {
    let _entered = Runtime::new().enter();
    let storage = MemoryStorage::default();
    storage.insert("story", "\"layout-presentation\"");
    storage.insert("frame", "\"Phone\"");
    storage.insert("touch", "true");
    let mut ui = open(sample().storage(Rc::new(storage)));
    assert_eq!(text_of(&mut ui, "title"), "Layout/Presentation");
    assert_eq!(text_of(&mut ui, "presentation"), "Touch Compact");
    Ok(())
}

#[test]
fn a_setting_given_in_code_wins_over_the_saved_one() -> TestResult {
    let _entered = Runtime::new().enter();
    let storage = MemoryStorage::default();
    storage.insert("story", "\"layout-presentation\"");
    storage.insert("frame", "\"Desktop\"");
    let stories = sample().frame(Frame::Phone).storage(Rc::new(storage));
    let mut ui = open(stories);
    assert_eq!(text_of(&mut ui, "presentation"), "Pointer Compact");
    Ok(())
}

#[test]
fn choosing_a_story_and_changing_a_control_are_saved() -> TestResult {
    let _entered = Runtime::new().enter();
    let storage = MemoryStorage::default();
    let mut ui = open(sample().storage(Rc::new(storage.clone())));
    ui.click_on("control-disabled")?;
    ui.click_on("story-buttons-plain")?;
    ui.run(1.0);
    drop(ui);
    assert_eq!(storage.get("story").as_deref(), Some("\"buttons-plain\""));
    assert_eq!(
        storage.get("control-buttons-counter-disabled").as_deref(),
        Some("true")
    );
    Ok(())
}

#[test]
fn a_saved_story_that_no_longer_exists_falls_back_to_the_first() -> TestResult {
    let _entered = Runtime::new().enter();
    let storage = MemoryStorage::default();
    storage.insert("story", "\"removed\"");
    let mut ui = open(sample().storage(Rc::new(storage)));
    assert_eq!(text_of(&mut ui, "title"), "Buttons/Counter");
    Ok(())
}
