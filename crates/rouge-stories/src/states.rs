use crate::controls::{ControlKind, Store};
use crate::stories::{Story, slug};
use rouge::core::{AnyView, Role, Styled, View, div, scroll, text, view};
use rouge::reactive::{Scope, Signal, run_once, untrack};
use rouge::widgets::tokens::Space;
use rouge::widgets::{UiStyles, scroll_view};

pub(crate) const MOST_STATES: usize = 48;
const MOST_ACROSS: usize = 8;

pub(crate) struct Axis {
    name: String,
    control: String,
    values: Vec<String>,
}

type Values = [(String, String)];

pub(crate) fn axes(story: &Story, values: &Values) -> Result<Vec<Axis>, String> {
    let probe = Store::detached(values.to_vec());
    let scope = Scope::new();
    scope.run(|| untrack(|| drop((story.build)(probe.controls(&story.slug)))));
    scope.dispose();
    let declared = probe.declared.with(Clone::clone);
    let mut axes = Vec::new();
    for wanted in &story.states {
        let found = declared
            .iter()
            .find(|control| slug(&control.name) == *wanted);
        let values = match found.map(|control| &control.kind) {
            Some(ControlKind::Bool { .. }) => vec!["false".to_owned(), "true".to_owned()],
            Some(ControlKind::Choice { options, .. }) => options.clone(),
            Some(ControlKind::Number { default, min, max }) => {
                let mut points = vec![*min, *default, *max];
                points.dedup();
                points.into_iter().map(|point| point.to_string()).collect()
            }
            _ => {
                let known: Vec<&str> = declared
                    .iter()
                    .filter(|control| {
                        matches!(
                            control.kind,
                            ControlKind::Bool { .. } | ControlKind::Choice { .. }
                        )
                    })
                    .map(|control| control.name.as_str())
                    .collect();
                let those = if known.is_empty() {
                    "it has none".to_owned()
                } else {
                    format!("those are: {}", known.join(", "))
                };
                return Err(format!(
                    "the state `{wanted}` is not a bool, number or choice control of this story; {those}"
                ));
            }
        };
        let name = found.map_or_else(|| wanted.clone(), |control| control.name.clone());
        axes.push(Axis {
            name,
            control: wanted.clone(),
            values,
        });
    }
    let count: usize = axes.iter().map(|axis| axis.values.len()).product();
    if count > MOST_STATES {
        return Err(format!(
            "the states make {count} combinations, more than {MOST_STATES}; name fewer controls"
        ));
    }
    Ok(axes)
}

fn combinations(axes: &[Axis]) -> Vec<Vec<(usize, String)>> {
    let mut all = vec![Vec::new()];
    for (index, axis) in axes.iter().enumerate() {
        all = all
            .into_iter()
            .flat_map(|done: Vec<(usize, String)>| {
                axis.values.iter().map(move |value| {
                    let mut next = done.clone();
                    next.push((index, value.clone()));
                    next
                })
            })
            .collect();
    }
    all
}

pub(crate) fn grid(story: &Story, values: &Values, events: Signal<Vec<String>>) -> AnyView {
    let axes = match axes(story, values) {
        Ok(axes) => axes,
        Err(problem) => {
            return text(problem)
                .small()
                .secondary()
                .p(Space::X4)
                .test_id("wb-states-problem")
                .into_any();
        }
    };
    let shown = |chosen: &[(usize, String)]| {
        let parts = chosen.iter().map(|(axis, value)| match value.as_str() {
            "true" => axes[*axis].name.clone(),
            "false" => format!("not {}", axes[*axis].name),
            _ if axes[*axis]
                .values
                .iter()
                .all(|value| value.parse::<f32>().is_ok()) =>
            {
                format!("{} {value}", axes[*axis].name)
            }
            _ => value.clone(),
        });
        parts.collect::<Vec<_>>().join(" · ")
    };
    let all = combinations(&axes);
    let (mut across, mut trailing) = (1, 0);
    for axis in axes.iter().rev() {
        if trailing > 0 && across * axis.values.len() > MOST_ACROSS {
            break;
        }
        across *= axis.values.len();
        trailing += 1;
    }
    let rows = all.chunks(across).enumerate().map(|(row, chosen)| {
        let cells = chosen.iter().enumerate().map(|(column, chosen)| {
            let index = row * across + column;
            let mut overrides: Vec<(String, String)> = values
                .iter()
                .filter(|(control, _)| axes.iter().all(|axis| axis.control != *control))
                .cloned()
                .collect();
            overrides.extend(
                chosen
                    .iter()
                    .map(|(axis, value)| (axes[*axis].control.clone(), value.clone())),
            );
            let caption = shown(&chosen[chosen.len() - trailing..]);
            let cell = Store::detached(overrides).reporting_to(events);
            let built = untrack(|| run_once(|| (story.build)(cell.controls(&story.slug))));
            view! {
                <div flex col items_start gap=Space::X2 test_id={format!("wb-state-{index}")}>
                    <text caption muted>{caption}</text>
                    {built}
                </div>
            }
        });
        let heading = shown(&chosen[0][..chosen[0].len() - trailing]);
        let heading =
            (!heading.is_empty()).then(|| view! { <text small secondary>{heading}</text> });
        view! {
            <div flex col gap=Space::X3 pb=Space::X4 border_b=1.0 border_color=Role::BorderSubtle>
                {heading}
                <div flex flex_wrap items_start gap=Space::X6>{..cells}</div>
            </div>
        }
    });
    let grid = view! {
        <div flex col gap=Space::X4 p=Space::X4 test_id="wb-states">{..rows}</div>
    };
    view! { <scroll_view size_full><scroll>{grid}</scroll></scroll_view> }.into_any()
}
