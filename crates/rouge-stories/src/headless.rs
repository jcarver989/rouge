use crate::controls::{ControlInfo, ControlKind, Store};
use crate::error::StoriesError;
use crate::frame::Frame;
use crate::stories::{Stories, Story};
use crate::workbench::Workbench;
use rouge::core::InputKind;
use rouge::core::Size;
use rouge::core::access::{Action, Role};
use rouge::core::testing::{Shot, TestUi};
use rouge::core::{Outline, OutlineNode, Rect};
use rouge::reactive::Runtime;
use rouge::widgets::testing::component_test;
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::PathBuf;

const SETTLE: f64 = 1.0;
const SLACK: f32 = 0.5;
const TALLEST: f32 = 4000.0;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Listed {
    pub id: String,
    pub name: String,
    pub source: String,
    pub play: bool,
    pub desktop_only: bool,
    pub states: Vec<String>,
    pub controls: Vec<ControlInfo>,
}

#[derive(Clone, Copy)]
struct Placement {
    size: Size,
    touch: bool,
    dark: bool,
    states: bool,
}

#[derive(Default)]
struct Values {
    used: BTreeSet<String>,
    rejected: BTreeSet<String>,
    known: BTreeSet<String>,
}

impl Values {
    fn note(&mut self, store: Store) {
        store
            .used
            .with(|used| self.used.extend(used.iter().cloned()));
        store
            .rejected
            .with(|rejected| self.rejected.extend(rejected.iter().cloned()));
        store.declared.with(|declared| {
            let named = declared
                .iter()
                .filter(|control| control.kind != ControlKind::Action);
            self.known.extend(named.map(|control| control.name.clone()));
        });
    }

    fn finish(self, stories: &Stories) -> Result<(), StoriesError> {
        let unknown = stories
            .values
            .iter()
            .find(|(name, _)| !self.used.contains(name));
        if let Some((name, _)) = unknown {
            return Err(StoriesError::UnknownControl {
                name: name.clone(),
                known: self.known.into_iter().collect(),
            });
        }
        if !self.rejected.is_empty() {
            return Err(StoriesError::BadControlValue(
                self.rejected.into_iter().collect(),
            ));
        }
        Ok(())
    }
}

impl Stories {
    pub fn shots(&self, dir: impl Into<PathBuf>) -> Result<Vec<Shot>, StoriesError> {
        self.validate()?;
        let (dir, mut values) = (dir.into(), Values::default());
        let mut shots = Vec::new();
        for story in &self.list {
            for dark in self.dark.map_or(vec![false, true], |dark| vec![dark]) {
                let appearance = if dark { "dark" } else { "light" };
                {
                    let _entered = Runtime::new().enter();
                    let (mut ui, store) = self.ui(story, self.placement(dark));
                    values.note(store);
                    ui.shots_into(dir.clone());
                    shots.push(ui.shot(&format!("{}-{appearance}", story.slug))?);
                }
                if !story.states.is_empty() {
                    let _entered = Runtime::new().enter();
                    let mut ui = self.states_ui(story, dark);
                    ui.shots_into(dir.clone());
                    shots.push(ui.shot(&format!("{}-states-{appearance}", story.slug))?);
                }
            }
        }
        values.finish(self)?;
        Ok(shots)
    }

    pub fn check(&self) -> Result<(), StoriesError> {
        self.validate()?;
        let (mut failures, mut values) = (Vec::new(), Values::default());
        for story in &self.list {
            let mut problems = {
                let _entered = Runtime::new().enter();
                let (mut ui, store) = self.ui(story, self.placement(self.dark.unwrap_or(false)));
                values.note(store);
                problems(&mut ui, story)
            };
            if !story.desktop_only {
                problems.extend(self.phone_problems(story));
            }
            if !story.states.is_empty() {
                let _entered = Runtime::new().enter();
                let placement = Placement {
                    states: true,
                    ..self.placement(self.dark.unwrap_or(false))
                };
                let (mut ui, _) = self.ui(story, placement);
                match ui.text_of("wb-states-problem") {
                    Some(problem) => problems.push(problem),
                    None => problems.extend(
                        problems_of(&mut ui)
                            .into_iter()
                            .map(|problem| format!("in the states, {problem}")),
                    ),
                }
            }
            let named = |problem| format!("{}: {problem}", story.name);
            failures.extend(problems.into_iter().map(named));
        }
        values.finish(self)?;
        if failures.is_empty() {
            Ok(())
        } else {
            Err(StoriesError::Failed(failures))
        }
    }

