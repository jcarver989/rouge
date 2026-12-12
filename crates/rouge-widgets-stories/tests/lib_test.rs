use rouge_stories::StoriesError;
use rouge_widgets_stories::stories;

#[test]
fn every_story_passes_its_checks() -> Result<(), StoriesError> {
    stories().check()
}
