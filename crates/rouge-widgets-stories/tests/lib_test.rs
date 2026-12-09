use rouge_stories::StoriesError;
use rouge_widgets_stories::stories;
use std::error::Error;
use std::fs::{read_dir, read_to_string};
use std::path::Path;

const EXEMPT: [(&str, &str); 5] = [
    (
        "focus_ring",
        "it is a style that the sortable handles and other focusable rows already wear",
    ),
    (
        "identity_color",
        "the avatar stories show the color through `identity`",
    ),
    ("indent", "the tree story shows it as the depth of a row"),
    (
        "syntax_spans",
        "the code editor and markdown stories show the spans it styles",
    ),
    (
        "syntax_theme",
        "the code editor and markdown stories show it as their default theme",
    ),
];

#[test]
fn every_story_passes_its_checks() -> Result<(), StoriesError> {
    stories().check()
}

#[test]
fn every_widget_constructor_is_used_in_a_story_source() -> Result<(), Box<dyn Error>> {
    let constructors = widget_constructors()?;
    let sources = story_sources()?;
    let missing: Vec<&String> = constructors
        .iter()
        .filter(|name| EXEMPT.iter().all(|(exempt, _)| exempt != name))
        .filter(|name| !sources.iter().any(|source| uses(source, name)))
        .collect();
    assert!(
        missing.is_empty(),
        "show each of these rouge-widgets functions in a story of crates/rouge-widgets-stories, \
         or list it in EXEMPT with the reason it needs none: {missing:?}"
    );
    let stale: Vec<&str> = EXEMPT
        .iter()
        .map(|(exempt, _)| *exempt)
        .filter(|exempt| constructors.iter().all(|name| name != exempt))
        .collect();
    assert!(
        stale.is_empty(),
        "remove these from EXEMPT, because rouge-widgets does not export them: {stale:?}"
    );
    Ok(())
}

fn widget_constructors() -> Result<Vec<String>, Box<dyn Error>> {
    let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rouge-widgets/src/lib.rs");
    let source = read_to_string(lib)?;
    let mut names = Vec::new();
    for item in source.split(';') {
        let Some((attributes, exported)) = item.split_once("pub use ") else {
            continue;
        };
        if attributes.contains("feature = \"webview\"") && !cfg!(feature = "webview") {
            continue;
        }
        let leaves = exported
            .rsplit_once("::")
            .map_or(exported, |(_, leaves)| leaves);
        names.extend(
            leaves
                .trim_matches(['{', '}'])
                .split(',')
                .map(str::trim)
                .filter(|name| name.starts_with(|first: char| first.is_ascii_lowercase()))
                .map(str::to_owned),
        );
    }
    Ok(names)
}

fn story_sources() -> Result<Vec<String>, Box<dyn Error>> {
    let mut sources = Vec::new();
    for entry in read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))? {
        let source = read_to_string(entry?.path())?;
        if source.contains(".story(") {
            sources.push(source);
        }
    }
    Ok(sources)
}

fn uses(source: &str, name: &str) -> bool {
    let word = |letter: char| letter.is_alphanumeric() || letter == '_';
    source.match_indices(name).any(|(at, _)| {
        let (before, after) = (&source[..at], &source[at + name.len()..]);
        let tag = before.ends_with('<') && !after.starts_with(word);
        let call = after.starts_with('(')
            && !before.ends_with(word)
            && !before.ends_with('.')
            && !before.ends_with("fn ");
        tag || call
    })
}
