use rouge::core::{AnyView, Styled, View, div, text};
use rouge::persist::{Persist, persisted};
use rouge::reactive::{Callback, Scope, Signal, Stored, signal, stored};
use rouge::widgets::tokens::Space;
use rouge::widgets::{UiStyles, segment, segmented_control, select, slider, text_input, toggle};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Error as JsonError;
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Debug;
use std::ops::RangeInclusive;
use std::rc::Rc;

const SEGMENTS: usize = 4;
const EDITOR_WIDTH: f32 = 240.0;
const KEPT_EVENTS: usize = 200;

type Editor = Rc<dyn Fn() -> AnyView>;
type Key = (String, String);

#[derive(Clone)]
pub(crate) struct Control {
    pub(crate) name: String,
    pub(crate) editor: Editor,
}

#[derive(Clone)]
pub(crate) struct Store {
    scope: Scope,
    values: Rc<RefCell<HashMap<Key, Box<dyn Any>>>>,
    pub(crate) events: Signal<Vec<String>>,
}

impl Store {
    pub(crate) fn new() -> Store {
        Store {
            scope: Scope::current().unwrap_or_else(Scope::root),
            values: Rc::default(),
            events: signal(Vec::new()),
        }
    }

    fn value<T: Copy + 'static>(&self, key: Key, create: impl FnOnce() -> T) -> T {
        let known = self
            .values
            .borrow()
            .get(&key)
            .and_then(|value| value.downcast_ref::<T>())
            .copied();
        known.unwrap_or_else(|| {
            let value = self.scope.run(create);
            self.values.borrow_mut().insert(key, Box::new(value));
            value
        })
    }
}

pub struct Controls {
    story: String,
    values: Store,
    shown: Vec<Control>,
}

impl Controls {
    pub(crate) fn new(story: &str, values: Store) -> Controls {
        Controls {
            story: story.to_owned(),
            values,
            shown: Vec::new(),
        }
    }

    pub(crate) fn finish(self) -> Vec<Control> {
        self.shown
    }

    pub fn bool(&mut self, name: &str, default: bool) -> Signal<bool> {
        let value = self.kept(name, default);
        let id = id(name);
        let label = name.to_owned();
        self.add(name, move || {
            toggle(value)
                .access_label(label.clone())
                .test_id(id.clone())
        });
        value
    }

    pub fn text(&mut self, name: &str, default: impl Into<String>) -> Signal<String> {
        let value = self.kept(name, default.into());
        let id = id(name);
        let label = name.to_owned();
        self.add(name, move || {
            text_input(value)
                .access_label(label.clone())
                .test_id(id.clone())
                .w(EDITOR_WIDTH)
        });
        value
    }

    pub fn number(&mut self, name: &str, default: f32, range: RangeInclusive<f32>) -> Signal<f32> {
        let value = self.kept(name, default);
        let id = id(name);
        let label = name.to_owned();
        self.add(name, move || {
            let shown = text(move || format!("{:.2}", value.get()))
                .small()
                .secondary();
            div()
                .flex()
                .items_center()
                .gap(Space::X3)
                .child(
                    slider(value)
                        .range((*range.start(), *range.end()))
                        .access_label(label.clone())
                        .test_id(id.clone())
                        .w(EDITOR_WIDTH),
                )
                .child(shown)
        });
        value
    }

    pub fn choice<T: Clone + PartialEq + Debug + 'static>(
        &mut self,
        name: &str,
        options: impl IntoIterator<Item = T>,
        default: T,
    ) -> Signal<T> {
        let options: Vec<(T, String)> = options
            .into_iter()
            .map(|option| {
                let label = format!("{option:?}");
                (option, label)
            })
            .collect();
        let key = self.key(name);
        let saved = saved_as(&key);
        let labels = options.clone();
        let chosen = self.values.value(key, move || {
            let chosen = Chosen {
                value: signal(default),
                options: stored(labels),
            };
            persisted(saved, chosen)
        });
        let value = chosen.value;
        let id = id(name);
        let label = name.to_owned();
        self.add(name, move || {
            if options.len() > SEGMENTS {
                let menu = select(value, options.clone()).access_label(label.clone());
                return div()
                    .w(EDITOR_WIDTH)
                    .test_id(id.clone())
                    .child(menu)
                    .into_any();
            }
            let segments = options.iter().cloned().map(|(option, label)| {
                let (picked, part) = (option.clone(), format!("{id}-{}", label.to_lowercase()));
                segment(label)
                    .test_id(part)
                    .selected(move || value.with(|now| *now == option))
                    .on_click(move || value.set(picked.clone()))
            });
            segmented_control()
                .test_id(id.clone())
                .children(segments)
                .into_any()
        });
        value
    }

    pub fn action(&mut self, name: &str) -> Callback {
        let (events, name) = (self.values.events, name.to_owned());
        Callback::from(move || {
            events.update(|events| {
                events.push(name.clone());
                let extra = events.len().saturating_sub(KEPT_EVENTS);
                events.drain(..extra);
            });
        })
    }

    fn key(&self, name: &str) -> Key {
        (self.story.clone(), name.to_owned())
    }

    fn kept<T: Serialize + DeserializeOwned + 'static>(
        &mut self,
        name: &str,
        default: T,
    ) -> Signal<T> {
        let key = self.key(name);
        let saved = saved_as(&key);
        self.values
            .value(key, move || persisted(saved, signal(default)))
    }

    fn add<T: View>(&mut self, name: &str, editor: impl Fn() -> T + 'static) {
        if self.shown.iter().any(|control| control.name == name) {
            return;
        }
        self.shown.push(Control {
            name: name.to_owned(),
            editor: Rc::new(move || editor().into_any()),
        });
    }
}

struct Chosen<T: 'static> {
    value: Signal<T>,
    options: Stored<Vec<(T, String)>>,
}

impl<T> Clone for Chosen<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Chosen<T> {}

impl<T: Clone + PartialEq + 'static> Persist for Chosen<T> {
    fn load(&self, saved: &str) -> Result<(), JsonError> {
        let label: String = serde_json::from_str(saved)?;
        let option = self.options.with(|options| {
            let found = options.iter().find(|(_, name)| *name == label);
            found.map(|(option, _)| option.clone())
        });
        if let Some(option) = option {
            self.value.set(option);
        }
        Ok(())
    }

    fn save(&self) -> Result<String, JsonError> {
        let label = self.value.with(|value| {
            self.options.with(|options| {
                let found = options.iter().find(|(option, _)| option == value);
                found.map(|(_, label)| label.clone())
            })
        });
        serde_json::to_string(&label.unwrap_or_default())
    }
}

fn id(name: &str) -> String {
    format!("control-{}", name.to_lowercase().replace(' ', "-"))
}

fn saved_as((story, name): &Key) -> String {
    format!("control-{story}-{}", name.to_lowercase().replace(' ', "-"))
}
