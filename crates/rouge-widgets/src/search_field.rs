use crate::components::{Button, ControlSize, IconButton, button, icon_button, scope_bar};
use crate::icon::{Icon, IconName};
use crate::popover::POPPED;
use crate::tokens::{CONTROL_HEIGHT_LARGE, GROUP_HEIGHT, Pace, Space};
use crate::util::{TestId, entry, entry_frame, is_touch};
use rouge_core::{
    Apply, BuildCx, Editable, Ink, KeyEvent, StyleDelta, Styled, View, component, div,
    focus_handle, show, view,
};
use rouge_reactive::{Callback, Signal, memo};
use rouge_theme::ButtonVariant;
use std::rc::Rc;

#[component]
pub struct SearchField {
    value: Signal<String>,
    placeholder: Option<String>,
    #[prop(manual)]
    scopes: Option<(Signal<usize>, Rc<[String]>)>,
    #[prop(default)]
    on_submit: Callback<(String,)>,
    on_key_down: Option<Rc<dyn Fn(&KeyEvent)>>,
    #[prop(flag)]
    autofocus: bool,
    style: StyleDelta,
}

impl SearchField {
    pub fn scopes<T: Into<String>>(
        mut self,
        selected: Signal<usize>,
        labels: impl IntoIterator<Item = T>,
    ) -> Self {
        self.scopes = Some((selected, labels.into_iter().map(Into::into).collect()));
        self
    }
}

impl View for SearchField {
    fn build(mut self, cx: &mut BuildCx<'_>) {
        let (value, focus, id, touch) = (
            self.value,
            focus_handle(),
            self.style.test_id.clone(),
            is_touch(),
        );
        let on_submit = self.on_submit;
        let filled = memo(move || value.with(|value| !value.is_empty()));
        let active = memo(move || focus.is_focused() || filled.get());
        let fallback = self.placeholder.as_deref().or(Some("Search"));
        let field = entry(value, focus, self.style.access_label.take(), fallback)
            .on_submit(move |text| on_submit.call(text.to_owned()))
            .when_some(self.on_key_down, |field, keys| {
                field.on_key_down(move |event| keys(event))
            })
            .when_some(self.placeholder, |field, hint| {
                field.placeholder(hint, Ink::Muted)
            })
            .when(self.autofocus, Editable::autofocus)
            .when_some(id.part("input"), Editable::test_id);
        let clear = show(move || filled.get(), {
            let id = id.part("clear");
            move || {
                icon_button(IconName::X, "Clear".to_owned())
                    .control_size(ControlSize::Small)
                    .on_click(move || {
                        value.set(String::new());
                        focus.focus();
                    })
                    .when_some(id.clone(), IconButton::test_id)
            }
        });
        let frame = view! {
            <div test_id?=id.part("frame") flex flex_1 min_w=0.0 items_center gap=Space::X2 h=GROUP_HEIGHT pl=Space::X3
                 pr=Space::X2>
                {Icon::new(IconName::Search, Ink::Muted)}
                <div flex_1 min_w=0.0>{field}</div>
                {clear}
            </div>
        }
        .touch(|style| style.h(CONTROL_HEIGHT_LARGE));
        let cancel = touch.then(|| {
            let id = id.part("cancel");
            let cancel = move || {
                button("Cancel")
                    .variant(ButtonVariant::Ghost)
                    .on_click(move || {
                        value.set(String::new());
                        focus.blur();
                    })
                    .when_some(id.clone(), Button::test_id)
            };
            view! { <show when={move || active.get()} children=cancel enter=(POPPED, Pace::Enter)/> }
        });
        let scopes = self.scopes.map(|(selected, labels)| {
            let id = id.part("scopes");
            show(
                move || active.get(),
                move || scope_bar(selected, &labels, id.clone()),
            )
        });
        let root = view! {
            <div flex col gap=Space::X2>
                <div flex items_center gap=Space::X1>
                    {entry_frame(frame, focus, value)}
                    {cancel}
                </div>
                {scopes}
            </div>
        };
        self.style.apply(root).build(cx);
    }
}
