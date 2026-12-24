use crate::components::{Button, IconButton, button, icon_button};
use crate::dock::{BAR_INSET, Dock, Tier};
use crate::icon::IconName;
use crate::material::{Material, MaterialExt};
use crate::tokens::{CONTROL_HEIGHT_LARGE, Radius, Space};
use crate::util::TestId;
use rouge_core::{
    AnyView, Apply, BuildCx, PointerEvent, StyleDelta, Styled, View, auto, component, div,
    keyboard_inset, overlay, show, view,
};
use rouge_reactive::Callback;
use rouge_theme::ButtonVariant;
use std::rc::Rc;

#[component]
pub struct KeyboardBar {
    #[prop(default)]
    on_previous: Callback,
    #[prop(default)]
    on_next: Callback,
    #[prop(default)]
    on_done: Callback,
    #[prop(default = "Done".to_owned())]
    done_label: String,
    trailing: Option<Rc<dyn Fn() -> AnyView>>,
    style: StyleDelta,
}

impl View for KeyboardBar {
    fn build(self, cx: &mut BuildCx<'_>) {
        let (dock, keyboard) = (Dock::current(), keyboard_inset());
        let KeyboardBar {
            on_previous,
            on_next,
            on_done,
            done_label,
            trailing,
            style,
        } = self;
        let id = style.test_id.clone();
        let bar = move || {
            dock.hold(Tier::Keyboard, move || {
                keyboard.get() + Space::X2.px() + CONTROL_HEIGHT_LARGE + Space::X2.px()
            });
            let step = |icon, label: &str, part: &str, action: Callback| {
                action.is_set().then(|| {
                    icon_button(icon, label.to_owned())
                        .on_click(action)
                        .when_some(id.part(part), IconButton::test_id)
                })
            };
            let finish = button(done_label.clone())
                .variant(ButtonVariant::Ghost)
                .on_click(on_done)
                .when_some(id.part("done"), Button::test_id);
            let bar = view! {
                <div absolute left=BAR_INSET right=BAR_INSET
                     bottom={move || keyboard.get() + Space::X2.px()} flex items_center gap=Space::X1 p=Space::X1
                     material=Material::Mist rounded=Radius::Panel on_pointer_down=PointerEvent::stop_propagation>
                    {step(IconName::ChevronUp, "Previous field", "previous", on_previous)}
                    {step(IconName::ChevronDown, "Next field", "next", on_next)}
                    <div flex flex_none items_center gap=Space::X1 ml=auto()>
                        {trailing.as_ref().map(|trailing| trailing())}
                        {finish}
                    </div>
                </div>
            };
            style.clone().apply(bar)
        };
        overlay(move || show(move || keyboard.get() > 0.0, bar)).build(cx);
    }
}
