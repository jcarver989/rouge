use crate::common::sample;
use rouge::core::testing::TestResult;
use rouge_stories::{Frame, StoriesError};
use std::fs::read_dir;
use tempfile::tempdir;

#[test]
fn each_action_runs_without_a_window_and_a_named_story_limits_it() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().display().to_string();
    let stories = sample().dark(true).frame(Frame::Sized(200.0, 100.0));
    stories.run_with(["--shots", &path, "--story", "buttons-plain"])?;
    let names: Vec<String> = read_dir(dir.path())?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, std::io::Error>>()?;
    assert_eq!(names, ["buttons-plain-dark.png"]);
    sample().run_with(["--check"])?;
    sample().run_with(["--list"])?;
    Ok(())
}

#[test]
fn an_argument_that_is_not_understood_shows_the_usage() {
    for args in [vec!["--shoot"], vec!["--shots"], vec!["--help"]] {
        let Err(StoriesError::Usage(usage)) = sample().run_with(args.clone()) else {
            panic!("{args:?} was accepted");
        };
        assert!(usage.contains("usage: [--story <name>]"), "{usage}");
    }
}

#[test]
fn a_story_that_does_not_exist_is_an_error_before_anything_runs() {
    let result = sample().run_with(["--check", "--story", "missing"]);
    assert!(matches!(result, Err(StoriesError::UnknownStory { .. })));
}

#[test]
fn the_settings_and_the_control_values_come_from_the_arguments() -> TestResult {
    let args = [
        "--check",
        "--frame",
        "phone",
        "--touch",
        "--dark",
        "--interface-size",
        "18",
        "--scale",
        "2",
        "--set",
        "variant=secondary",
    ];
    sample().run_with(args)?;
    sample().run_with(["--list", "--json", "--story", "buttons-counter"])?;
    let result = sample().run_with(["--check", "--set", "colour=red"]);
    assert!(matches!(result, Err(StoriesError::UnknownControl { .. })));
    Ok(())
}

#[test]
fn settings_that_are_not_understood_show_the_usage() {
    for args in [
        vec!["--frame", "huge"],
        vec!["--json"],
        vec!["--set", "label"],
        vec!["--list", "--check"],
        vec!["--interface-size", "big"],
        vec!["--scale", "0"],
    ] {
        let Err(StoriesError::Usage(usage)) = sample().run_with(args.clone()) else {
            panic!("{args:?} was accepted");
        };
        assert!(usage.contains("usage: [--story <name>]"), "{usage}");
    }
}
