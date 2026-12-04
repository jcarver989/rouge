use crate::common::sample;
use rouge::core::InputKind;
use rouge::core::testing::TestResult;
use rouge::core::{Styled, div};
use rouge::reactive::Runtime;
use rouge::widgets::testing::component_test;
use rouge_stories::Stories;

#[test]
fn a_story_alone_fills_the_window_and_reads_the_windows_own_presentation() -> TestResult {
    let _entered = Runtime::new().enter();
    let solo = sample().solo("Layout/Presentation")?;
    let mut ui = component_test()
        .size(390.0, 844.0)
        .input(InputKind::Touch)
        .build(move || solo);
    ui.run(1.0);
    let stage = ui.rect_of("stage")?;
    assert_eq!((stage.size.width, stage.size.height), (390.0, 844.0));
    assert_eq!(ui.text_of("presentation").as_deref(), Some("Touch Compact"));
    Ok(())
}

#[test]
fn a_story_alone_with_touch_chosen_reads_touch_in_a_pointer_window() -> TestResult {
    let _entered = Runtime::new().enter();
    let solo = sample().touch(true).solo("Layout/Presentation")?;
    let mut ui = component_test().size(800.0, 600.0).build(move || solo);
    ui.run(1.0);
    assert_eq!(ui.text_of("presentation").as_deref(), Some("Touch Regular"));
    Ok(())
}

#[test]
fn a_story_alone_is_dark_when_asked_and_light_otherwise() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut seen = Vec::new();
    for dark in [false, true] {
        let solo = sample().solo("Canvas")?.dark(dark);
        let mut ui = component_test().build(move || solo);
        ui.run(1.0);
        seen.push(ui.text_of("canvas").ok_or("canvas")?);
    }
    assert_ne!(seen[0], seen[1]);
    Ok(())
}

#[test]
fn the_wrapper_surrounds_every_story() -> TestResult {
    let _entered = Runtime::new().enter();
    let stories = wrapped(sample());
    let solo = stories.solo("Buttons/Plain")?;
    let mut ui = component_test().build(move || solo);
    ui.run(1.0);
    let (wrapper, plain) = (ui.rect_of("wrapper")?, ui.rect_of("plain")?);
    assert!(wrapper.contains(plain.center()), "{wrapper} holds {plain}");
    Ok(())
}

fn wrapped(stories: Stories) -> Stories {
    stories.wrap(|story| div().p(16.0).test_id("wrapper").child(story))
}
