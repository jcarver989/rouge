use rouge::prelude::{Color, Point, Rect, Size};

pub const LAYERS: usize = 10_000;
pub const ARTBOARDS: usize = 40;
pub const BOARD: Size = Size::new(800.0, 520.0);
const PER_BOARD: usize = LAYERS / ARTBOARDS;
const COLUMNS: usize = 8;
const GAP: Size = Size::new(120.0, 140.0);
const MARGIN: f32 = 200.0;
const ACCENTS: [u32; 6] = [0x34c98a, 0x4c8dff, 0x9b7bff, 0xff7a66, 0xf5b83d, 0x2fc4c9];
const NAMES: [&str; 3] = ["Overview", "Analytics", "Tokens"];
const NUMBERS: [&str; 8] = [
    "$48.2k", "1,204", "98.6%", "312", "7.4k", "64%", "$9.1k", "2,870",
];

pub fn world() -> Size {
    let rows = ARTBOARDS / COLUMNS;
    Size::new(
        2.0 * MARGIN + COLUMNS as f32 * BOARD.width + (COLUMNS - 1) as f32 * GAP.width,
        2.0 * MARGIN + rows as f32 * BOARD.height + (rows - 1) as f32 * GAP.height,
    )
}

pub fn board(index: usize) -> Rect {
    let (column, row) = (index % COLUMNS, index / COLUMNS);
    Rect::new(
        MARGIN + column as f32 * (BOARD.width + GAP.width),
        MARGIN + row as f32 * (BOARD.height + GAP.height),
        BOARD.width,
        BOARD.height,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Frame,
    Text,
    Shape,
    Line,
    Button,
    Avatar,
    Photo,
    Bar,
    Cell,
    Chip,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Frame => "Frame",
            Kind::Text => "Text",
            Kind::Shape => "Rectangle",
            Kind::Line => "Line",
            Kind::Button => "Button",
            Kind::Photo => "Photo",
            Kind::Avatar => "Ellipse",
            Kind::Bar => "Bar",
            Kind::Cell => "Cell",
            Kind::Chip => "Chip",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Label {
    pub content: &'static str,
    pub size: f32,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub rect: Rect,
    pub fill: u32,
    pub radius: f32,
    pub kind: Kind,
    pub label: Option<Label>,
}

#[derive(Clone, Copy)]
struct Tone {
    page: u32,
    card: u32,
    sunk: u32,
    line: u32,
    soft: u32,
    ink: u32,
}

const LIGHT: Tone = Tone {
    page: 0xf3f5f4,
    card: 0xffffff,
    sunk: 0xe6eae8,
    line: 0xd3d9d6,
    soft: 0xaab4af,
    ink: 0x1b2420,
};

const DARK: Tone = Tone {
    page: 0x151b19,
    card: 0x1f2825,
    sunk: 0x2a3531,
    line: 0x3a4843,
    soft: 0x6f7f78,
    ink: 0xeaf1ed,
};

struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn unit(&mut self) -> f32 {
        (self.roll() % 10_000) as f32 / 10_000.0
    }

    fn below(&mut self, count: usize) -> usize {
        (self.roll() % count as u64) as usize
    }
}

fn blend(from: u32, to: u32, amount: f32) -> u32 {
    let channel = |shift: u32| {
        let (a, b) = ((from >> shift) & 0xff, (to >> shift) & 0xff);
        ((a as f32 + (b as f32 - a as f32) * amount).round() as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

#[derive(Clone, Copy)]
enum Pad {
    Heat,
    Dots,
    Ramp,
}

struct Sheet {
    origin: Point,
    layers: Vec<Layer>,
    tone: Tone,
    accent: u32,
    second: u32,
    dice: Dice,
}

impl Sheet {
    fn add(&mut self, kind: Kind, at: (f32, f32), size: (f32, f32), fill: u32, radius: f32) {
        self.layers.push(Layer {
            rect: Rect::new(self.origin.x + at.0, self.origin.y + at.1, size.0, size.1),
            fill,
            radius,
            kind,
            label: None,
        });
    }

    fn text(&mut self, content: &'static str, at: (f32, f32), size: f32, fill: u32, weight: f32) {
        let width = content.len() as f32 * size * 0.62 + 4.0;
        self.add(Kind::Text, at, (width, size * 1.3), fill, 0.0);
        if let Some(layer) = self.layers.last_mut() {
            layer.label = Some(Label {
                content,
                size,
                weight,
            });
        }
    }

    fn line(&mut self, at: (f32, f32), width: f32, fill: u32) {
        self.add(Kind::Line, at, (width, 10.0), fill, 5.0);
    }

    fn card(&mut self, at: (f32, f32), size: (f32, f32)) {
        self.add(Kind::Shape, at, size, self.tone.card, 14.0);
    }

    fn pad(&mut self, style: Pad, at: (f32, f32), size: (f32, f32), first: usize) {
        let count = PER_BOARD.saturating_sub(self.layers.len() - first);
        let (mut columns, mut pitch) = (count.max(1), 0.0_f32);
        for rows in 1..=count.max(1) {
            let across = count.div_ceil(rows);
            let fit = (size.0 / across as f32).min(size.1 / rows as f32);
            if fit > pitch {
                (columns, pitch) = (across, fit);
            }
        }
        let side = (pitch * 0.8).floor().max(2.0);
        let turn = self.dice.unit();
        for cell in 0..count {
            let (column, row) = (cell % columns, cell / columns);
            let place = (at.0 + column as f32 * pitch, at.1 + row as f32 * pitch);
            let (fill, radius) = match style {
                Pad::Heat => {
                    let level = [0.0, 0.25, 0.5, 0.75, 1.0][self.dice.below(5)];
                    (blend(self.tone.sunk, self.accent, level), side * 0.25)
                }
                Pad::Dots => {
                    let wave = (column as f32 * 0.55 + turn * 6.0).sin() * 0.5 + 0.5;
                    let depth = row as f32 / (count / columns).max(1) as f32;
                    let lit = 1.0 - depth < wave * 0.9 + 0.1;
                    let fill = if lit { self.accent } else { self.tone.sunk };
                    (
                        blend(fill, self.second, self.dice.unit() * 0.35),
                        side * 0.5,
                    )
                }
                Pad::Ramp => {
                    let rows = count.div_ceil(columns).max(1);
                    let hue = (row as f32 / rows as f32 + turn) * 360.0 % 360.0;
                    let light = 0.9 - column as f32 / columns as f32 * 0.68;
                    let [r, g, b, _] = Color::hsl(hue, 0.72, light).to_rgba8();
                    (u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b), 4.0)
                }
            };
            self.add(Kind::Cell, place, (side, side), fill, radius);
        }
    }

    fn expedition(&mut self, first: usize) {
        self.add(Kind::Shape, (0., 0.), (800., 520.), 0x11141c, 12.);
        self.add(Kind::Photo, (318., 12.), (470., 496.), 0x161722, 10.);
        self.text("01   /   FIELD NOTES", (32., 30.), 13., 0xf4c8a2, 600.);
        self.text("Aoraki", (27., 82.), 73., 0xfffaf4, 700.);
        self.text(
            "South Island, New Zealand",
            (32., 173.),
            16.,
            0xbebfc8,
            400.,
        );
        for (i, (name, time)) in [
            ("Hooker Valley", "5:30 AM"),
            ("Sunrise at the lake", "6:40 AM"),
            ("Kea Point", "9:15 AM"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 235. + i as f32 * 44.;
            self.add(Kind::Avatar, (32., y + 5.), (8., 8.), 0xff9367, 4.);
            self.text(name, (52., y), 15., 0xfbf7f6, 600.);
            self.text(time, (211., y), 14., 0xfacbb2, 400.);
            self.add(Kind::Line, (32., y + 30.), (246., 1.), 0x343644, 0.);
        }
        self.text("AORAKI   43°35′ S", (32., 390.), 12., 0xa8acbd, 600.);
        for i in 0..6 {
            self.add(
                Kind::Shape,
                (32. + i as f32 * 40., 420.),
                (33., 3.),
                0x4e4d59,
                1.,
            );
        }
        self.add(Kind::Shape, (32., 430.), (35., 8.), 0x933024, 4.);
        self.pad(Pad::Dots, (32., 440.), (241., 55.), first);
    }

    fn overview(&mut self, first: usize) {
        let tone = self.tone;
        self.add(Kind::Shape, (0.0, 0.0), (168.0, 520.0), tone.card, 14.0);
        self.add(Kind::Avatar, (20.0, 20.0), (28.0, 28.0), self.accent, 8.0);
        self.line((58.0, 29.0), 72.0, tone.ink);
        let chosen = self.dice.below(8);
        self.add(
            Kind::Shape,
            (10.0, 68.0 + chosen as f32 * 40.0),
            (148.0, 36.0),
            tone.sunk,
            10.0,
        );
        for item in 0..8 {
            let y = 76.0 + item as f32 * 40.0;
            let (mark, bar) = if item == chosen {
                (self.accent, tone.ink)
            } else {
                (tone.line, tone.soft)
            };
            self.add(Kind::Shape, (20.0, y), (20.0, 20.0), mark, 6.0);
            let width = 56.0 + self.dice.unit() * 44.0;
            self.line((50.0, y + 5.0), width, bar);
        }
        self.text("Overview", (196.0, 20.0), 26.0, tone.ink, 700.0);
        self.add(Kind::Shape, (470.0, 22.0), (188.0, 34.0), tone.sunk, 17.0);
        self.add(Kind::Button, (670.0, 22.0), (64.0, 34.0), self.accent, 10.0);
        self.add(Kind::Avatar, (746.0, 22.0), (34.0, 34.0), self.second, 17.0);
        let deal = self.dice.below(NUMBERS.len());
        for stat in 0..3 {
            let x = 196.0 + stat as f32 * 198.0;
            self.card((x, 76.0), (186.0, 96.0));
            self.line((x + 16.0, 18.0 + 76.0), 70.0, tone.soft);
            let number = NUMBERS[(deal + stat * 3) % NUMBERS.len()];
            self.text(number, (x + 16.0, 76.0 + 54.0), 28.0, tone.ink, 700.0);
            let tint = blend(tone.card, self.accent, 0.3);
            self.add(
                Kind::Chip,
                (x + 122.0, 76.0 + 14.0),
                (48.0, 18.0),
                tint,
                9.0,
            );
        }
        self.card((196.0, 186.0), (384.0, 196.0));
        self.line((212.0, 204.0), 96.0, tone.ink);
        for bar in 0..28 {
            let height = 24.0 + self.dice.unit() * 112.0;
            let fill = blend(
                self.accent,
                tone.card,
                if bar % 2 == 0 { 0.0 } else { 0.45 },
            );
            self.add(
                Kind::Bar,
                (212.0 + bar as f32 * 12.6, 366.0 - height),
                (8.0, height),
                fill,
                4.0,
            );
        }
        self.card((592.0, 186.0), (188.0, 196.0));
        self.line((608.0, 204.0), 80.0, tone.ink);
        for row in 0..5 {
            let y = 230.0 + row as f32 * 29.0;
            let fill = blend(self.second, self.accent, self.dice.unit());
            self.add(Kind::Avatar, (608.0, y), (22.0, 22.0), fill, 11.0);
            let width = 50.0 + self.dice.unit() * 50.0;
            self.line((640.0, y + 6.0), width, tone.soft);
            self.line((744.0, y + 6.0), 20.0, tone.line);
        }
        self.card((196.0, 396.0), (584.0, 108.0));
        self.pad(Pad::Heat, (212.0, 412.0), (552.0, 78.0), first);
    }

    fn analytics(&mut self, first: usize) {
        let tone = self.tone;
        self.text("Analytics", (20.0, 18.0), 26.0, tone.ink, 700.0);
        for tab in 0..4 {
            let fill = if tab == 0 { self.accent } else { tone.sunk };
            self.add(
                Kind::Chip,
                (360.0 + tab as f32 * 76.0, 22.0),
                (68.0, 30.0),
                fill,
                15.0,
            );
        }
        self.add(Kind::Shape, (672.0, 22.0), (64.0, 30.0), tone.sunk, 10.0);
        self.add(Kind::Avatar, (746.0, 20.0), (34.0, 34.0), self.second, 17.0);
        let deal = self.dice.below(NUMBERS.len());
        for stat in 0..4 {
            let x = 20.0 + stat as f32 * 194.0;
            self.card((x, 70.0), (178.0, 86.0));
            self.line((x + 14.0, 84.0), 60.0, tone.soft);
            let number = NUMBERS[(deal + stat * 3) % NUMBERS.len()];
            self.text(number, (x + 14.0, 108.0), 22.0, tone.ink, 700.0);
            for spark in 0..8 {
                let height = 6.0 + self.dice.unit() * 34.0;
                self.add(
                    Kind::Bar,
                    (x + 108.0 + spark as f32 * 7.5, 142.0 - height),
                    (5.0, height),
                    self.accent,
                    2.5,
                );
            }
        }
        self.card((20.0, 170.0), (520.0, 334.0));
        self.text("Sessions", (36.0, 182.0), 20.0, tone.ink, 600.0);
        for legend in 0..3 {
            let x = 330.0 + legend as f32 * 68.0;
            let fill = [self.accent, self.second, tone.line][legend];
            self.add(Kind::Avatar, (x, 190.0), (10.0, 10.0), fill, 5.0);
            self.line((x + 16.0, 190.0), 38.0, tone.soft);
        }
        self.card((556.0, 170.0), (224.0, 334.0));
        self.line((572.0, 190.0), 90.0, tone.ink);
        for row in 0..8 {
            let y = 222.0 + row as f32 * 34.0;
            let width = 40.0 + self.dice.unit() * 60.0;
            self.line((572.0, y), width, tone.soft);
            self.add(Kind::Shape, (572.0, y + 16.0), (192.0, 6.0), tone.sunk, 3.0);
            let share = 30.0 + self.dice.unit() * 150.0;
            self.add(Kind::Bar, (572.0, y + 16.0), (share, 6.0), self.accent, 3.0);
        }
        self.pad(Pad::Dots, (38.0, 226.0), (486.0, 264.0), first);
    }

    fn tokens(&mut self, first: usize) {
        let tone = self.tone;
        self.text("Color", (20.0, 18.0), 26.0, tone.ink, 700.0);
        self.line((112.0, 30.0), 120.0, tone.soft);
        self.card((560.0, 20.0), (220.0, 236.0));
        self.text("Aa", (578.0, 30.0), 64.0, tone.ink, 700.0);
        self.text("Display", (578.0, 122.0), 22.0, tone.ink, 700.0);
        self.text("Heading", (578.0, 154.0), 17.0, tone.ink, 600.0);
        self.text("Body", (578.0, 180.0), 14.0, tone.soft, 400.0);
        for row in 0..3 {
            let width = 180.0 - row as f32 * 34.0;
            self.line((578.0, 208.0 + row as f32 * 14.0), width, tone.line);
        }
        self.card((560.0, 270.0), (220.0, 234.0));
        self.line((578.0, 288.0), 70.0, tone.ink);
        for corner in 0..4 {
            let (column, row) = (corner % 2, corner / 2);
            let at = (578.0 + column as f32 * 98.0, 314.0 + row as f32 * 92.0);
            let fill = blend(tone.card, self.accent, 0.25 + corner as f32 * 0.25);
            self.add(
                Kind::Shape,
                at,
                (86.0, 62.0),
                fill,
                4.0 + corner as f32 * 9.0,
            );
            self.line((at.0, at.1 + 70.0), 40.0, tone.soft);
        }
        self.card((20.0, 388.0), (524.0, 116.0));
        for button in 0..4 {
            let x = 36.0 + button as f32 * 92.0;
            let fill = [self.accent, self.second, tone.sunk, tone.ink][button];
            self.add(Kind::Button, (x, 404.0), (80.0, 34.0), fill, 10.0);
            let bar = if button == 2 { tone.ink } else { tone.card };
            self.line((x + 20.0, 416.0), 40.0, bar);
        }
        for toggle in 0..3 {
            let x = 412.0 + toggle as f32 * 42.0;
            let on = toggle != 1;
            let track = if on { self.accent } else { tone.line };
            self.add(Kind::Shape, (x, 410.0), (34.0, 20.0), track, 10.0);
            let thumb = if on { x + 16.0 } else { x + 2.0 };
            self.add(Kind::Avatar, (thumb, 412.0), (16.0, 16.0), 0xffffff, 8.0);
        }
        for chip in 0..4 {
            let fill = blend(tone.card, [self.accent, self.second][chip % 2], 0.3);
            self.add(
                Kind::Chip,
                (36.0 + chip as f32 * 70.0, 456.0),
                (62.0, 26.0),
                fill,
                13.0,
            );
        }
        for face in 0..5 {
            let fill = blend(self.accent, self.second, face as f32 / 4.0);
            self.add(
                Kind::Avatar,
                (330.0 + face as f32 * 26.0, 454.0),
                (30.0, 30.0),
                fill,
                15.0,
            );
        }
        self.pad(Pad::Ramp, (20.0, 66.0), (524.0, 310.0), first);
    }
}

pub fn document() -> Vec<Layer> {
    let mut sheet = Sheet {
        origin: Point::ZERO,
        layers: Vec::with_capacity(LAYERS),
        tone: LIGHT,
        accent: ACCENTS[0],
        second: ACCENTS[1],
        dice: Dice(0x9e37_79b9_7f4a_7c15),
    };
    for index in 0..ARTBOARDS {
        let frame = board(index);
        let first = sheet.layers.len();
        let template = (index % COLUMNS + index / COLUMNS) % NAMES.len();
        sheet.origin = frame.origin;
        sheet.tone = if (index * 7 + index / COLUMNS) % 5 < 2 {
            DARK
        } else {
            LIGHT
        };
        sheet.accent = ACCENTS[(index * 5 + 1) % ACCENTS.len()];
        sheet.second = ACCENTS[(index * 5 + 3) % ACCENTS.len()];
        sheet.add(
            Kind::Frame,
            (0.0, 0.0),
            (BOARD.width, BOARD.height),
            sheet.tone.page,
            14.0,
        );
        if index == super::HOME {
            sheet.text("Aoraki", (2., -38.), 22., 0x9aa8a1, 600.);
            sheet.expedition(first);
            continue;
        }
        sheet.text(NAMES[template], (2.0, -38.0), 22.0, 0x9aa8a1, 600.0);
        match template {
            0 => sheet.overview(first),
            1 => sheet.analytics(first),
            _ => sheet.tokens(first),
        }
    }
    sheet.layers
}
