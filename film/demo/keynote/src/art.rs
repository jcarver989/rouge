use crate::Assets;
use rouge::core::{Affine, PathBuilder, Quad};
use rouge::prelude::*;
use rouge::render::ImageQuad;
use serde_json::Value;
use std::mem::take;
use std::sync::LazyLock;
use ttf_parser::{Face, OutlineBuilder};

pub const BLACK: u32 = 0x060608;
pub const WHITE: u32 = 0xfbfaf7;
pub const ICE: u32 = 0x79dfff;
pub const GOLD: u32 = 0xfbd4a2;
pub const RED: u32 = 0xff503b;
pub const COLORS: [u32; 8] = [
    0x65ecdd, 0x58d5ff, 0x729fff, 0xa18aff, 0xc888ff, 0xf796cc, 0xff9c88, 0xffd282,
];
pub static COPY: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../keynote/copy.json")).expect("locked screenplay")
});
pub static PACKAGES: LazyLock<Vec<Vec<String>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../keynote/packages.json")).expect("package catalog")
});
pub fn words(section: &str, index: usize) -> &'static str {
    COPY[section][index].as_str().expect("screenplay cue")
}
pub fn unit(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0., 1.)
}
pub fn smooth(t: f32, a: f32, b: f32) -> f32 {
    let x = unit(t, a, b);
    x * x * (3. - 2. * x)
}
pub fn travel(t: f32, a: f32, b: f32) -> f32 {
    let x = unit(t, a, b);
    x * x * x * (10. + x * (6. * x - 15.))
}
pub fn fade(t: f32, a: f32, b: f32, r: f32) -> f32 {
    smooth(t, a, a + r) * (1. - smooth(t, b - r, b))
}
pub fn mix(a: f32, b: f32, x: f32) -> f32 {
    a + (b - a) * x
}
pub fn color(c: u32, a: f32) -> Color {
    Color::rgb(c).with_alpha(a.clamp(0., 1.))
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, w, h)
}
pub type XY = (f32, f32);
pub fn lerp(a: XY, b: XY, t: f32) -> XY {
    (mix(a.0, b.0, t), mix(a.1, b.1, t))
}

