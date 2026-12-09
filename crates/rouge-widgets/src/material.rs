use crate::UiStyle;
use crate::elevation::{Elevation, ElevationExt};
use crate::tokens::Radius;
use crate::util::SCRIM_BLUR;
use rouge_core::{Color, Div, Glass, Palette, Role, Styled, Theme};

const SEA_GLASS_ALPHA: f32 = 0.62;
const MIST_ALPHA: f32 = 0.35;
const DEW_ALPHA: f32 = 0.07;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Material {
    Shore,
    Foam,
    #[default]
    SeaGlass,
    Mist,
    Dew,
    Deep,
    Pigment,
    Bare,
}

impl Material {
    pub const ALL: [Material; 8] = [
        Material::Shore,
        Material::Foam,
        Material::SeaGlass,
        Material::Mist,
        Material::Dew,
        Material::Deep,
        Material::Pigment,
        Material::Bare,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Materials {
    #[default]
    Water,
    Solid,
}

pub trait MaterialExt {
    #[must_use]
    fn floating_panel(self, emphasized: impl Fn() -> bool + 'static) -> Self;

    #[must_use]
    fn material(self, material: Material) -> Self;

    #[must_use]
    fn focusable_glass(self, focused: impl Fn() -> bool + 'static) -> Self;
}

impl MaterialExt for Div {
    fn material(self, material: Material) -> Self {
        UiStyle::current().materials.apply(self, material, || false)
    }

    fn floating_panel(self, emphasized: impl Fn() -> bool + 'static) -> Self {
        UiStyle::current()
            .materials
            .apply(self, Material::SeaGlass, emphasized)
    }

    fn focusable_glass(self, focused: impl Fn() -> bool + 'static) -> Self {
        Materials::Water.apply(self, Material::SeaGlass, focused)
    }
}

impl Materials {
    fn apply(self, div: Div, material: Material, emphasized: impl Fn() -> bool + 'static) -> Div {
        let water = match material {
            Material::Shore => return div.bg(Role::Canvas),
            Material::Foam => {
                return div
                    .bg(Role::Elevated)
                    .rounded(Radius::Panel)
                    .elevation(Elevation::Rest);
            }
            Material::Pigment => return div.bg(Role::Accent).text_color(Role::AccentForeground),
            Material::Bare => return div,
            Material::SeaGlass => SEA_GLASS,
            Material::Mist => MIST,
            Material::Dew => DEW,
            Material::Deep => DEEP,
        };
        let div = match water.radius {
            Some(radius) => div.rounded(radius),
            None => div,
        };
        match self {
            Self::Solid => {
                let div = div.bg(water.solid);
                match water.lift {
                    Some(lift) => div.border(1.0).elevation(lift).border_color(move || {
                        if emphasized() {
                            Role::AccentInk
                        } else {
                            Role::Border
                        }
                    }),
                    None if material == Material::Deep => div,
                    None => div.border(1.0).border_color(Role::BorderSubtle),
                }
            }
            Self::Water => {
                let theme = Theme::current();
                div.backdrop(move || {
                    let (rest, lit) = water.highlight;
                    water
                        .glass
                        .tint(theme.with(water.tint))
                        .highlight(if emphasized() { lit } else { rest })
                })
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Water {
    radius: Option<Radius>,
    glass: Glass,
    tint: fn(&Palette) -> Color,
    highlight: (f32, f32),
    solid: Role,
    lift: Option<Elevation>,
}

const FROSTED: Glass = Glass::frosted(22.0).edge_width(1.5).rim_light(0.0, 0.0);

const SEA_GLASS: Water = Water {
    radius: Some(Radius::Panel),
    glass: FROSTED.saturation(1.6).shadow(0.2),
    tint: |palette| palette.glass.with_alpha(SEA_GLASS_ALPHA),
    highlight: (0.17, 0.28),
    solid: Role::Elevated,
    lift: Some(Elevation::Floating),
};

const MIST: Water = Water {
    radius: Some(Radius::Control),
    glass: FROSTED.blur(14.0).saturation(1.35),
    tint: |palette| palette.glass.with_alpha(MIST_ALPHA),
    highlight: (0.17, 0.28),
    solid: Role::Chrome,
    lift: None,
};

const DEW: Water = Water {
    radius: Some(Radius::Panel),
    glass: Glass::new()
        .blur(0.0)
        .refraction(0.55)
        .dispersion(0.06)
        .saturation(1.15)
        .shadow(0.12)
        .rim_light(0.0, 0.0),
    tint: |palette| palette.glass.with_alpha(DEW_ALPHA),
    highlight: (0.3, 0.4),
    solid: Role::Elevated,
    lift: Some(Elevation::Raised),
};

const DEEP: Water = Water {
    radius: None,
    glass: Glass::frosted(SCRIM_BLUR).saturation(0.7),
    tint: |palette| palette.scrim,
    highlight: (0.0, 0.0),
    solid: Role::Scrim,
    lift: None,
};
