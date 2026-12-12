use crate::controls::{ControlInfo, ControlKind, Store};
use crate::error::StoriesError;
use crate::frame::Frame;
use crate::stories::{Stories, Story};
use crate::workbench::Workbench;
use rouge::core::InputKind;
use rouge::core::access::{Action, Role};
use rouge::core::testing::{Shot, TestError, TestUi};
use rouge::reactive::Runtime;
use rouge::widgets::testing::component_test;
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::PathBuf;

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
        let dir = dir.into();
        let shoot = |ui: &mut TestUi, name: String| {
            ui.shots_into(dir.clone());
            ui.shot(&name)
        };
        let shots = self.each(|story, values| {
            let mut shots = Vec::new();
            for dark in self.dark.map_or(vec![false, true], |dark| vec![dark]) {
                let appearance = if dark { "dark" } else { "light" };
                let lit = self.clone().dark(dark);
                shots.push(lit.clone().with_ui(story, false, |ui, store| {
                    values.note(store);
                    shoot(ui, format!("{}-{appearance}", story.slug))
                })??);
                if !story.states.is_empty() {
                    let name = format!("{}-states-{appearance}", story.slug);
                    shots.push(lit.states_shot(story, |ui| shoot(ui, name.clone()))?);
                }
            }
            Ok(shots)
        })?;
        Ok(shots.into_iter().flatten().collect())
    }

    pub fn check(&self) -> Result<(), StoriesError> {
        let problems = self.each(|story, values| {
            let mut problems = self.clone().with_ui(story, false, |ui, store| {
                values.note(store);
                problems(ui, story)
            })?;
            if !story.desktop_only {
                problems.extend(self.phone_problems(story)?);
            }
            if !story.states.is_empty() {
                problems.extend(self.clone().with_ui(story, true, |ui, _| {
                    let inside = |problem| format!("in the states, {problem}");
                    match ui.text_of("wb-states-problem") {
                        Some(problem) => vec![problem],
                        None => problems_of(ui).into_iter().map(inside).collect(),
                    }
                })?);
            }
            let named = |problem| format!("{}: {problem}", story.name);
            Ok(problems.into_iter().map(named).collect::<Vec<_>>())
        })?;
        let failures: Vec<String> = problems.into_iter().flatten().collect();
        if failures.is_empty() {
            Ok(())
        } else {
            Err(StoriesError::Failed(failures))
        }
    }

    pub fn listing(&self) -> Result<Vec<Listed>, StoriesError> {
        self.each(|story, values| {
            Ok(self.clone().with_ui(story, false, |_, store| {
                values.note(store);
                Listed {
                    id: story.slug.clone(),
                    name: story.name.clone(),
                    source: format!("{}:{}", story.source.file(), story.source.line()),
                    play: story.play.is_some(),
                    desktop_only: story.desktop_only,
                    states: story.states.clone(),
                    controls: store.declared.with(Clone::clone),
                }
            })?)
        })
    }

    fn each<T>(
        &self,
        mut visit: impl FnMut(&Story, &mut Values) -> Result<T, StoriesError>,
    ) -> Result<Vec<T>, StoriesError> {
        self.validate()?;
        let mut values = Values::default();
        let visited = self.list.iter().map(|story| visit(story, &mut values));
        let visited = visited.collect::<Result<_, _>>()?;
        values.finish(self)?;
        Ok(visited)
    }

    fn states_shot(
        self,
        story: &Story,
        shoot: impl Fn(&mut TestUi) -> Result<Shot, TestError>,
    ) -> Result<Shot, TestError> {
        let window = self.window();
        let fitted = self.clone().with_ui(story, true, |ui, _| {
            let grid = ui
                .bounds_of("wb-states")
                .map_or(0.0, |grid| grid.size.height);
            if grid > window.height {
                Err(Frame::Sized(window.width, grid.min(TALLEST)))
            } else {
                Ok(shoot(ui))
            }
        })?;
        match fitted {
            Ok(result) => result,
            Err(tall) => self.frame(tall).with_ui(story, true, |ui, _| shoot(ui))?,
        }
    }

    fn phone_problems(&self, story: &Story) -> Result<Vec<String>, TestError> {
        if self.frame == Frame::Phone && self.touch {
            return Ok(Vec::new());
        }
        let phone = self.clone().frame(Frame::Phone).touch(true);
        let size = phone.window();
        let cut = phone.with_ui(story, false, |ui, _| {
            ui.outline().within("wb-stage").cut_off()
        })?;
        if cut.is_empty() {
            return Ok(Vec::new());
        }
        Ok(vec![format!(
            "on a phone ({} by {} with touch) the window cuts off: {}; mark a story that only \
             makes sense on a desktop with Stories::desktop_only",
            size.width,
            size.height,
            cut.join(", ")
        )])
    }

    fn with_ui<T>(
        self,
        story: &Story,
        states: bool,
        read: impl FnOnce(&mut TestUi, Store) -> T,
    ) -> Result<T, TestError> {
        let _entered = Runtime::new().enter();
        let (size, kept) = (self.window(), Store::new(self.values.clone()));
        let input = if self.touch {
            InputKind::Touch
        } else {
            InputKind::Pointer
        };
        let builder = component_test()
            .size(size.width, size.height)
            .scale(self.scale)
            .input(input)
            .fonts(self.fonts.iter().cloned());
        let alone = Stories {
            list: vec![story.clone()],
            dark: Some(self.dark.unwrap_or(false)),
            show_states: states,
            ..self
        };
        let mut ui = builder.build(move || Workbench::with_store(alone, kept));
        ui.run_until_idle()?;
        Ok(read(&mut ui, kept))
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
