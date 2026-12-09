use rouge_stories::StoriesError;

fn main() -> Result<(), StoriesError> {
    rouge_widgets_stories::stories().run()
}
