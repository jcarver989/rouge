use rouge_core::{BoxShadow, Palette, Styled, Theme};

const DARK_STRENGTH: f32 = 2.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elevation {
    Rest,
    Raised,
    Floating,
    Overlay,
}

impl Elevation {
    pub const ALL: [Elevation; 4] = [
        Elevation::Rest,
        Elevation::Raised,
        Elevation::Floating,
        Elevation::Overlay,
    ];

    pub fn shadows(self, palette: &Palette) -> Vec<BoxShadow> {
        let canvas = palette.canvas;
        let strength = if canvas.r + canvas.g + canvas.b < 1.5 {
            DARK_STRENGTH
        } else {
            1.0
        };
        let cast = |y: f32, blur: f32, spread: f32, alpha: f32| {
            let color = palette.deep.with_alpha((alpha * strength).min(1.0));
            BoxShadow::new(0.0, y, blur, color).spread(spread)
        };
        match self {
            Elevation::Rest => vec![cast(1.0, 2.0, 0.0, 0.09), cast(0.0, 0.0, 0.5, 0.05)],
            Elevation::Raised => vec![cast(3.0, 10.0, -3.0, 0.16), cast(1.0, 2.0, 0.0, 0.09)],
            Elevation::Floating => vec![cast(18.0, 44.0, -14.0, 0.3), cast(5.0, 14.0, -5.0, 0.14)],
            Elevation::Overlay => {
                vec![cast(44.0, 100.0, -28.0, 0.42), cast(14.0, 30.0, -12.0, 0.2)]
            }
        }
    }
}

pub trait ElevationExt {
    #[must_use]
    fn elevation(self, elevation: Elevation) -> Self;
}

impl<T: Styled> ElevationExt for T {
    fn elevation(self, elevation: Elevation) -> Self {
        let theme = Theme::current();
        self.shadows(move || theme.with(|palette| elevation.shadows(palette)))
    }
}