    pub fn listing(&self) -> Result<Vec<Listed>, StoriesError> {
        self.validate()?;
        let (mut listed, mut values) = (Vec::new(), Values::default());
        for story in &self.list {
            let _entered = Runtime::new().enter();
            let (_ui, store) = self.ui(story, self.placement(self.dark.unwrap_or(false)));
            values.note(store);
            listed.push(Listed {
                id: story.slug.clone(),
                name: story.name.clone(),
                source: format!("{}:{}", story.source.file(), story.source.line()),
                play: story.play.is_some(),
                desktop_only: story.desktop_only,
                states: story.states.clone(),
                controls: store.declared.with(Clone::clone),
            });
        }
        values.finish(self)?;
        Ok(listed)
    }

    fn states_ui(&self, story: &Story, dark: bool) -> TestUi {
        let placement = Placement {
            states: true,
            ..self.placement(dark)
        };
        let (ui, _) = self.ui(story, placement);
        let Some(grid) = ui.bounds_of("wb-states") else {
            return ui;
        };
        if grid.size.height <= placement.size.height {
            return ui;
        }
        drop(ui);
        let tall = Placement {
            size: Size::new(placement.size.width, grid.size.height.min(TALLEST)),
            ..placement
        };
        self.ui(story, tall).0
    }

    fn placement(&self, dark: bool) -> Placement {
        Placement {
            size: self.window(),
            touch: self.touch,
            dark,
            states: false,
        }
    }

    fn phone_problems(&self, story: &Story) -> Vec<String> {
        let phone = Frame::Phone.size().unwrap_or(self.window());
        if self.frame == Frame::Phone && self.touch {
            return Vec::new();
        }
        let _entered = Runtime::new().enter();
        let placement = Placement {
            size: phone,
            touch: true,
            dark: self.dark.unwrap_or(false),
            states: false,
        };
        let (ui, _) = self.ui(story, placement);
        let cut = beyond(&ui.outline());
        if cut.is_empty() {
            return Vec::new();
        }
        vec![format!(
            "on a phone ({} by {} with touch) the window cuts off: {}; mark a story that only \
             makes sense on a desktop with Stories::desktop_only",
            phone.width,
            phone.height,
            cut.join(", ")
        )]
    }

    fn ui(&self, story: &Story, placement: Placement) -> (TestUi, Store) {
        let alone = Stories {
            list: vec![story.clone()],
            ..self.clone()
        };
        let kept = Store::new(self.values.clone());
        let alone = alone.dark(placement.dark).show_states(placement.states);
        let solo = Workbench::with_store(alone, kept);
        let input = if placement.touch {
            InputKind::Touch
        } else {
            InputKind::Pointer
        };
        let mut ui = component_test()
            .size(placement.size.width, placement.size.height)
            .scale(self.scale)
            .input(input)
            .fonts(self.fonts.iter().cloned())
            .build(move || solo);
        ui.run(SETTLE);
        (ui, kept)
    }
}

fn problems(ui: &mut TestUi, story: &Story) -> Vec<String> {
    let mut problems = problems_of(ui);
    let transcript = ui.run_script(story.play.as_deref().unwrap_or_default());
    problems.extend(transcript.entries.iter().filter_map(|entry| {
        let error = entry.error.as_ref()?;
        Some(format!("the step `{}` failed: {error}", entry.step))
    }));
    problems
}

fn problems_of(ui: &mut TestUi) -> Vec<String> {
    let mut problems = unnamed(ui);
    let stale: Vec<String> = ui.stale_reads().iter().map(ToString::to_string).collect();
    if !stale.is_empty() {
        problems.push(format!(
            "a signal read while a view was built will not update that view: {}",
            stale.join(", ")
        ));
    }
    problems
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

fn beyond(outline: &Outline) -> Vec<String> {
    let Some(window) = outline.nodes.first().map(|node| node.bounds) else {
        return Vec::new();
    };
    let inside = |bounds: Rect| {
        bounds.origin.x >= window.origin.x - SLACK && bounds.max().x <= window.max().x + SLACK
    };
    let (mut scrolled, mut above) = (None::<usize>, Vec::<&OutlineNode>::new());
    let mut cut = Vec::new();
    for node in &outline.nodes[1..] {
        if scrolled.is_some_and(|depth| node.depth <= depth) {
            scrolled = None;
        }
        while above
            .last()
            .is_some_and(|parent| parent.depth >= node.depth)
        {
            above.pop();
        }
        let read = node.is_interactive() || node.role == Role::Label;
        let clipped = above
            .iter()
            .any(|parent| parent.test_id.as_deref() != Some("wb-stage") && inside(parent.bounds));
        let shown = node.visible || !clipped;
        if read && shown && !inside(node.bounds) && scrolled.is_none() {
            cut.push(format!("{} at {}", node.head(), node.bounds));
        }
        if node.scroll.is_some() && scrolled.is_none() {
            scrolled = Some(node.depth);
        }
        above.push(node);
    }
    cut
}