#[derive(Clone, Copy)]
pub enum Font {
    Display,
    Body,
    Code,
}
use self::Font::*;
static FACES: LazyLock<[Face<'static>; 3]> = LazyLock::new(|| {
    let files: [&[u8]; 3] = [
        include_bytes!(
            "../../../../crates/rouge-widgets/assets/fonts/inter/InterDisplay-SemiBold.ttf"
        ),
        include_bytes!("../../../../crates/rouge-widgets/assets/fonts/inter/Inter-Medium.ttf"),
        include_bytes!("../../../../crates/rouge-widgets/assets/fonts/lilex/Lilex-Regular.ttf"),
    ];
    files.map(|data| Face::parse(data, 0).expect("bundled font"))
});
struct Letter {
    pen: PathBuilder,
    x: f32,
    y: f32,
    k: f32,
}
impl OutlineBuilder for Letter {
    fn move_to(&mut self, x: f32, y: f32) {
        self.pen = take(&mut self.pen).move_to(self.x + x * self.k, self.y - y * self.k)
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.pen = take(&mut self.pen).line_to(self.x + x * self.k, self.y - y * self.k)
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.pen = take(&mut self.pen).quad_to(
            self.x + a * self.k,
            self.y - b * self.k,
            self.x + x * self.k,
            self.y - y * self.k,
        )
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.pen = take(&mut self.pen).cubic_to(
            self.x + a * self.k,
            self.y - b * self.k,
            self.x + c * self.k,
            self.y - d * self.k,
            self.x + x * self.k,
            self.y - y * self.k,
        )
    }
    fn close(&mut self) {
        self.pen = take(&mut self.pen).close()
    }
}
fn tracking(font: Font, size: f32) -> f32 {
    match font {
        Display if size > 300. => -0.058,
        Display => -0.035,
        Body => -0.027,
        Code => -0.026,
    }
}
pub fn width(s: &str, size: f32, font: Font) -> f32 {
    let face = &FACES[font as usize];
    let track = tracking(font, size);
    s.chars()
        .filter_map(|ch| face.glyph_index(ch))
        .map(|g| {
            face.glyph_hor_advance(g).unwrap_or_default() as f32 / face.units_per_em() as f32
                + track
        })
        .sum::<f32>()
        * size
}
pub struct Stage<'a> {
    pub p: &'a mut Painter,
    pub assets: &'a Assets,
    pub t: f32,
}
impl Stage<'_> {
    #[expect(clippy::too_many_arguments)]
    pub fn label(
        &mut self,
        s: &str,
        (x, y): XY,
        size: f32,
        font: Font,
        align: f32,
        c: u32,
        a: f32,
    ) {
        if a <= 0. || s.is_empty() || size < 1. {
            return;
        }
        let face = &FACES[font as usize];
        let k = size / face.units_per_em() as f32;
        let mut pen = Letter {
            pen: Path::builder(),
            x: x - align * width(s, size, font),
            y,
            k,
        };
        for id in s.chars().filter_map(|ch| face.glyph_index(ch)) {
            face.outline_glyph(id, &mut pen);
            pen.x += face.glyph_hor_advance(id).unwrap_or_default() as f32 * k
                + tracking(font, size) * size;
        }
        let path = pen.pen.build();
        if !path.is_empty() {
            self.p.fill(&path, color(c, a));
        }
    }
    pub fn title(&mut self, s: &str, y: f32, size: f32, c: u32, a: f32) {
        for (j, row) in s.lines().enumerate() {
            self.label(
                row,
                (960., y + j as f32 * size * 1.17),
                size,
                Display,
                0.5,
                c,
                a,
            )
        }
    }
    pub fn cue(&mut self, s: &str, start: f32, end: f32, y: f32, size: f32, c: u32) {
        self.title(s, y, size, c, fade(self.t, start, end, 0.22))
    }
    pub fn panel(&mut self, bounds: Rect, r: f32, c: u32, a: f32, w: f32) {
        if a <= 0. {
            return;
        }
        let mut q = Quad::new(bounds, Color::TRANSPARENT);
        q.corner_radii = Corners::all(r);
        if w > 0. {
            q.border_color = color(c, a);
            q.border_widths = Edges::all(w)
        } else {
            q.background = color(c, a)
        }
        self.p.quad(q)
    }
    pub fn dot(&mut self, (x, y): XY, r: f32, c: u32, a: f32) {
        self.panel(rect(x - r, y - r, 2. * r, 2. * r), r, c, a, 0.)
    }
    pub fn ring(&mut self, (x, y): XY, r: f32, c: u32, a: f32, w: f32) {
        self.panel(rect(x - r, y - r, 2. * r, 2. * r), r, c, a, w)
    }
    pub fn dim(&mut self, a: f32) {
        self.panel(rect(0., 0., 1920., 1080.), 0., BLACK, a, 0.)
    }
    pub fn line(&mut self, from: XY, to: XY, c: u32, a: f32, w: f32) {
        if a > 0. && from != to {
            self.p.stroke_round(
                &Path::builder()
                    .move_to(from.0, from.1)
                    .line_to(to.0, to.1)
                    .build(),
                w,
                color(c, a),
            )
        }
    }
    pub fn curve(&mut self, [p, b, c, d]: [XY; 4], q: f32, ink: u32, a: f32, w: f32) -> XY {
        let l = lerp(p, b, q);
        let m = lerp(b, c, q);
        let r = lerp(c, d, q);
        let u = lerp(l, m, q);
        let end = lerp(u, lerp(m, r, q), q);
        if q > 0. && a > 0. {
            self.p.stroke_round(
                &Path::builder()
                    .move_to(p.0, p.1)
                    .cubic_to(l.0, l.1, u.0, u.1, end.0, end.1)
                    .build(),
                w,
                color(ink, a),
            )
        }
        end
    }
    pub fn image(&mut self, name: &str, area: Rect, r: f32, a: f32) {
        if a <= 0. {
            return;
        }
        let mut q = ImageQuad::new(area, self.assets[name].clone());
        q.tint = color(0xffffff, a);
        q.corner_radii = Corners::all(r);
        self.p.image_quad(q)
    }
    pub fn plate(&mut self, name: &str, (x, y): XY, w: f32, a: f32) {
        if a > 0. {
            let im = &self.assets[name];
            let h = w * im.height() as f32 / im.width() as f32;
            self.image(name, rect(x - w / 2., y - h / 2., w, h), 0., a)
        }
    }
    pub fn glow(&mut self, (x, y): XY, r: f32, c: u32, a: f32) {
        if a > 0. {
            let mut q = ImageQuad::new(
                rect(x - r, y - r, r * 2., r * 2.),
                self.assets["glow"].clone(),
            );
            q.tint = color(c, a);
            self.p.image_quad(q)
        }
    }
    pub fn shade(&mut self, y: f32, end: f32, a: f32) {
        let mut q = ImageQuad::new(
            rect(0., y.min(end), 1920., (end - y).abs()),
            self.assets[if y > end { "up" } else { "down" }].clone(),
        );
        q.tint = color(BLACK, a);
        self.p.image_quad(q);
        if y > end {
            self.panel(rect(0., 0., 1920., end), 0., BLACK, a, 0.)
        } else if end < 1080. {
            self.panel(rect(0., end, 1920., 1080. - end), 0., BLACK, a, 0.)
        }
    }
    pub fn pointer(&mut self, (x, y): XY, k: f32, a: f32) {
        if a <= 0. {
            return;
        }
        let path = Path::svg("M0 0L4 42L15 31L26 49L34 44L23 26L39 25Z").transform(Affine {
            a: k,
            b: 0.,
            c: 0.,
            d: k,
            tx: x,
            ty: y,
        });
        self.p.stroke_round(&path, 5. * k, color(BLACK, a));
        self.p.fill(&path, color(WHITE, a))
    }
    pub fn brand(&mut self, x: f32, y: f32, w: f32, a: f32) {
        let k = w / 7650.;
        for (part, (dx, dy, m)) in include_str!("../../../keynote/contextbridge.svg")
            .split(" d=\"")
            .skip(1)
            .zip([(0., 140., 33.), (1165., 0., 1.)])
        {
            let path = Path::svg(part.split('"').next().unwrap_or_default()).transform(Affine {
                a: k * m,
                b: 0.,
                c: 0.,
                d: k * m,
                tx: x - w / 2. + k * dx,
                ty: y + k * (dy - 540.),
            });
            self.p.fill(&path, color(WHITE, a))
        }
    }
}
