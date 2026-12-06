use rouge::core::access::Role as AccessRole;
use rouge::core::{
    Canvas, Color, Div, Mask, Path, Point, Role, Styled, Theme, View, canvas, div, dynamic,
    focus_handle, text, view,
};
use rouge::reactive::Signal;
use rouge::widgets::tokens::{MENU_WIDTH, Radius, Space};
use rouge::widgets::{
    FontRole, Material, MaterialExt, Materials, Slotted, UiStyle, UiStyles, list_row,
};
use rouge_stories::{Controls, Stories};

const SCENE: (f32, f32) = (288.0, 176.0);
const FIELD: f32 = 344.0;
const DARK_STRIPE: u32 = 0x1d_21_61;
const LIGHT_STRIPE: u32 = 0xd5_e8_de;
const SUN: u32 = 0xf0_b9_3a;
const MATERIALS: [Material; 7] = [
    Material::Glass,
    Material::GlassControl,
    Material::Lens,
    Material::Clear,
    Material::Surface,
    Material::Pigment,
    Material::Bare,
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Materials/Playground", playground)
        .states(["material", "materials"])
        .story("Foundations/Materials/Panels", panels)
}

fn playground(controls: Controls) -> impl View {
    let material = controls.choice("material", MATERIALS, Material::Glass);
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
            face.rounded(Radius::Floating)
        } else {
            face.text_color(Role::Text)
        }
    });
    view! {
        <div relative flex items_center justify_center w=FIELD h=FIELD overflow_hidden rounded=Radius::Floating>
            {backdrop()}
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
                    {backdrop()}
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
        Material::Glass => "Menus, popovers, sheets",
        Material::GlassControl => "Glass at control radius",
        Material::Lens => "Bends and splits its edge",
        Material::Clear => "No tint, no blur",
        Material::Surface => "Opaque, in the page",
        Material::Pigment => "The accent, flat",
        Material::Bare => "Nothing at all",
    }
}

fn backdrop() -> Canvas {
    let theme = Theme::current();
    canvas(move |painter| {
        let size = painter.size();
        let whole = Path::builder()
            .move_to(0.0, 0.0)
            .line_to(size.width, 0.0)
            .line_to(size.width, size.height)
            .line_to(0.0, size.height)
            .close()
            .build();
        painter.fill(&whole, Color::rgb(LIGHT_STRIPE));
        let short = size.width.min(size.height);
        let band = (short / 6.0).clamp(Space::X4.px(), Space::X12.px());
        let lean = size.height * 0.45;
        let mut x = -lean;
        while x < size.width {
            let stripe = Path::builder()
                .move_to(x + lean, 0.0)
                .line_to(x + lean + band / 2.0, 0.0)
                .line_to(x + band / 2.0, size.height)
                .line_to(x, size.height)
                .close()
                .build();
            painter.fill(&stripe, Color::rgb(DARK_STRIPE));
            x += band;
        }
        let disc = |x: f32, y: f32, radius: f32| {
            Path::builder()
                .circle(Point::new(size.width * x, size.height * y), radius)
                .build()
        };
        painter.fill(&disc(0.16, 0.3, short * 0.32), theme.get().accent);
        painter.fill(&disc(0.86, 0.8, short * 0.42), Color::rgb(SUN));
    })
    .element(|div| {
        div.absolute()
            .inset(0.0)
            .rounded(Radius::Floating)
            .mask(Mask::shape())
    })
}
