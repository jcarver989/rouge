use rouge::core::{ImageData, ImageSource};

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
