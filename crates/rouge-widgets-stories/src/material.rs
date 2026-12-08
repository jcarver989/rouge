use crate::fixtures::scenery;
use rouge::core::access::Role as AccessRole;
use rouge::core::{Div, Role, Styled, View, div, dynamic, focus_handle, text, view};
use rouge::reactive::Signal;
use rouge::widgets::tokens::{MENU_WIDTH, Radius, Space};
use rouge::widgets::{
    FontRole, Material, MaterialExt, Materials, Slotted, UiStyle, UiStyles, list_row,
};
use rouge_stories::{Controls, Stories};

const SCENE: (f32, f32) = (288.0, 176.0);
const FIELD: f32 = 344.0;
pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Materials/Playground", playground)
        .states(["material", "materials"])
        .story("Foundations/Materials/Panels", panels)
}

fn playground(controls: Controls) -> impl View {
    let material = controls.choice("material", Material::ALL, Material::SeaGlass);
    let materials = controls.choice(
        "materials",
        [Materials::Glass, Materials::Solid],
        Materials::Glass,
    );
    let slab = dynamic(move || {
        UiStyle {
            materials: materials.get(),
            ..UiStyle::current()
        }
        .provide();
        let material = material.get();
        let face = view! {
            <div flex col justify_end gap=Space::X1 p=Space::X4 w=MENU_WIDTH h={Space::X24.px() + Space::X16.px()}
                 material=material test_id="slab">
                <text title>{format!("Material::{material:?}")}</text>
                <text small>{detail(material)}</text>
            </div>
        };
        if material == Material::Pigment {
            face.rounded(Radius::Panel)
        } else {
            face.text_color(Role::Text)
        }
    });
    view! {
        <div relative flex items_center justify_center w=FIELD h=FIELD overflow_hidden rounded=Radius::Panel>
            {scenery()}
            {slab}
        </div>
    }
}

fn panels(controls: Controls) -> impl View {
    let emphasized = controls.bool("emphasized", false);
    let materials = controls.choice(
        "materials",
        [Materials::Glass, Materials::Solid],
        Materials::Glass,
    );
    dynamic(move || {
        UiStyle {
            materials: materials.get(),
            ..UiStyle::current()
        }
        .provide();
        panel_scenes(emphasized)
    })
}

fn panel_scenes(emphasized: Signal<bool>) -> impl View {
    let rows = ["Reply", "Forward", "Archive"].map(|label| {
        view! { <list_row><text body primary>{label}</text></list_row> }
    });
    let floating = div()
        .flex()
        .col()
        .w(MENU_WIDTH - Space::X8.px())
        .p(Space::X2)
        .floating_panel(move || emphasized.get())
        .test_id("floating")
        .children(rows);
    let focus = focus_handle();
    let state = move || {
        if focus.is_focused() {
            "Focused: the top edge brightens"
        } else {
            "Click to focus"
        }
    };
    let glass = div()
        .flex()
        .col()
        .gap(Space::X1)
        .w(MENU_WIDTH - Space::X8.px())
        .p(Space::X3)
        .focusable()
        .track_focus(focus)
        .role(AccessRole::Button)
        .access_label("Focusable glass")
        .test_id("glass")
        .focusable_glass(move || focus.is_focused())
        .child(text("Glass").label().primary())
        .child(text(state).caption().secondary().test_id("glass-state"));
    let scene = |name: &'static str, panel: Div| {
        view! {
            <div flex col gap=Space::X2>
                <text label secondary font=FontRole::Code>{name}</text>
                <div relative flex items_center justify_center w=SCENE.0 h=SCENE.1>
                    {scenery()}
                    {panel}
                </div>
            </div>
        }
    };
    view! {
        <div flex flex_wrap justify_center gap=Space::X6 p=Space::X4>
            {scene("floating_panel", floating)}
            {scene("focusable_glass", glass)}
        </div>
    }
}

fn detail(material: Material) -> &'static str {
    match material {
        Material::Shore => "The page. Matte, opaque, never moves",
        Material::Foam => "Cards and dialogs, one step brighter",
        Material::SeaGlass => "Menus, popovers, toasts, the composer",
        Material::Mist => "Bars and controls content passes under",
        Material::Dew => "Clear water that bends what is behind it",
        Material::Deep => "The scrim. Blurs and drains colour",
        Material::Pigment => "The accent, flat",
        Material::Bare => "Nothing at all",
    }
}
