use crate::common::sample;
use rouge::core::testing::TestResult;
use rouge_stories::StoriesError;
use std::fs::read_dir;
use tempfile::tempdir;

#[test]
fn shots_of_one_story_in_one_appearance_are_written_where_asked() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().display().to_string();
    let args = [
        "--shots",
        &path,
        "--story",
        "buttons-plain",
        "--dark",
        "--frame",
        "200x100",
    ];
    sample().run_with(args)?;
    let names: Vec<String> = read_dir(dir.path())?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, std::io::Error>>()?;
    assert_eq!(names, ["buttons-plain-dark.png"]);
    Ok(())
}

#[test]
fn the_check_and_the_list_run_without_a_window() -> TestResult {
    sample().run_with(["--check"])?;
    sample().run_with(["--list"])?;
    Ok(())
}

#[test]
fn an_argument_that_is_not_understood_shows_the_usage() {
    for args in [
        vec!["--shoot"],
        vec!["--shots"],
        vec!["--frame", "watch"],
        vec!["--help"],
    ] {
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
