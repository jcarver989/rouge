use crate::error::{Failure, StoriesError};
use crate::stage::Solo;
use crate::stories::{Stories, Story};
use image::load_from_memory;
use rouge::core::access::{Action, Role};
use rouge::core::testing::{Shot, TestUi, TestUiBuilder};
use rouge::reactive::Runtime;
use rouge::render::headless::Image;
use rouge::widgets::bundled_fonts;
use std::env::var_os;
use std::fs::{create_dir_all, read, write};
use std::path::{Path, PathBuf};

const SETTLE: f64 = 1.0;
const TOLERANCE: u8 = 2;
const BLESS: &str = "ROUGE_STORIES_BLESS";

impl Stories {
    pub fn shots(&self, dir: impl Into<PathBuf>) -> Result<Vec<Shot>, StoriesError> {
        self.validate()?;
        let dir = dir.into();
        let appearances = match self.settings.dark {
            Some(dark) => vec![dark],
            None => vec![false, true],
        };
        let mut shots = Vec::new();
        for story in &self.list {
            for dark in &appearances {
                let _entered = Runtime::new().enter();
                let mut ui = self.ui(story, *dark);
                ui.shots_into(dir.clone());
                let appearance = if *dark { "dark" } else { "light" };
                shots.push(ui.shot(&format!("{}-{appearance}", story.slug))?);
            }
        }
        Ok(shots)
    }

    pub fn check(&self) -> Result<(), StoriesError> {
        self.validate()?;
        let mut failures = Vec::new();
        for story in &self.list {
            let problems = self.problems(story)?;
            failures.extend(problems.into_iter().map(|problem| Failure {
                story: story.name.clone(),
                problem,
            }));
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(StoriesError::Failed(failures))
        }
    }

    fn ui(&self, story: &Story, dark: bool) -> TestUi {
        let size = self.settings.frame.window();
        let solo = Solo::new(story.clone(), self).dark(dark);
        let fonts = bundled_fonts()
            .map(Into::into)
            .chain(self.fonts.iter().cloned());
        let mut ui = TestUiBuilder::default()
            .size(size.width, size.height)
            .input(self.settings.input())
            .fonts(fonts.collect::<Vec<_>>())
            .build(move || solo);
        ui.run(SETTLE);
        ui
    }

    fn problems(&self, story: &Story) -> Result<Vec<String>, StoriesError> {
        let _entered = Runtime::new().enter();
        let mut ui = self.ui(story, self.settings.dark.unwrap_or(false));
        let mut problems = Vec::new();
        let stale: Vec<String> = ui.stale_reads().iter().map(ToString::to_string).collect();
        if !stale.is_empty() {
            problems.push(format!(
                "a signal read while a view was built will not update that view: {}",
                stale.join(", ")
            ));
        }
        problems.extend(unnamed(&mut ui));
        if let Some(dir) = &self.goldens {
            problems.extend(compare(dir, story, &ui.render()?)?);
        }
        if let Some(script) = &story.play {
            let transcript = ui.run_script(script);
            problems.extend(transcript.entries.iter().filter_map(|entry| {
                let error = entry.error.as_ref()?;
                Some(format!("the step `{}` failed: {error}", entry.step))
            }));
        }
        Ok(problems)
    }
}

fn unnamed(ui: &mut TestUi) -> Vec<String> {
    let nodes = ui.access_nodes().into_iter().filter(|node| {
        let acts = node.actions.contains(&Action::Click) || node.actions.contains(&Action::Focus);
        acts && (node.role == Role::Unknown || node.name.is_empty())
    });
    nodes
        .map(|node| {
            format!(
                "a control has no role or no name for assistive technology: {:?} {:?} at {}",
                node.role, node.name, node.bounds
            )
        })
        .collect()
}

fn compare(dir: &Path, story: &Story, image: &Image) -> Result<Option<String>, StoriesError> {
    let golden = dir.join(format!("{}.png", story.slug));
    let actual = dir.join(format!("{}.actual.png", story.slug));
    let failed = |path: &Path| {
        let path = path.display().to_string();
        move |source| StoriesError::File { path, source }
    };
    let keep = |path: &Path| {
        create_dir_all(dir).map_err(failed(dir))?;
        let png = image
            .to_png()
            .map_err(rouge::core::testing::TestError::from)?;
        write(path, png).map_err(failed(path))
    };
    if var_os(BLESS).is_some() || !golden.exists() {
        keep(&golden)?;
        return Ok(None);
    }
    let bytes = read(&golden).map_err(failed(&golden))?;
    let Ok(expected) = load_from_memory(&bytes) else {
        return Ok(Some(format!("{} is not an image", golden.display())));
    };
    let diff = Image::from(expected.into_rgba8()).diff(image, TOLERANCE);
    if diff.is_empty() {
        return Ok(None);
    }
    keep(&actual)?;
    Ok(Some(format!(
        "it no longer looks like {} ({diff}); see {}, and set {BLESS}=1 to accept it",
        golden.display(),
        actual.display()
    )))
}
