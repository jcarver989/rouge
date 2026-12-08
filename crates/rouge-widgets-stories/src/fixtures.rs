use rouge::core::{
    Canvas, Color, ImageData, ImageSource, Mask, Path, Point, Styled, Theme, canvas,
};
use rouge::widgets::tokens::{Radius, Space};

const DARK_STRIPE: u32 = 0x1d_21_61;
const LIGHT_STRIPE: u32 = 0xd5_e8_de;
const SUN: u32 = 0xf0_b9_3a;

pub(crate) const PEOPLE: [&str; 8] = [
    "Ines Okafor",
    "Marek Havel",
    "Yuki Tan",
    "Sal Choir",
    "Kofi Lund",
    "Priya Nair",
    "Tomás Reyes",
    "Ada Lindqvist",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Length {
    Short,
    Long,
    Empty,
}

impl Length {
    pub(crate) const ALL: [Length; 3] = [Length::Short, Length::Long, Length::Empty];

    pub(crate) fn of(self, short: &str) -> String {
        match self {
            Length::Short => short.to_owned(),
            Length::Long => {
                format!("{short}, with enough more words that it has to wrap or be cut short")
            }
            Length::Empty => String::new(),
        }
    }
}

pub(crate) fn portrait(seed: usize) -> Option<ImageSource> {
    const SIDE: u32 = 64;
    const SKIES: [([f32; 3], [f32; 3]); 4] = [
        ([0.98, 0.78, 0.56], [0.86, 0.42, 0.42]),
        ([0.62, 0.80, 0.96], [0.36, 0.46, 0.84]),
        ([0.70, 0.90, 0.74], [0.24, 0.58, 0.52]),
        ([0.94, 0.74, 0.90], [0.56, 0.38, 0.78]),
    ];
    const SKIN: [[f32; 3]; 4] = [
        [0.55, 0.36, 0.26],
        [0.96, 0.80, 0.68],
        [0.78, 0.58, 0.42],
        [0.88, 0.68, 0.56],
    ];
    let (top, bottom) = SKIES[seed % SKIES.len()];
    let skin = SKIN[seed % SKIN.len()];
    let shirt = [bottom[0] * 0.5, bottom[1] * 0.5, bottom[2] * 0.6];
    let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (u, v) = (x as f32 / SIDE as f32, y as f32 / SIDE as f32);
            let head = (u - 0.5).powi(2) + (v - 0.42).powi(2) < 0.19f32.powi(2);
            let body = ((u - 0.5) / 0.4).powi(2) + ((v - 1.02) / 0.34).powi(2) < 1.0;
            let color = if head {
                skin
            } else if body {
                shirt
            } else {
                let t = f32::midpoint(u, v);
                [0, 1, 2].map(|i| top[i] + (bottom[i] - top[i]) * t)
            };
            pixels.extend(color.map(|channel| (channel * 255.0) as u8));
            pixels.push(255);
        }
    }
    ImageData::rgba8(SIDE, SIDE, pixels)
        .ok()
        .map(ImageSource::Data)
}

pub(crate) fn landscape(seed: usize) -> Option<ImageSource> {
    const WIDTH: u32 = 384;
    const HEIGHT: u32 = 256;
    const SKIES: [([f32; 3], [f32; 3], [f32; 3]); 4] = [
        ([0.98, 0.72, 0.52], [0.62, 0.36, 0.56], [0.22, 0.20, 0.36]),
        ([0.58, 0.80, 0.96], [0.86, 0.92, 0.96], [0.26, 0.48, 0.36]),
        ([0.16, 0.20, 0.40], [0.52, 0.42, 0.66], [0.10, 0.12, 0.22]),
        ([0.96, 0.86, 0.60], [0.98, 0.62, 0.40], [0.42, 0.30, 0.24]),
    ];
    let (top, horizon, land) = SKIES[seed % SKIES.len()];
    let phase = seed as f32 * 1.7;
    let mut pixels = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let (u, v) = (x as f32 / WIDTH as f32, y as f32 / HEIGHT as f32);
            let far = 0.58 + 0.06 * (u * 7.0 + phase).sin();
            let near = 0.72 + 0.08 * (u * 4.0 + phase * 2.0).cos();
            let sun =
                (u - 0.7).powi(2) + ((v - 0.36) * HEIGHT as f32 / WIDTH as f32).powi(2) < 0.004;
            let color = if v > near {
                land
            } else if v > far {
                [0, 1, 2].map(|i| land[i] * 0.6 + horizon[i] * 0.4)
            } else if sun {
                [1.0, 0.96, 0.84]
            } else {
                let t = v / far;
                [0, 1, 2].map(|i| top[i] + (horizon[i] - top[i]) * t)
            };
            pixels.extend(color.map(|channel| (channel * 255.0) as u8));
            pixels.push(255);
        }
    }
    ImageData::rgba8(WIDTH, HEIGHT, pixels)
        .ok()
        .map(ImageSource::Data)
}

pub(crate) fn scenery() -> Canvas {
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
            .rounded(Radius::Panel)
            .mask(Mask::shape())
    })
}
