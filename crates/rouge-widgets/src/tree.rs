use crate::util::{Slotted, TestId};
use crate::{
    components::{activate, chevron, list_row},
    icon::{Icon, IconName},
    tokens::{ICON_SIZE, ROW_HEIGHT, ROW_INSET, TREE_INDENT},
    typography::UiStyles,
};
use rouge_core::access::Role as AccessRole;
use rouge_core::{
    AnyView, Apply, BuildCx, Div, FocusPolicy, Ink, Prop, StyleDelta, Styled, View, component, div,
    text, view,
};
use rouge_reactive::Callback;
use rouge_theme::SelectionState;

#[allow(clippy::cast_precision_loss)]
pub(crate) fn indent(depth: usize) -> f32 {
    depth as f32 * TREE_INDENT
}

#[component]
pub fn tree_branch(depth: usize) -> Div {
    let chevron = ROW_INSET + ICON_SIZE / 2.0;
    view! { <div flex col ml={indent(depth) + chevron} pl={TREE_INDENT + ICON_SIZE / 2.0} divider_l/> }
}

#[component]
pub struct TreeRow {
    label: String,
    #[prop(default)]
    depth: usize,
    expanded: Option<Prop<bool>>,
    icon: Option<IconName>,
    #[prop(default = Prop::Static(Ink::Muted))]
    icon_color: Prop<Ink>,
    #[prop(default = Prop::Static(Ink::Text))]
    label_color: Prop<Ink>,
    leading: Option<AnyView>,
    #[prop(manual)]
    children: Vec<AnyView>,
    #[prop(default = Prop::Static(SelectionState::None))]
    selection: Prop<SelectionState>,
    #[prop(default)]
    on_click: Callback,
    #[prop(default)]
    on_toggle: Callback,
    style: StyleDelta,
}

impl Slotted for TreeRow {
    fn slots(&mut self) -> &mut Vec<AnyView> {
        &mut self.children
    }
}

impl View for TreeRow {
    fn build(self, cx: &mut BuildCx<'_>) {
        let TreeRow {
            label,
            depth,
            expanded,
            icon,
            icon_color,
            label_color,
            leading,
            children,
            selection,
            on_click,
            on_toggle,
            style,
        } = self;
        let selection = selection.memo();
        let slot = || {
            div()
                .size(ICON_SIZE)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
        };
        let caret = match expanded {
            Some(expanded) => {
                let toggle = style.test_id.part("toggle");
                let enabled = selection
                    .clone()
                    .map(|state| state != SelectionState::Disabled);
                let caret = slot()
                    .when_some(toggle, Div::test_id)
                    .child(chevron(expanded))
                    .enabled(enabled);
                activate(caret, on_toggle, FocusPolicy::Tab)
                    .role(AccessRole::Button)
                    .access_label("Toggle")
            }
            None => slot(),
        };
        let icon = icon.map(|icon| Icon::new(icon, icon_color));
        let label_id = style.test_id.part("label");
        let row = list_row()
            .role(AccessRole::TreeItem)
            .depth(depth)
            .selection(selection)
            .on_click(on_click)
            .h(ROW_HEIGHT)
            .leading(caret)
            .child(leading)
            .child(icon)
            .child(view! {
                <div test_id?=label_id flex_1 min_w=0.0 overflow_hidden>
                    <text body no_wrap color=label_color>
                        {label}
                    </text>
                </div>
            })
            .children(children);
        style.apply(row).build(cx);
    }
}
