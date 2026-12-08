use crate::components::{Button, RowAction, button};
use crate::dock::{BAR_INSET, Dock, Tier};
use crate::icon::Icon;
use crate::material::{Material, MaterialExt};
use crate::tokens::{BAR_HEIGHT, CONTROL_HEIGHT_LARGE, PRESS_SCALE, Pace, Radius, Space};
use crate::typography::UiStyles;
use crate::util::{chrome, focus_ring, slotted};
use rouge_core::{
    AnyView, Apply, BuildCx, Color, Container, DelegateStyle, Div, Role, StyleDelta, Styled, View,
    anchor, component, div, dynamic, keyboard_inset, safe_area, text, view,
};
use rouge_theme::ButtonVariant;
use std::rc::Rc;

pub struct ActionBar {
    actions: Vec<RowAction>,
    children: Vec<AnyView>,
    test_id: Option<String>,
    style: StyleDelta,
}

#[component]
pub fn action_bar() -> ActionBar {
    ActionBar {
        actions: Vec::new(),
        children: Vec::new(),
        test_id: None,
        style: StyleDelta::default(),
    }
}

impl ActionBar {
    pub fn action(mut self, action: RowAction) -> Self {
        self.actions.push(action);
        self
    }
}

chrome!(ActionBar);
slotted!(ActionBar);

fn labelled(action: RowAction) -> AnyView {
    let variant = if action.destructive {
        ButtonVariant::Destructive
    } else {
        ButtonVariant::Ghost
    };
    button(action.label)
        .variant(variant)
        .on_click(action.on_select)
        .when_some(action.icon, Button::icon)
        .when_some(action.test_id, Button::test_id)
        .into_any()
}

fn cell(action: RowAction) -> Div {
    let ink = if action.destructive {
        Role::Destructive
    } else {
        Role::TextSecondary
    };
    let on_select = action.on_select;
    let cell = view! {
        <div test_id?=action.test_id flex col flex_1 min_w=0.0 items_center justify_center h=CONTROL_HEIGHT_LARGE
             rounded=Radius::Control border=1.0 border_color=Color::TRANSPARENT>
            {action.icon.map(|icon| Icon::new(icon, ink))}
            <text caption no_wrap color=ink>{action.label}</text>
        </div>
    };
    focus_ring(cell)
        .active(|style| style.scale(PRESS_SCALE))
        .transition(Pace::Press)
        .on_activate(move || on_select.call())
}

struct BarSpec {
    actions: Vec<RowAction>,
    test_id: Option<String>,
    style: StyleDelta,
}

impl BarSpec {
    fn docked(&self, children: Vec<AnyView>) -> Div {
        let (dock, keyboard, safe) = (Dock::current(), keyboard_inset(), safe_area());
        let covers = !self.actions.is_empty();
        if covers {
            dock.cover();
        }
        let size = anchor();
        let bottom = move || {
            let keyboard = keyboard.get();
            let floor = if keyboard > 0.0 {
                keyboard
            } else {
                safe.get().bottom
            };
            dock.below(Tier::Actions).max(floor) + BAR_INSET
        };
        dock.hold(Tier::Actions, move || {
            let height = size.size().height;
            if height > 0.0 { bottom() + height } else { 0.0 }
        });
        let spacing = if covers { Space::X1 } else { Space::X2 };
        let cells = self.actions.iter().cloned().map(cell);
        let shared = children
            .into_iter()
            .map(|child| view! { <div flex col flex_1 min_w=0.0>{child}</div> });
        view! {
            <div test_id?={self.test_id.clone()} absolute left=BAR_INSET right=BAR_INSET bottom=bottom flex items_center
                 gap=spacing p=spacing material=Material::Glass anchor=size>
                {..cells}
                {..shared}
            </div>
        }
    }

    fn inline(&self, children: Vec<AnyView>) -> Div {
        let actions = self.actions.iter().cloned().map(labelled);
        let root = view! {
            <div test_id?={self.test_id.clone()} flex items_center justify_end gap=Space::X2 min_h=BAR_HEIGHT px=Space::X3
                 bg=Role::Chrome>
                {..actions}
                {children}
            </div>
        };
        self.style.clone().apply(root)
    }
}

impl View for ActionBar {
    fn build(self, cx: &mut BuildCx<'_>) {
        let compact = Container::overlay_host().is_compact();
        let spec = BarSpec {
            actions: self.actions,
            test_id: self.test_id,
            style: self.style,
        };
        if self.children.is_empty() {
            let bar = Rc::new(spec);
            dynamic(move || {
                if compact.get() {
                    bar.docked(Vec::new())
                } else {
                    bar.inline(Vec::new())
                }
            })
            .build(cx);
            return;
        }
        if compact.get_untracked() {
            spec.docked(self.children).build(cx);
        } else {
            spec.inline(self.children).build(cx);
        }
    }
}
