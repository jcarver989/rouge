use crate::common::sample;
use rouge::core::dynamic;
use rouge::core::testing::TestResult;
use rouge::core::{Styled, div, text};
use rouge::reactive::signal;
use rouge::widgets::button;
use rouge::widgets::tokens::Space;
use rouge_stories::{ControlInfo, ControlKind, Controls, Frame, Stories, StoriesError};
use tempfile::tempdir;

#[test]
fn each_story_is_drawn_light_and_dark_at_the_size_of_the_frame() -> TestResult {
    let dir = tempdir()?;
    let stories = sample().only("Buttons/Plain")?.frame(Frame::Phone);
    let shots = stories.shots(dir.path())?;
    let names: Vec<&str> = shots.iter().map(|shot| shot.name.as_str()).collect();
    assert_eq!(names, ["buttons-plain-light", "buttons-plain-dark"]);
    assert!(
        shots
            .iter()
            .all(|shot| (shot.width, shot.height) == (390, 844)
                && shot.path.as_ref().is_some_and(|path| path.exists()))
    );
    assert_ne!(shots[0].digest, shots[1].digest);
    let shots = sample()
        .only("Buttons/Counter")?
        .dark(true)
        .shots(dir.path())?;
    let names: Vec<&str> = shots.iter().map(|shot| shot.name.as_str()).collect();
    assert_eq!(
        names,
        ["buttons-counter-dark", "buttons-counter-states-dark"]
    );
    Ok(())
}

#[test]
fn a_scale_draws_that_many_pixels_for_each_point() -> TestResult {
    let dir = tempdir()?;
    let stories = sample().only("Buttons/Plain")?.frame(Frame::Phone);
    let shots = stories.dark(false).scale(2.0).shots(dir.path())?;
    let sizes: Vec<(u32, u32)> = shots.iter().map(|shot| (shot.width, shot.height)).collect();
    assert_eq!(sizes, [(780, 1688)]);
    Ok(())
}

#[test]
fn stories_that_build_and_play_pass_the_check() -> TestResult {
    Ok(sample().check()?)
}

#[test]
fn every_problem_of_every_story_is_reported_at_once() {
    let stories = Stories::new()
        .story("Broken/Play", |_| button("Go").test_id("go"))
        .play("click go\nclick stop")
        .story("Broken/Unnamed", |_| div().size(20.0).on_activate(|| {}))
        .story("Broken/Stale", |_| text(signal(String::from("once")).get()));
    let Err(StoriesError::Failed(failures)) = stories.check() else {
        panic!("three broken stories passed");
    };
    for (story, problem) in [
        ("Broken/Play: ", "the step `click stop` failed"),
        ("Broken/Unnamed: ", "no role or no name"),
        ("Broken/Stale: ", "will not update that view"),
    ] {
        let has = |failure: &String| failure.starts_with(story) && failure.contains(problem);
        assert!(failures.iter().any(has), "{failures:#?}");
    }
}

#[test]
fn the_listing_names_each_story_its_source_and_its_controls() -> TestResult {
    let listed = sample().listing()?;
    let counter = &listed[0];
    assert_eq!(
        (counter.id.as_str(), counter.name.as_str(), counter.play),
        ("buttons-counter", "Buttons/Counter", true)
    );
    assert!(
        counter
            .source
            .starts_with("crates/rouge-stories/tests/common/mod.rs:"),
        "{}",
        counter.source
    );
    let control = |name: &str, kind| ControlInfo {
        name: name.into(),
        kind,
    };
    assert_eq!(
        counter.controls,
        [
            control(
                "label",
                ControlKind::Text {
                    default: "Count".into()
                }
            ),
            control(
                "variant",
                ControlKind::Choice {
                    default: "Primary".into(),
                    options: vec!["Primary".into(), "Secondary".into()],
                }
            ),
            control("disabled", ControlKind::Bool { default: false }),
            control("pressed", ControlKind::Action),
        ]
    );
    Ok(())
}

#[test]
fn a_control_no_story_has_or_a_value_it_cannot_take_is_an_error() -> TestResult {
    let Err(StoriesError::UnknownControl { name, known }) = sample().set("colour", "red").check()
    else {
        panic!("a control that no story has was accepted");
    };
    assert_eq!(name, "colour");
    assert_eq!(known, ["disabled", "label", "variant"]);
    let Err(StoriesError::BadControlValue(problems)) = sample()
        .set("disabled", "maybe")
        .set("variant", "huge")
        .check()
    else {
        panic!("values that the controls cannot take were accepted");
    };
    assert_eq!(
        problems,
        [
            "disabled=maybe: the value must be true or false",
            "variant=huge: the value must be one of Primary, Secondary",
        ]
    );
    Ok(())
}

#[test]
fn a_story_a_phone_cuts_off_fails_the_check_unless_it_is_only_for_a_desktop() -> TestResult {
    let wide = |_| {
        div()
            .flex()
            .gap(Space::X4)
            .children((0..8).map(|index| button(format!("Action {index}"))))
    };
    let Err(StoriesError::Failed(failures)) = Stories::new().story("Wide", wide).check() else {
        panic!("a story wider than a phone passed");
    };
    assert!(
        failures.len() == 1 && failures[0].starts_with("Wide: on a phone (390 by 844 with touch)"),
        "{failures:#?}"
    );
    Ok(Stories::new().story("Wide", wide).desktop_only().check()?)
}

#[test]
fn content_that_a_container_inside_the_phone_clips_on_purpose_passes_the_check() -> TestResult {
    let strip = |_| {
        let pages = (0..6).map(|index| button(format!("Page {index}")).flex_none().w(200.0));
        div()
            .flex()
            .w(240.0)
            .overflow_hidden()
            .test_id("strip")
            .children(pages)
    };
    Ok(Stories::new().story("Strip", strip).check()?)
}

#[test]
fn states_of_a_control_that_is_not_a_bool_or_a_choice_or_too_many_states_fail_the_check() {
    let stories = Stories::new()
        .story("Text", |controls: Controls| {
            button(controls.text("label", "Go"))
        })
        .states(["label"])
        .story("Many", |controls: Controls| {
            let chosen = controls.choice("count", 0..50, 0);
            dynamic(move || button(format!("{}", chosen.get())))
        })
        .states(["count"]);
    let Err(StoriesError::Failed(failures)) = stories.check() else {
        panic!("states that cannot be shown passed");
    };
    assert_eq!(
        failures,
        [
            "Text: the state `label` is not a bool, number or choice control of this story; it has none",
            "Many: the states make 50 combinations, more than 48; name fewer controls",
        ]
    );
}
