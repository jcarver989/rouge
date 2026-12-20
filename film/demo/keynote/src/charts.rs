use crate::art::{Font::*, *};
use rouge::prelude::Path;
use std::f32::consts::TAU;

const RULE: u32 = 0x979da9;
const END: u32 = 0xd9dae0;
fn chart(i: usize) -> &'static str {
    words("chart", i)
}
impl Stage<'_> {
    fn mark(&mut self, (x, y): XY, i: usize, a: f32) {
        if a <= 0. {
            return;
        }
        let c = match i {
            16 => RED,
            12 => GOLD,
            _ => ICE,
        };
        if i == 0 {
            self.glow((x, y), 209., ICE, 0.08 * a);
            self.dot((x, y), 84., BLACK, (4. * a).min(1.));
            self.plate("atom.png", (x, y), 144., a)
        } else {
            self.line((x, y - 74.), (x, y - 22.), RULE, 0.8 * a, 3.);
            self.glow((x, y), 123., c, 0.19 * a);
            self.ring((x, y), 23., c, 0.48 * a, 1.75);
            self.dot((x, y), 13., c, a);
            self.dot((x, y), 5., WHITE, a)
        }
        self.label(
            chart(i),
            (x, y - 100.),
            56.,
            Display,
            0.5,
            if i == 0 || i == 12 { c } else { WHITE },
            a,
        );
    }
    pub fn axes(&mut self, y: f32, v: f32, a: f32) {
        self.line((140., y), (1780., y), RULE, 0.85 * a, 3.5);
        for (s, k) in [(-1., 1), (1., 3)] {
            let x = 960. + s * 820.;
            let tip = y + s * 295.;
            let base = y + s * if s < 0. { 165. } else { 84. };
            let b = smooth(v, 0.72, 1.) * a;
            self.line((960., base), (960., mix(base, tip, v)), RULE, a * 0.85, 3.5);
            for d in [-12., 12.] {
                self.line((x - s * 22., y + d), (x, y), RULE, 0.85 * a, 3.5);
                self.line((960. + d, tip - s * 22.), (960., tip), RULE, 0.85 * b, 3.5)
            }
            self.label(chart(k), (x, y + 131.), 54., Body, (s + 1.) / 2., END, a);
            self.label(
                chart(k + 1),
                (960., tip + s * 66. + 18.),
                54.,
                Body,
                0.5,
                END,
                b,
            );
        }
    }
    pub fn ease(&mut self) {
        let t = self.t;
        self.axes(633., 0., 1.);
        self.mark((280., 633.), 5, fade(t, 18., 23.94, 0.38));
        let x = mix(1640., 960., travel(t, 24., 26.05));
        let a = fade(t, 24.26, 26.49, 0.4);
        self.line((x, 633.), (1640., 633.), ICE, 0.82 * a, 4.);
        self.ring((1640., 633.), 12., ICE, a, 3.);
        for (i, c) in COLORS.into_iter().enumerate() {
            let i = i as f32;
            let k = i - 3.5;
            let q = travel(t, 24.05 + i * 0.12, 26.45 + i * 0.05);
            let alpha = fade(t, 24., 27., 0.38);
            let tip = self.curve(
                [
                    (x + 39., 633.),
                    (x + 172., 633. + 103. * k),
                    (1498., 633. - 82. * k),
                    (1960., 633. + 82. * k),
                ],
                q,
                c,
                0.64 * alpha,
                2.6,
            );
            if q > 0. {
                self.glow(tip, 34., c, 0.5 * alpha);
                self.dot(tip, 4., WHITE, alpha)
            }
        }
        self.mark((x, 633.), 0, smooth(t, 18., 18.34));
        self.cue(chart(6), 17.96, 22.45, 253., 97., WHITE);
        self.cue(chart(7), 22.45, 27., 188., 91., WHITE);
    }
    pub fn graph(&mut self, landing: f32) {
        let t = self.t;
        let v = travel(t, 76.55, 77.68);
        self.axes(470., v, 1.);
        self.mark((960., 470.), 0, 1.);
        self.mark((410., 283.), 12, smooth(t, 78.05, 78.48));
        if t < 84. {
            for i in [1., 2.] {
                let a = fade(t, 81.27 + i * 0.36, 83.94, 0.32);
                let p = (410. - 65. * i, 283.);
                self.ring(p, 23., GOLD, 0.48 * a, 2.);
                self.dot(p, 12., GOLD, 0.82 * a)
            }
            for (i, start, end) in [(13, 74.74, 78.45), (14, 78.45, 81.42), (15, 81.42, 84.)] {
                self.cue(
                    chart(i),
                    start,
                    end,
                    1001.,
                    if i == 15 { 83. } else { 78. },
                    WHITE,
                )
            }
            self.dim(1. - fade(t, 75., 84., 0.23));
            return;
        }
        if t >= 126. {
            self.mark((1510., 283.), 16, landing);
            return;
        }
        let easy = travel(t, 117.48, 119.51);
        let power = travel(t, 120.29, 122.13);
        let hit = smooth(t, 122., 122.26);
        let glow = travel(t, 122.05, 122.94);
        let target = (1510., 283.);
        self.ring(target, 25., WHITE, 0.33 * (1. - hit), 2.);
        for (from, c, q) in [((1510., 470.), ICE, easy), ((434., 283.), GOLD, power)] {
            let tip = lerp(from, target, q);
            self.line(from, tip, c, q, 4.);
            self.glow(tip, 110., c, 0.4 * q);
            self.dot(tip, 9., WHITE, q)
        }
        self.glow(target, 292., RED, hit * 0.5);
        self.ring(target, 21. + 130. * glow, RED, 0.8 * hit * (1. - glow), 2.4);
        self.dot(target, 19., RED, hit);
        self.dot(target, 7., WHITE, hit);
        for (i, start, end, size, c) in [
            (12, 114., 117.59, 64., WHITE),
            (13, 117.59, 119.96, 81., ICE),
            (14, 119.96, 122.83, 82., GOLD),
        ] {
            self.cue(words("reveal", i), start, end, 1001., size, c)
        }
        self.dim(1. - fade(t, 114., 123.21, 0.31));
        self.dot(target, 10., GOLD, 1. - smooth(t, 114., 114.49));
    }
    pub fn chapter_card(&mut self, vertical: bool) {
        let start = if vertical { 159. } else { 132. };
        let u = self.t - start;
        self.graph(1.);
        let focus = smooth(u, 0.12, 0.67);
        self.dim(0.67 * focus);
        let (c, from, to, label, at, guide, anchor) = if vertical {
            (
                GOLD,
                (960., 305.),
                (960., 175.),
                2,
                (960., 127.),
                (960., 283.),
                (1485., 283.),
            )
        } else {
            (
                ICE,
                (1044., 470.),
                (1780., 470.),
                3,
                (1780., 601.),
                (1510., 470.),
                (1510., 307.),
            )
        };
        self.line(from, to, c, focus, 5.);
        for s in [-12., 12.] {
            self.line(
                if vertical {
                    (960. + s, 197.)
                } else {
                    (1758., 470. + s)
                },
                to,
                c,
                focus,
                5.,
            )
        }
        self.label(
            chart(label),
            at,
            54.,
            Body,
            if vertical { 0.5 } else { 1. },
            WHITE,
            focus,
        );
        self.line(guide, anchor, RULE, smooth(u, 0.63, 1.12), 3.);
        self.dot(guide, 8., RED, focus);
        self.mark((1510., 283.), 16, focus);
        self.cue(
            chart(if vertical { 18 } else { 17 }),
            start + 0.23,
            start + 3.,
            986.,
            108.,
            c,
        );
        self.dim(1. - fade(u, if vertical { 0. } else { -1. }, 3., 0.25));
    }
    pub fn choices(&mut self, built: bool) {
        let u = self.t - if built { 142.5 } else { 27. };
        let k = if built {
            1.
        } else {
            1. + 0.29 * (1. - travel(u, 2.24, 10.73))
        };
        let at = |x, y| (90. + (x - 90.) * k, 221. + (y - 221.) * k);
        for (i, c) in COLORS.into_iter().enumerate() {
            let n = i as f32;
            let y = 244. + 103. * n;
            let start = 1.5 * (n + 1.) - 0.15;
            let q = if built {
                1.
            } else {
                smooth(u, start + 0.09, start + 1.37)
            };
            let fold = if built {
                travel(u, 0.44 + n * 0.24, 2.21 + n * 0.24)
            } else {
                0.
            };
            let a = if built {
                1.
            } else {
                smooth(u, start, start + 0.3)
            };
            if a <= 0. {
                break;
            }
            let name = words("choices", i);
            self.label(name, at(81., y + 18.), 51. * k, Display, 0., WHITE, a);
            self.line(
                at(102. + width(name, 51., Display), y),
                at(577., y),
                c,
                0.32 * a,
                1.5,
            );
            self.dot(at(577., y), 6. * k, c, a);
            let options = &PACKAGES[i];
            let opacity = smooth(q, 0.52, 1.) * (1. - fold);
            if fold < 1. && q > 0. {
                for g in 0..6 {
                    let mut path = Path::builder();
                    let mut visible = false;
                    for j in (g..options.len()).step_by(6) {
                        let f = j as f32 / (options.len() - 1) as f32 - 0.5;
                        let p = n * 1.77 + (j % 3) as f32 * 2.25;
                        let b = 1. - (1. - fold).powf(0.85 + 0.48 * (f + 0.5));
                        let mx = mix(796. + p.cos() * 60. + f * 43., 831., b);
                        let my = mix(
                            604. + (y - 604.) * 0.45
                                + p.sin() * 110.
                                + f * 65.
                                + 29. * (f * TAU + n * 1.71).sin(),
                            (604. + y) / 2.,
                            b,
                        );
                        let rise = mix(f * 71. + p.cos() * 61., (604. - y) * 0.5, b);
                        let end = mix(y + [0., -30., 30.][j % 3], 604., b);
                        let progress = smooth(q, j as f32 * 0.0028, 0.72 + j as f32 * 0.0028);
                        if progress <= 0. {
                            continue;
                        }
                        let (x0, y0) = at(577., y);
                        let (x1, y1) = at(672. + 33. * b, y);
                        let (x2, y2) = at(mx - 81., my - rise);
                        let (x3, y3) = at(mx, my);
                        let (x4, y4) = at(mx + 81., my + rise);
                        let (x5, y5) = at(895. + 54. * b, end);
                        let (x6, y6) = at(mix(1012., 1081., b), end);
                        if progress == 1. {
                            path = path
                                .move_to(x0, y0)
                                .cubic_to(x1, y1, x2, y2, x3, y3)
                                .cubic_to(x4, y4, x5, y5, x6, y6);
                            visible = true
                        } else if j % 3 == 0 {
                            let mut tip = self.curve(
                                [(x0, y0), (x1, y1), (x2, y2), (x3, y3)],
                                (progress * 2.).min(1.),
                                c,
                                0.35,
                                1.6,
                            );
                            if progress > 0.5 {
                                tip = self.curve(
                                    [(x3, y3), (x4, y4), (x5, y5), (x6, y6)],
                                    2. * progress - 1.,
                                    c,
                                    0.35,
                                    1.6,
                                )
                            }
                            self.dot(tip, 2.5, c, 0.95)
                        }
                    }
                    if visible {
                        self.p.stroke(
                            &path.build(),
                            1.5 * k,
                            color(c, (0.1 + g as f32 * 0.035) * (1. - fold)),
                        )
                    }
                }
                for (name, dy) in options.iter().zip([0., -30., 30.]) {
                    self.dot(at(1012., y + dy), 4.5 * k, c, opacity);
                    self.label(name, at(1029., y + dy + 8.5), 26. * k, Code, 0., c, opacity)
                }
                let details = opacity * if built { 1. } else { smooth(u, 10.46, 11.14) };
                if details > 0. {
                    let mut offset = 1394.;
                    let mut packages = options.iter().skip(3);
                    for (j, (rows, w)) in [(5, 215.), (8, 122.), (14, 77.), (26, 44.), (44, 26.)]
                        .into_iter()
                        .enumerate()
                    {
                        let sz = 87. / rows as f32;
                        for (r, name) in packages.by_ref().take(rows).enumerate() {
                            let size = sz.min((w - 3.) / width(name, 1., Body));
                            self.label(
                                name,
                                (
                                    offset,
                                    y + ((r as f32 + 0.5) / rows as f32 - 0.5) * 91. + size * 0.34,
                                ),
                                size,
                                Body,
                                0.,
                                c,
                                details * (0.92 - 0.11 * j as f32),
                            )
                        }
                        offset += w
                    }
                }
            }
            if fold > 0. {
                let arc = [(577., y), (831., y), (811., 604.), (1081., 604.)];
                self.curve(arc, 1., RED, fold, 3.5);
                let tip = self.curve(arc, fold, c, fold, 2.);
                self.dot(tip, 4., WHITE, 1. - fold)
            }
        }
        if built {
            let s = travel(u, 2.78, 3.95);
            self.title(words("choices", 8), 137., 67., WHITE, 1.);
            self.glow((1081., 604.), 197., RED, 0.26 * s);
            self.dot((1081., 604.), 11., RED, s);
            self.plate("enamel.png", (1483. + 68. * (1. - s), 604.), 730., s);
            self.dim(1. - fade(u, 0., 5.5, 0.23))
        } else {
            self.cue(words("choices", 9), 26.72, 42., 137., 94., WHITE);
            self.cue(words("choices", 10), 42., 45.2, 137., 78., WHITE);
            self.dim(1. - fade(u, 0., 18., 0.24))
        }
    }
}
