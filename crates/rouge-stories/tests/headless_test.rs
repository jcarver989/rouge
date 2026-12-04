use crate::common::sample;
use rouge::core::testing::TestResult;
use rouge::core::{Styled, div, text};
use rouge::reactive::signal;
use rouge::widgets::button;
use rouge_stories::{Frame, Stories, StoriesError};
use std::fs::read_dir;
use std::path::Path;
use tempfile::tempdir;

#[test]
fn each_story_is_drawn_light_and_dark_at_the_size_of_the_frame() -> TestResult {
    let dir = tempdir()?;
    let stories = sample().only("Buttons/Plain")?.frame(Frame::Phone);
    let shots = stories.shots(dir.path())?;
    assert_eq!(
        files(dir.path())?,
        ["buttons-plain-dark.png", "buttons-plain-light.png"]
    );
    assert!(
        shots
            .iter()
            .all(|shot| (shot.width, shot.height) == (390, 844))
    );
    assert_ne!(shots[0].digest, shots[1].digest);
    Ok(())
}

#[test]
fn only_the_chosen_appearance_is_drawn_when_one_is_chosen() -> TestResult {
    let dir = tempdir()?;
    sample()
        .only("Buttons/Plain")?
        .dark(true)
        .shots(dir.path())?;
    assert_eq!(files(dir.path())?, ["buttons-plain-dark.png"]);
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
    let found: Vec<(&str, &str)> = failures
        .iter()
        .map(|failure| (failure.story.as_str(), failure.problem.as_str()))
        .collect();
    let has = |story: &str, problem: &str| {
        found
            .iter()
            .any(|(name, text)| *name == story && text.contains(problem))
    };
    assert!(
        has("Broken/Play", "the step `click stop` failed"),
        "{found:#?}"
    );
    assert!(has("Broken/Unnamed", "no role or no name"), "{found:#?}");
    assert!(
        has("Broken/Stale", "will not update that view"),
        "{found:#?}"
    );
}

#[test]
fn a_story_is_compared_with_the_picture_kept_from_its_first_check() -> TestResult {
    let dir = tempdir()?;
    let labelled = |label: &'static str| {
        Stories::new()
            .story("Label", move |_| button(label))
            .goldens(dir.path())
    };
    labelled("Save").check()?;
    assert_eq!(files(dir.path())?, ["label.png"]);
    labelled("Save").check()?;
    let Err(StoriesError::Failed(failures)) = labelled("Delete everything").check() else {
        panic!("a different picture passed");
    };
    assert!(
        failures[0].problem.contains("no longer looks like"),
        "{failures:#?}"
    );
    assert_eq!(files(dir.path())?, ["label.actual.png", "label.png"]);
    Ok(())
}

fn files(dir: &Path) -> Result<Vec<String>, std::io::Error> {
    let mut names = Vec::new();
    for entry in read_dir(dir)? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}
