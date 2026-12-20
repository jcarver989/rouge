use super::{Assets, Clock};
use crate::art::{Font::*, *};
use rouge::prelude::*;
use rouge::render::ImageQuad;

#[derive(Clone, Copy)]
struct Lens(f32);
impl ShaderEffect for Lens {
    const WGSL: &'static str = include_str!("gallery.wgsl");
    const INPUTS: Inputs = Inputs::CONTENT;
    fn uniforms(&self, v: &mut [f32; 16]) {
        let (x, y, w) = controls(self.0);
        v[..4].copy_from_slice(&[self.0, x, y, w]);
    }
}
fn controls(t: f32) -> (f32, f32, f32) {
    if t < 3. {
        let x = 2250. * smooth(t, 0., 2.42) - 260.;
        (
            x,
            650. - 0.155 * x - 63. * (x * 0.004).sin(),
            198. + 52. * (x * 0.004 + 1.2).sin() + 9. * (0.033 * x).sin(),
        )
    } else {
        let u = t - 9.;
        (
            960. + 384. * (1. - unit(u, -0.31, 2.54)).powi(4) - 103. * (u * 2.27).sin(),
            480. - 108. * (u * 2.11).sin(),
            392. * travel(u, -0.2, 1.16),
        )
    }
}
pub fn photo(clock: Clock, assets: &Assets) -> Div {
    let photo = assets["light.jpg"].clone();
    div()
        .absolute()
        .inset(0.)
        .effect(move || Lens(clock.time() - 63.))
        .opacity(move || {
            let t = clock.time();
            1. - smooth(t, 65.38, 66.) + smooth(t, 71.97, 72.)
        })
        .child(
            canvas(move |p| {
                let t = clock.time();
                let u = t - 72.;
                let q = travel(u, 0., 1.1);
                let (x, y, w) = if t < 71. {
                    (-62.4, -135., 2044.8)
                } else {
                    let w = mix(
                        374. * 5.62 * 2400. / 1250.,
                        2350. - 240. * travel(u, 0., 3.),
                        q,
                    );
                    let x = mix(
                        960. - (187. + 258. * 374. / 1250.) * 5.62,
                        -312. + 231. * smooth(u, 0., 3.),
                        q,
                    );
                    let y = mix(
                        540. - (179.5 + 150. * 359. / 1200.) * 5.62,
                        364. - w * 0.347 + 89. * smooth(u, 0., 3.),
                        q,
                    );
                    (x, y, w)
                };
                p.image(&photo, rect(x, y, w, w * 1606. / 2400.));
            })
            .size_full(),
        )
}
impl Stage<'_> {
    pub fn gallery(&mut self) {
        let u = self.t - 63.;
        let (x, y, w) = controls(u);
        let caption = |i| words("overture", i);
        if u < 3. {
            let a = 1. - smooth(u, 2.38, 3.);
            self.ring((x, y), w, BLACK, a * 0.62, 4.);
            self.ring((x, y), w, WHITE, a, 2.);
            self.dot((x, y), 4., WHITE, a)
        } else if (5.44..9.).contains(&u) {
            let a = travel(u, 5.44, 6.);
            let q = travel(u, 8.37, 9.);
            let k = mix(1.03, 5.62, q) * a;
            let at = |x, y| (960. + (x - 388. * q) * k, 540. + (y - 113.5 * q) * k);
            let area = |x, y, w, h| {
                let (l, t) = at(x, y);
                rect(l, t, w * k, h * k)
            };
            self.panel(area(-724., -427., 1448., 1190.), 3., 0xfbf9f3, a, 0.);
            let ink = 0x27282d;
            if q < 0.86 {
                self.label(caption(0), at(-584., -328.), 20. * k, Code, 0., ink, a);
                self.label(caption(1), at(574., -328.), 20. * k, Code, 1., ink, a);
                self.panel(area(-584., -302.9, 1158., 1.8), 0., ink, 0.45 * a, 0.);
                let title = &caption(2)[..5 + (6. * smooth(u, 6.56, 7.38)).round() as usize];
                if at(0., -108.).1 > 0. {
                    self.label(title, at(-590., -153.), 139. * k, Display, 0., ink, a);
                }
                let mut passage = caption(3).to_owned();
                passage.push_str(
                    &caption(4)
                        [..(caption(4).len() as f32 * smooth(u, 7.44, 8.35)).round() as usize],
                );
                let (mut x, mut y) = (-583., -27.);
                for word in passage.split_whitespace() {
                    let advance = width(word, 43., Body) + 11.;
                    if x + advance > 164. {
                        x = -583.;
                        y += 61.
                    }
                    if matches!(word, "first" | "light") {
                        self.panel(
                            area(x - 3., y - 42., advance, 54.),
                            3.,
                            0x8cb6fd,
                            0.44 * smooth(u, 6.73, 7.09),
                            0.,
                        )
                    }
                    self.label(word, at(x, y), 43. * k, Body, 0., ink, a);
                    x += advance
                }
                for (name, x, y, h, top, c) in [
                    (
                        "Maya",
                        -580. + width(title, 139., Display),
                        -153.,
                        105.,
                        -303.,
                        0xbd3677,
                    ),
                    ("Eli", x - 6., y, 37., y + 5., 0x057f60),
                ] {
                    self.line(at(x, y - h), at(x, y + 6.), c, a, 4. * k);
                    self.panel(area(x - 2., top, 113., 46.), 5., c, a, 0.);
                    self.label(
                        name,
                        at(x + 54., top + 33.),
                        30. * k,
                        Display,
                        0.5,
                        WHITE,
                        a,
                    )
                }
            }
            let mut pic = ImageQuad::new(
                area(201., -66., 374., 359.),
                self.assets["light.jpg"].clone(),
            );
            pic.source = rect(0.1075, 0.0934, 0.52083, 0.7472);
            pic.tint = color(0xffffff, a);
            self.p.image_quad(pic);
        } else if u >= 9. {
            let a = smooth(u, 9.44, 10.12);
            for s in [-1., 1.] {
                self.panel(
                    rect(x + 27. * s - 16., y - 56., 32., 112.),
                    9.,
                    WHITE,
                    1.,
                    0.,
                );
                let mid = x + s * w * 0.84;
                self.p.fill(
                    &Path::builder()
                        .move_to(mid - s * 40., y - 43.)
                        .line_to(mid - s * 40., y + 43.)
                        .line_to(mid + s * 25., y)
                        .close()
                        .build(),
                    color(WHITE, a),
                );
                self.line(
                    (mid + s * 33., y - 36.),
                    (mid + s * 33., y + 36.),
                    WHITE,
                    a,
                    14.,
                )
            }
        }
        self.shade(if u < 6. { 454. } else { 626. }, 1032., 0.96);
        self.title(caption(5 + (u / 3.) as usize), 940., 87., WHITE, 1.);
        self.dim(smooth(u, 11.78, 12.));
    }
}
