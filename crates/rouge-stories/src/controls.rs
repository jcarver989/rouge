use crate::stories::slug;
use rouge::core::{AnyView, Styled, View, div, text, view};
use rouge::persist::{Persist, persisted};
use rouge::reactive::{Callback, Memo, Scope, Signal, Stored, memo, signal, stored};
use rouge::widgets::tokens::Space;
use rouge::widgets::{
    SegmentedControl, Slotted, UiStyles, segment, segmented_control, select, slider, text_input,
    toggle,
};
use serde::Serialize;
use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::ops::RangeInclusive;
use std::rc::Rc;

const SEGMENTS: usize = 4;
const EDITOR_WIDTH: f32 = 240.0;
const KEPT_EVENTS: usize = 200;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ControlKind {
    Bool {
        default: bool,
    },
    Text {
        default: String,
    },
    Number {
        default: f32,
        min: f32,
        max: f32,
    },
    Choice {
        default: String,
        options: Vec<String>,
    },
    Action,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ControlInfo {
    pub name: String,
    #[serde(flatten)]
    pub kind: ControlKind,
}

#[derive(Clone)]
pub(crate) struct Control {
    pub(crate) name: String,
    pub(crate) editor: Rc<dyn Fn() -> AnyView>,
}

#[derive(Clone, Copy)]
pub(crate) struct Store {
    scope: Scope,
    persist: bool,
    values: Stored<HashMap<String, Box<dyn Any>>>,
    overrides: Stored<Vec<(String, String)>>,
    pub(crate) shown: Signal<Vec<Control>>,
    pub(crate) declared: Stored<Vec<ControlInfo>>,
    pub(crate) used: Stored<HashSet<String>>,
    pub(crate) rejected: Stored<Vec<String>>,
    pub(crate) events: Signal<Vec<String>>,
}

impl Store {
    pub(crate) fn new(overrides: Vec<(String, String)>) -> Store {
        Store {
            persist: true,
            ..Store::detached(overrides)
        }
    }

    pub(crate) fn detached(overrides: Vec<(String, String)>) -> Store {
        Store {
            persist: false,
            scope: Scope::current().unwrap_or_else(Scope::root),
            values: stored(HashMap::new()),
            overrides: stored(overrides),
            shown: signal(Vec::new()),
            declared: stored(Vec::new()),
            used: stored(HashSet::new()),
            rejected: stored(Vec::new()),
            events: signal(Vec::new()),
        }
    }

    pub(crate) fn reporting_to(self, events: Signal<Vec<String>>) -> Store {
        Store { events, ..self }
    }

    pub(crate) fn controls(self, story: &str) -> Controls {
        self.shown.set(Vec::new());
        self.declared.set(Vec::new());
        Controls {
            story: stored(story.to_owned()),
            store: self,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Controls {
    story: Stored<String>,
    store: Store,
}

impl Controls {
    pub fn bool(self, name: &str, default: bool) -> Signal<bool> {
        let kind = ControlKind::Bool { default };
        let parse = |value: &str| match value {
            "true" | "on" | "yes" => Some(true),
            "false" | "off" | "no" => Some(false),
            _ => None,
        };
        self.control(name, default, kind, parse, |value, id, label| {
            view! { <toggle checked=value access_label=label test_id=id/> }
        })
    }

    pub fn text(self, name: &str, default: impl Into<String>) -> Signal<String> {
        let default = default.into();
        let kind = ControlKind::Text {
            default: default.clone(),
        };
        let parse = |value: &str| Some(value.to_owned());
        self.control(name, default, kind, parse, |value, id, label| {
            view! { <text_input value=value access_label=label test_id=id w=EDITOR_WIDTH/> }
        })
    }

    pub fn number(self, name: &str, default: f32, range: RangeInclusive<f32>) -> Signal<f32> {
        let (min, max) = (*range.start(), *range.end());
        let kind = ControlKind::Number { default, min, max };
        let parse = move |value: &str| {
            let number = value.parse::<f32>().ok()?;
            (min..=max).contains(&number).then_some(number)
        };
        let range = (min, max);
        self.control(name, default, kind, parse, move |value, id, label| {
            view! {
                <div flex items_center gap=Space::X3>
                    <slider value=value range=range access_label=label test_id=id w=EDITOR_WIDTH/>
                    <text small secondary>{move || format!("{:.2}", value.get())}</text>
                </div>
            }
        })
    }

    pub fn choice<T: Clone + PartialEq + Debug + 'static>(
        self,
        name: &str,
        options: impl IntoIterator<Item = T>,
        default: T,
    ) -> Memo<T> {
        let options: Vec<(String, T)> = options
            .into_iter()
            .map(|option| (format!("{option:?}"), option))
            .collect();
        let labels: Vec<String> = options.iter().map(|(label, _)| label.clone()).collect();
        let kind = ControlKind::Choice {
            default: format!("{default:?}"),
            options: labels.clone(),
        };
        let known = labels.clone();
        let parse = move |value: &str| {
            let wanted = slug(value);
            known.iter().find(|label| slug(label) == wanted).cloned()
        };
        let pairs: Vec<(String, String)> = labels
            .iter()
            .map(|label| (label.clone(), label.clone()))
            .collect();
        let chosen = self.control(
            name,
            format!("{default:?}"),
            kind,
            parse,
            move |value, id, label| {
                if pairs.len() <= SEGMENTS {
                    return segments(&id, value, pairs.clone()).into_any();
                }
                let menu = select(value, pairs.clone()).access_label(label);
                div().w(EDITOR_WIDTH).test_id(id).child(menu).into_any()
            },
        );
        memo(move || {
            let found = chosen.with(|label| options.iter().find(|(name, _)| name == label));
            found.map_or_else(|| default.clone(), |(_, option)| option.clone())
        })
    }

    pub fn action(self, name: &str) -> Callback {
        let (events, name) = (self.store.events, name.to_owned());
        self.declare(&name, ControlKind::Action);
        Callback::from(move || {
            events.update(|events| {
                events.push(name.clone());
                let extra = events.len().saturating_sub(KEPT_EVENTS);
                events.drain(..extra);
            });
        })
    }

    fn declare(self, name: &str, kind: ControlKind) {
        self.store.declared.update(|declared| {
            if declared.iter().all(|control| control.name != name) {
                declared.push(ControlInfo {
                    name: name.to_owned(),
                    kind,
                });
            }
        });
    }

    fn control<T: 'static, U: View>(
        self,
        name: &str,
        default: T,
        kind: ControlKind,
        parse: impl Fn(&str) -> Option<T>,
        editor: impl Fn(Signal<T>, String, String) -> U + 'static,
    ) -> Signal<T>
    where
        Signal<T>: Persist,
    {
        let (store, slug) = (self.store, slug(name));
        let expected = expected(&kind);
        self.declare(name, kind);
        let key = self.story.with(|story| format!("control-{story}-{slug}"));
        let known = store.values.with(|values| {
            let value = values.get(&key)?;
            value.downcast_ref::<Signal<T>>().copied()
        });
        let value = known.unwrap_or_else(|| {
            let wanted = store.overrides.with(|overrides| {
                let found = overrides.iter().find(|(control, _)| *control == slug);
                found.map(|(_, wanted)| wanted.clone())
            });
            let start = wanted.and_then(|wanted| {
                store.used.update(|used| {
                    used.insert(slug.clone());
                });
                let parsed = parse(&wanted);
                if parsed.is_none() {
                    store.rejected.update(|rejected| {
                        rejected.push(format!("{name}={wanted}: the value must be {expected}"));
                    });
                }
                parsed
            });
            let value = store.scope.run(|| match start {
                Some(start) => signal(start),
                None if store.persist => persisted(key.clone(), signal(default)),
                None => signal(default),
            });
            store.values.update(|values| {
                values.insert(key, Box::new(value));
            });
            value
        });
        let (id, name) = (format!("wb-control-{slug}"), name.to_owned());
        store.shown.update(|shown| {
            if shown.iter().all(|control| control.name != name) {
                let label = name.clone();
                let editor = move || editor(value, id.clone(), label.clone()).into_any();
                shown.push(Control {
                    name,
                    editor: Rc::new(editor),
                });
            }
        });
        value
    }
}

fn expected(kind: &ControlKind) -> String {
    match kind {
        ControlKind::Bool { .. } => "true or false".into(),
        ControlKind::Text { .. } | ControlKind::Action => "text".into(),
        ControlKind::Number { min, max, .. } => format!("a number from {min} to {max}"),
        ControlKind::Choice { options, .. } => format!("one of {}", options.join(", ")),
    }
}

pub(crate) fn segments<T: Clone + PartialEq + 'static>(
    id: &str,
    value: Signal<T>,
    options: impl IntoIterator<Item = (T, String)>,
) -> SegmentedControl {
    let segments = options.into_iter().map(|(option, label)| {
        let (picked, part) = (option.clone(), format!("{id}-{}", slug(&label)));
        view! {
            <segment label=label test_id=part selected={move || value.with(|now| *now == option)}
                     on_click={move || value.set(picked.clone())}/>
        }
    });
    view! { <segmented_control test_id=id>{..segments}</segmented_control> }
}
