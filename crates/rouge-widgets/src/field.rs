use crate::tokens::Space;
use crate::typography::UiStyles;
use crate::util::{FieldLabel, Invalid, TestId};
use rouge_core::view;
use rouge_core::{
    AnyView, BuildCx, Ink, Prop, StyleDelta, Styled, View, component, div, show, text,
};
use rouge_reactive::memo;

#[component]
pub struct Field {
    label: String,
    children: AnyView,
    hint: Option<String>,
    #[prop(default)]
    error: Prop<Option<String>>,
    style: StyleDelta,
}

impl View for Field {
    fn build(self, cx: &mut BuildCx<'_>) {
        let error = self.error.memo();
        let invalid = memo({
            let error = error.clone();
            move || error.get().is_some()
        });
        let noted = self.hint.is_some();
        let hint = self.hint.unwrap_or_default();
        let note_id = self.style.test_id.part("note");
        let note = view! {
            <show when={move || noted || invalid.get()}>
                {
                    let (error, hint) = (error.clone(), hint.clone());
                    let note = view! {
                        <text small
                             color={move || {
                                 if invalid.get() {
                                     Ink::Destructive
                                 } else {
                                     Ink::Muted
                                 }
                             }}>
                            {move || error.get().unwrap_or_else(|| hint.clone())}
                        </text>
                    };
                    view! { <div test_id?=note_id.clone()>{note}</div> }
                }
            </show>
        };
        let root = view! {
            <div flex col gap=Space::X1>
                <text label color=Ink::Text>{self.label.clone()}</text>
                <div provide=Invalid(invalid) provide=FieldLabel(self.label)>{self.children}</div>
                {note}
            </div>
        };
        self.style.apply(root).build(cx);
    }
}
