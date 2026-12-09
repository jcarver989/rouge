use crate::fixtures::scenery;
use rouge::core::access::Role as AccessRole;
use rouge::core::{Div, Glass, Role, Styled, Theme, View, div, dynamic, focus_handle, text, view};
use rouge::widgets::tokens::{MENU_WIDTH, Radius, Space};
use rouge::widgets::{
    FontRole, Material, MaterialExt, Materials, Slotted, UiStyle, UiStyles, list_row,
};
use rouge_stories::{Controls, Stories};

const SCENE: (f32, f32) = (288.0, 176.0);
const FIELD: f32 = 344.0;
const SLAB: (f32, f32) = (MENU_WIDTH, Space::X24.px() + Space::X16.px());

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Materials/Playground", playground)
        .states(["material", "materials"])
        .story("Foundations/Materials/Panels", panels)
        .story("Foundations/Materials/Glass lab", lab)
}

fn playground(controls: Controls) -> impl View {
    let material = controls.choice("material", Material::ALL, Material::SeaGlass);
    let slab = with_materials(controls, move || {
        let material = material.get();
        let face = view! {
            <div flex col justify_end gap=Space::X1 p=Space::X4 w=SLAB.0 h=SLAB.1 material=material test_id="slab">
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
    field(slab)
}

fn lab(controls: Controls) -> impl View {
    let theme = Theme::current();
    let blur = controls.number("blur", 10.0, 0.0..=40.0);
    let refraction = controls.number("refraction", 0.0, 0.0..=1.0);
    let dispersion = controls.number("dispersion", 0.0, 0.0..=0.2);
    let tint = controls.number("tint", 0.5, 0.0..=1.0);
    let glass = move || {
        Glass::new()
            .blur(blur.get())
            .refraction(refraction.get())
            .dispersion(dispersion.get())
            .tint(theme.get().elevated.with_alpha(tint.get()))
            .rim_light(0.0, 0.0)
    };
    field(
        view! { <div w=SLAB.0 h=SLAB.1 rounded=Radius::Panel backdrop=glass test_id="glass-slab"/> },
    )
}

fn field(slab: impl View) -> impl View {
    view! {
        <div relative flex items_center justify_center w=FIELD h=FIELD overflow_hidden rounded=Radius::Panel>
            {scenery()}
            {slab}
        </div>
    }
}

fn with_materials<T: View>(controls: Controls, content: impl Fn() -> T + 'static) -> impl View {
    let materials = controls.choice(
        "materials",
        [Materials::Water, Materials::Solid],
        Materials::Water,
    );
    dynamic(move || {
        UiStyle {
            materials: materials.get(),
            ..UiStyle::current()
        }
        .provide();
        content()
    })
}

fn panels(controls: Controls) -> impl View {
    let emphasized = controls.bool("emphasized", false);
    with_materials(controls, move || {
        let rows = ["Reply", "Forward", "Archive"].map(|label| {
            view! { <list_row><text body primary>{label}</text></list_row> }
        });
        let focus = focus_handle();
        let state = move || {
            if focus.is_focused() {
                "Focused: the top edge brightens"
            } else {
                "Click to focus"
            }
        };
        let scene = |name: &'static str, panel: Div| {
            view! {
                <div flex col gap=Space::X2>
                    <text label secondary font=FontRole::Code>{name}</text>
                    <div relative flex items_center justify_center w=SCENE.0 h=SCENE.1>
                        {scenery()}
                        {panel.w(MENU_WIDTH - Space::X8.px())}
                    </div>
                </div>
            }
        };
        view! {
            <div flex flex_wrap justify_center gap=Space::X6 p=Space::X4>
                {scene("floating_panel", view! {
                    <div flex col p=Space::X2 floating_panel={move || emphasized.get()} test_id="floating">{..rows}</div>
                })}
                {scene("focusable_glass", view! {
                    <div flex col gap=Space::X1 p=Space::X3 focusable track_focus=focus role=AccessRole::Button
                         access_label="Focusable glass" test_id="glass" focusable_glass={move || focus.is_focused()}>
                        <text label primary>"Glass"</text>
                        <text caption secondary test_id="glass-state">{state}</text>
                    </div>
                })}
            </div>
        }
    })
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
