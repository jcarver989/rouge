use crate::tokens::{CONTROL_HEIGHT_LARGE, GROUP_HEIGHT, HAIRLINE, Space};
use crate::util::{entry, entry_frame};
use rouge_core::Ink;
use rouge_core::{
    Apply, BuildCx, Editable, InputHints, StyleDelta, Styled, View, component, div, focus_handle,
    view,
};
use rouge_reactive::{Callback, Signal};
use std::ops::Range;

#[component]
pub struct TextInput {
    value: Signal<String>,
    placeholder: Option<String>,
    selection: Option<Signal<Range<usize>>>,
    min_rows: Option<usize>,
    max_rows: Option<usize>,
    #[prop(flag)]
    multiline: bool,
    #[prop(flag)]
    submit_on_enter: bool,
    #[prop(flag)]
    autofocus: bool,
    #[prop(default)]
    input_hints: InputHints,
    #[prop(default)]
    on_submit: Callback<(String,)>,
    style: StyleDelta,
}

impl View for TextInput {
    fn build(self, cx: &mut BuildCx<'_>) {
        let focus = focus_handle();
        let TextInput {
            value,
            placeholder,
            selection,
            min_rows,
            max_rows,
            multiline,
            submit_on_enter,
            autofocus,
            input_hints,
            on_submit,
            mut style,
        } = self;
        let field = entry(
            value,
            focus,
            style.access_label.take(),
            placeholder.as_deref(),
        )
        .submit_on_enter(submit_on_enter)
        .input_hints(input_hints)
        .on_submit(move |text| on_submit.call(text.to_owned()))
        .when(multiline, Editable::multiline)
        .when(autofocus, Editable::autofocus)
        .when_some(placeholder, |field, hint| {
            field.placeholder(hint, Ink::Muted)
        })
        .when_some(selection, Editable::selection)
        .when_some(min_rows, Editable::min_rows)
        .when_some(max_rows, Editable::max_rows);
        let fixed = min_rows.is_some() || max_rows.is_some();
        let root = view! {
            <div flex px=Space::X2 py={Space::X1.px() - HAIRLINE}
                 when:items_start=multiline when:items_center={!multiline}
                 when:min_h=(multiline && !fixed, 72.0) when:min_h=(!multiline, GROUP_HEIGHT)>
                {div().flex_1().min_w(0.0).overflow_hidden().child(field)}
            </div>
        }
        .touch(move |style| {
            let style = style.px(Space::X3);
            if multiline {
                style
            } else {
                style.min_h(CONTROL_HEIGHT_LARGE)
            }
        });
        style.apply(entry_frame(root, focus, value)).build(cx);
    }
}
