use rouge_stories::StoriesError;
use rouge_widgets_stories::stories;
use std::collections::BTreeSet;
use std::error::Error;
use std::fs::read_to_string;
use std::path::Path;

const STORIES: &str = "crates/rouge-widgets-stories/src/";

const EXEMPT: [(&str, &str); 9] = [
    ("completion", "the composer stories show its triggers"),
    ("dock", "it is private to rouge-widgets"),
    (
        "interface_size",
        "the workbench toolbar sets it for every story",
    ),
    (
        "roving",
        "the list and menu stories show its keyboard focus",
    ),
    ("snap", "it is private to rouge-widgets"),
    (
        "style",
        "the foundation stories show the fonts, radii and materials it carries",
    ),
    (
        "syntax",
        "the code editor and markdown stories show its highlighting",
    ),
    ("testing", "it is a test helper"),
    ("util", "it holds helpers that every widget uses"),
];

#[test]
fn every_story_passes_its_checks() -> Result<(), StoriesError> {
    stories().check()
}

#[test]
fn every_widget_module_has_a_story_in_the_file_of_the_same_name() -> Result<(), Box<dyn Error>> {
    let covered: BTreeSet<String> = stories()
        .listing()?
        .into_iter()
        .filter_map(|listed| {
            let file = listed.source.strip_prefix(STORIES)?;
            Some(file.split_once(".rs")?.0.to_owned())
        })
        .collect();
    let missing: Vec<String> = widget_modules()?
        .into_iter()
        .filter(|module| EXEMPT.iter().all(|(exempt, _)| exempt != module))
        .filter(|module| !covered.contains(module))
        .collect();
    assert!(
        missing.is_empty(),
        "add a story for each of these rouge-widgets modules to {STORIES}<module>.rs and add the \
         module to src/lib.rs: {missing:?}"
    );
    Ok(())
}

fn widget_modules() -> Result<Vec<String>, Box<dyn Error>> {
    let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rouge-widgets/src/lib.rs");
    let source = read_to_string(lib)?;
    let mut modules = Vec::new();
    let mut webview = false;
    for line in source.lines().map(str::trim) {
        if line == "#[cfg(feature = \"webview\")]" {
            webview = true;
            continue;
        }
        let declared = line
            .strip_prefix("pub mod ")
            .or_else(|| line.strip_prefix("mod "))
            .and_then(|rest| rest.strip_suffix(';'));
        if let Some(module) = declared
            && (!webview || cfg!(feature = "webview"))
        {
            modules.push(module.to_owned());
        }
        if !line.starts_with("#[") {
            webview = false;
        }
    }
    Ok(modules)
}
