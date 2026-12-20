use crate::art::{Font::*, *};
use crate::live::{exposure, time};
use crate::{ENDING, FPS, FRAMES, slogan};
use std::f32::consts::TAU;

fn reveal(i: usize) -> &'static str {
    words("reveal", i)
}
fn demo(i: usize) -> &'static str {
    words("demos", i)
}
impl Stage<'_> {
    pub fn background(&mut self, scene: usize) {
        match scene {
            0 => self.origin(),
            1 => self.fleet(),
            2 => self.ease(),
            3 | 14 => self.choices(scene == 14),
            4 | 16 => self.devices(scene == 16),
            5 => self.silicon(),
            7 => self.graph(0.),
            8 => self.connections(),
            9 => self.mission(),
            10 => {
                if self.t < 123.21 {
                    self.graph(0.)
                } else {
                    self.cue(reveal(15), 123.21, 125.72, 572., 113., WHITE)
                }
            }
            11 => self.reveal(),
            12 | 17 => self.chapter_card(scene == 17),
            22 => self.summit(),
            _ => {}
        }
    }
    pub fn foreground(&mut self, scene: usize, counters: &str) {
        let t = self.t;
        match scene {
            4 | 16 => self.device_titles(scene == 16),
            6 => self.gallery(),
            8 => self.prompt(),
            13 => self.declarative(),
            15 => self.agent(),
            18 => {
                self.title(demo(11), 162., 84., WHITE, 1.);
                let a = smooth(t, 162.65, 163.21);
                self.panel(rect(256., 947., 1408., 53.), 9., 0x161619, a, 0.);
                self.label(counters, (960., 987.), 38., Code, 0.5, GOLD, a);
                self.dim(1. - fade(t, 162., 166.5, 0.21))
            }
            19 => {
                let q = travel(t, 169.98, 171.);
                self.shade(406., 1110., 0.4 * (1. - q));
                let x = 944. + 272. * (exposure(t) + 2.) / 4.;
                self.pointer(
                    lerp((x * 1.5, 984.), (1436.25, 990.), q),
                    1.08,
                    smooth(t, 166.67, 166.95),
                );
                for (i, row) in demo(12).lines().enumerate() {
                    self.label(
                        row,
                        (107., 807. + i as f32 * 88.92),
                        76.,
                        Display,
                        0.,
                        WHITE,
                        fade(t, 166.29, 171., 0.22),
                    )
                }
                self.dim(1. - smooth(t, 166.5, 166.72))
            }
            20 => {
                self.shade(559., 115., 0.87);
                self.cue(demo(13), 170.78, 174., 159., 77., WHITE);
                self.pointer((1436.25, 990.), 1.08, 1.)
            }
            21 => {
                self.pointer(
                    (1.5 * (940. + 280. * time(t)), 990.),
                    1.06,
                    1. - smooth(t, 179.21, 179.51),
                );
                self.shade(559., 115., 0.87 * (1. - smooth(t, 179.08, 179.5)));
                self.cue(demo(14), 174.1, 179.38, 157., 86., WHITE);
                self.shade(544., 1043., 0.9 * smooth(t, 179.5, 180.49));
                self.cue(demo(15), 180.62, 183.47, 940., 78., WHITE);
                self.cue(demo(16), 183.47, 186., 940., 104., WHITE)
            }
            22 => self.shade(544., 1043., 0.9 * (1. - travel(t, 186., 186.94))),
            _ => {}
        }
    }
    fn origin(&mut self) {
        let t = self.t;
        self.panel(rect(0., 0., 1920., 1080.), 0., 0, 1., 0.);
        if t < 3. {
            let k = 1.055 - 0.055 * travel(t, 0., 2.85);
            self.title(
                words("origin", 0),
                540. + 67. * k,
                184. * k,
                WHITE,
                fade(t, 0., 2.86, 0.34),
            );
            return;
        }
        self.glow((960., 354.), 469., ICE, 0.063 * smooth(t, 3., 3.83));
        for (i, name) in ["orbit-0.png", "orbit-1.png", "orbit-2.png", "atom.png"]
            .into_iter()
            .enumerate()
        {
            let at = 3. + i as f32 * 0.69;
            self.plate(
                name,
                (960., 354.),
                526. + 40. * travel(t, 3., 7.97),
                smooth(t, at, at + 0.83),
            )
        }
        for i in 1..=2 {
            self.title(
                words("origin", i),
                642. + 115. * i as f32,
                98.,
                WHITE,
                smooth(t, 3.46, 3.76),
            )
        }
        self.dim(smooth(t, 7.79, 8.14));
    }
    fn silicon(&mut self) {
        let u = self.t - 51.;
        let label = |i| words("chart", i);
        if u < 5.25 {
            let (name, q, w, dx) = if u < 1.5 {
                let q = u / 1.5;
                ("silicon-macro.png", q, 2290. - 190. * q, 155. - 215. * q)
            } else if u < 3. {
                let q = (u - 1.5) / 1.5;
                ("silicon-close.png", q, 2520. - 304. * q, -250. + 255. * q)
            } else {
                let q = (u - 3.) / 2.25;
                ("silicon.png", q, 1939. + 441. * (1. - q).powi(2), 0.)
            };
            self.plate(name, (960. + dx, 540.), w, 1.);
            self.glow(
                (2470. * q - 315., 291. + 210. * q),
                540.,
                GOLD,
                0.155 * (q * TAU / 2.).sin(),
            );
            self.shade(510., 978., 1.);
            self.title(label(8), 982., 78., WHITE, 1.);
            self.dim(1. - fade(u, 0., 5.25, 0.26))
        } else if u < 9.75 {
            self.plate("atom.png", (960., 334.), 502., 1.);
            self.title(label(9), 739., 94., WHITE, 1.);
            self.title(label(10), 850., 94., WHITE, 1.);
            self.dim(1. - fade(u, 5.25, 9.75, 0.25))
        } else {
            self.cue(label(11), 60.75, 63., 572., 104., WHITE)
        }
    }
    fn connections(&mut self) {
        let q = travel(self.t, 90.71, 92.51);
        if q == 0. {
            return;
        }
        let a = smooth(q, 0.06, 0.91);
        let k = mix(1.64, 1., q);
        for (i, c) in COLORS.into_iter().enumerate() {
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let x = 960. - 640. * k * sign;
            for (j, name) in PACKAGES[i].iter().take(7).enumerate() {
                let y = 268. + (i / 2) as f32 * 197. + 25. * j as f32;
                let size = 20_f32.min(276. / width(name, 1., Code));
                self.label(
                    name,
                    (x - 14. * sign, y + 6.),
                    size,
                    Code,
                    (sign + 1.) / 2.,
                    c,
                    a,
                );
                self.dot((x, y), 3.3, c, a);
                for r in 0..5 {
                    let node = 600. + (2.3 * i as f32 + j as f32 * 0.34).sin() * 167.;
                    let waist = (y + node) / 2.
                        + (j as f32 * 0.7 + i as f32 * 2.37).cos() * 160.
                        + 16. * (r as f32 * 0.9).sin();
                    self.curve(
                        [
                            (x, y),
                            (x + sign * 110., y),
                            (x + sign * (74. + r as f32 * 16.), waist),
                            (960. - sign * 392., node),
                        ],
                        1.,
                        c,
                        0.23 * a,
                        1.45,
                    );
                }
            }
        }
    }
    fn prompt(&mut self) {
        let t = self.t;
        let a = fade(t, 84.25, 86.78, 0.3);
        let y = mix(816., 727., travel(t, 84., 87.));
        self.shade(581., 77., 0.95 * (1. - smooth(t, 86.71, 87.38)));
        self.cue(words("brief", 1), 83.75, 87.08, 184., 76., WHITE);
        self.dot((960., y), 22., 0xff6438, a);
        self.ring((960., y), 22., WHITE, a, 5.);
        self.line((960., y - 24.), (960., y - 85.), WHITE, a, 3.);
        self.panel(rect(840., y - 146., 240., 63.), 13., BLACK, 0.96 * a, 0.);
        self.title("Aoraki", y - 100., 43., WHITE, a);
        let a = fade(t, 87., 90.94, 0.21);
        if a > 0. {
            let s = words("brief", 0);
            let mut total = 0.;
            let beats: Vec<_> = s
                .char_indices()
                .map(|(i, ch)| {
                    total += if ch == ' ' {
                        2.16
                    } else {
                        0.91 + 0.34 * (i as f32 * 3.67).sin()
                    };
                    total
                })
                .collect();
            let count = beats.partition_point(|&b| b <= total * unit(t, 87.02, 88.74));
            let label = &s[..count];
            let bounds = rect(173., 809., 1574., 166.);
            self.panel(bounds, 39., 0x13161b, a * 0.98, 0.);
            self.panel(bounds, 39., WHITE, 0.39 * a, 2.);
            self.label(label, (233., 913.), 62., Body, 0., WHITE, a);
            if count < s.len() || (t - 88.74) % 0.9 < 0.41 {
                let x = 238. + width(label, 62., Body);
                self.line((x, 859.), (x, 922.), GOLD, a, 4.)
            }
            self.dot((1655., 892.), 48., WHITE, a);
            self.line((1655., 911.), (1655., 873.), BLACK, a, 6.);
            for x in [1636., 1674.] {
                self.line((x, 891.), (1655., 872.), BLACK, a, 6.)
            }
        }
        self.cue(words("brief", 2), 91.91, 96.1, 111., 77., WHITE);
        self.dim(1. - fade(t, 84., 96., 0.28))
    }
    fn mission(&mut self) {
        let u = self.t - 96.;
        if u < 6. {
            let a = smooth(u, 0.05, 0.45);
            let dy = 24. * (1. - travel(u, 0., 4.18));
            self.glow((960., 274.), 535., ICE, 0.046 * a);
            self.label(reveal(0), (701., 297. + dy), 61., Body, 1., WHITE, a);
            self.brand(995., 275. + dy, 536., a);
            self.label(",", (1266., 299. + dy), 65., Body, 0., WHITE, a);
            for (i, start) in [(1, 0.44), (2, 1.61), (3, 3.52)] {
                self.title(
                    reveal(i),
                    400. + 107. * i as f32 + dy,
                    85.,
                    if i == 3 { GOLD } else { WHITE },
                    smooth(u, start, start + 0.35),
                )
            }
            self.dim(smooth(u, 5.7, 6.))
        } else if u < 12.42 {
            let q = travel(u, 9.52, 9.96);
            let a = fade(u, 6., 12.42, 0.24);
            for (i, (old, word)) in reveal(4).lines().zip(["build", "software"]).enumerate() {
                let (size, y0, y1, at, c) = if i == 0 {
                    (98., 515., 500., 9.66, WHITE)
                } else {
                    (115., 621.47, 630., 10.29, GOLD)
                };
                let new = reveal(i + 5);
                let anchor = |s: &str, z| {
                    960. - width(s, z, Display) / 2.
                        + width(s.split(word).next().unwrap_or_default(), z, Display)
                };
                let x = mix(anchor(old, 91.), anchor(new, size), q);
                let y = mix(y0, y1, q);
                let z = mix(91., size, q);
                let intro = smooth(u, at, at + 0.33);
                self.label(word, (x, y), z, Display, 0., WHITE, a);
                self.label(word, (x, y), z, Display, 0., c, a * intro);
                for (row, sz, ink, level) in [
                    (old, 91., WHITE, 1. - smooth(u, 9.19, 9.54)),
                    (new, size, c, intro),
                ] {
                    if let Some((left, right)) = row.split_once(word) {
                        self.label(left, (x, y), sz, Display, 1., ink, a * level);
                        self.label(
                            right,
                            (x + width(word, z, Display), y),
                            sz,
                            Display,
                            0.,
                            ink,
                            a * level,
                        )
                    }
                }
            }
        } else {
            let q = travel(u, 17.3, 18.);
            let pos = lerp((960., 202.), (1510., 283.), q);
            for j in 1..26 {
                let ring = if j <= 6 { 1. } else { 2. };
                let start = 14.93 + (ring - 1.) * 1.28;
                let f = travel(u, start, start + 0.6) * (1. - q);
                let theta = TAU * j as f32 / if j <= 6 { 6. } else { 19. } + ring + 0.11 * u;
                let p = (
                    pos.0 + theta.cos() * ring * 134. * f,
                    pos.1 + theta.sin() * ring * 52. * f,
                );
                self.line(pos, p, GOLD, 0.135 * f, 1.8);
                self.dot(p, if j <= 6 { 6. } else { 4. }, GOLD, f)
            }
            let a = smooth(u, 12.49, 12.93);
            self.glow(pos, 92., GOLD, 0.32 * a);
            self.dot(pos, 10., GOLD, a);
            self.dot(pos, 4., WHITE, a);
            self.cue(reveal(7), 108.42, 114., 405., 93., WHITE);
            for (i, b, e) in [(8, 108.42, 111.05), (9, 111.05, 112.4), (10, 112.4, 114.)] {
                self.cue(reveal(i), b, e, 566., 118., GOLD)
            }
            self.cue(reveal(11), 108.42, 114., 708., 91., WHITE)
        }
    }
    fn reveal(&mut self) {
        let u = self.t - 126.;
        let s = travel(u, 0.884, 1.44);
        let land = travel(u, 4.32, 5.44);
        let settle = smooth(u, 5.32, 5.62);
        let w = mix(1515. + 418. * (1. - s), 174., land);
        let pos = lerp((960., 443. + 97. * (1. - s)), (1510., 167.), land);
        if u > 4.64 {
            self.graph(settle);
            self.dim(1. - smooth(u, 4.64, 5.39))
        }
        self.glow(pos, w * 0.48, RED, 0.067 * (1. - land) * s);
        let i = (u * 60.).round() as usize;
        if i <= 68 {
            self.plate(&format!("pull-{i:02}.png"), pos, w, smooth(u, 0., 0.12))
        } else {
            let names = [
                "enamel.png",
                "ruby-3.png",
                "ruby-2.png",
                "ruby-1.png",
                "ruby-0.png",
            ];
            let q = 4. * travel(u, 1.17, 4.24);
            let j = (q as usize).min(3);
            self.plate(names[j], pos, w, 1. - settle);
            self.plate(names[j + 1], pos, w, (q - j as f32) * (1. - settle))
        }
        self.cue(reveal(16), 127.13, 130.32, 880., 76., WHITE)
    }
    fn declarative(&mut self) {
        let u = self.t - 135.;
        self.cue(demo(0), 134.7, 138.26, 194., 93., WHITE);
        self.cue(demo(1), 138.26, 142.69, 194., 80., WHITE);
        for (i, at, y) in [(2, 0.41, 449.), (3, 1.36, 614.), (4, 2.08, 727.)] {
            let s = demo(i);
            let a = smooth(u, at, at + 0.29);
            if let Some((left, right)) = s.split_once("time") {
                let mut x = 110.;
                for (part, c) in [(left, 0xcdcbd0), ("time", ICE), (right, 0xcdcbd0)] {
                    self.label(part, (x, y), 56., Code, 0., c, a);
                    x += width(part, 56., Code)
                }
            }
        }
        for (j, (x, y, end)) in [(551., 596., 553.), (795., 709., 711.)]
            .into_iter()
            .enumerate()
        {
            for at in [3.88, 5.94] {
                let dt = u - at - 0.12 * j as f32;
                let a = fade(dt, 0., 1.22, 0.24);
                if a > 0. {
                    let tip = self.curve(
                        [(x, y), (x + 109., y), (904., end), (1017., end)],
                        travel(dt, 0., 0.69),
                        ICE,
                        0.65 * a,
                        2.4,
                    );
                    self.glow(tip, 36., ICE, 0.56 * a);
                    self.dot(tip, 4., WHITE, a)
                }
            }
        }
        let q = 1. - travel(u, 2.95, 3.8);
        self.pointer(
            (
                1031. + (32. + 280. * time(self.t)) * 740. / 344. - 129. * q,
                709. + 139. * q,
            ),
            1.21,
            fade(u, 2.94, 7.08, 0.22),
        );
        self.dim(1. - fade(u, 0., 7.5, 0.24))
    }
    fn agent(&mut self) {
        let u = self.t - 148.;
        self.title(demo(5), 137., 78., WHITE, 1.);
        self.title(demo(6), 230., 78., WHITE, 1.);
        self.label(demo(7), (125., 423.), 60., Display, 0., WHITE, 1.);
        for (i, y, box_, at, end) in [
            (8, 548., rect(1066., 665., 670., 93.), 0.92, 2.56),
            (9, 633., rect(1070., 492., 466., 137.), 2.32, 3.62),
        ] {
            let pulse = fade(u, at, end, 0.22);
            self.panel(rect(98., y - 57., 793., 82.), 13., ICE, 0.084 * pulse, 0.);
            self.panel(box_, 23., ICE, 0.9 * pulse, 3.);
            self.dot((78., y - 18.), 6., ICE, pulse);
            self.label(
                demo(i),
                (125., y),
                48.,
                Code,
                0.,
                ICE,
                smooth(u, 0.84, 1.09),
            )
        }
        let q = 1. - travel(u, 1.4, 2.22);
        self.pointer(
            (1401. - 247. * q, 709. - 124. * q),
            1.21 - 0.23 * fade(u, 2.18, 2.4, 0.08),
            fade(u, 1.21, 2.91, 0.16),
        );
        let a = smooth(u, 2.98, 3.2);
        let c = 0x99ecb8;
        self.line((132., 748.), (147., 763.), c, a, 6.);
        self.line((147., 763.), (177., 727.), c, a, 6.);
        self.label(demo(10), (203., 763.), 52., Display, 0., c, a);
        self.dim(1. - fade(u, 0., 5., 0.23))
    }
    fn summit(&mut self) {
        let t = self.t - 186.;
        let poster = self.t >= (FRAMES / FPS) as f32;
        if !poster && t >= 7.5 {
            self.panel(rect(0., 0., 1920., 1080.), 0., 0, 1., 0.);
            self.title(
                ENDING["reveal"].as_str().expect("reveal"),
                573.,
                112.,
                WHITE,
                fade(self.t, 194., 196.48, 0.32),
            );
            self.title(
                ENDING["demos"].as_str().expect("demos"),
                568.,
                86.,
                WHITE,
                fade(self.t, 196.48, 199.42, 0.32),
            );
            let a = smooth(self.t, 209.2, 209.68);
            self.label(
                ENDING["credit"].as_str().expect("production credit"),
                (960., 522.),
                49.,
                Body,
                0.5,
                0xe2e2e5,
                a,
            );
            self.label(
                ENDING["tools"].as_str().expect("tools"),
                (960., 595.),
                35.,
                Body,
                0.5,
                0xa5a5aa,
                a,
            );
            return;
        }
        let q = travel(t, 3.48, 5.28);
        let light = travel(t, 0., 2.2);
        let k = 0.8 * (1.1 + 0.036 * (1. - light));
        let ridge = 533. + 174. * (1. - q);
        let y = ridge - 820. * k;
        let pos = (960., y + 803. * k);
        self.plate("night.jpg", pos, 2400. * k, 1.);
        self.plate("light.jpg", pos, 2400. * k, 0.47 + 0.53 * light);
        self.title(
            words("chart", 16),
            y + k * (748. + 290. * (1. - q)),
            532. * k,
            BLACK,
            q,
        );
        self.plate("ridge.png", pos, 2400. * k, q);
        self.shade(ridge + 81., ridge + 527., 0.84);
        if poster {
            self.label(reveal(19), (960., 741.), 60., Body, 0.5, WHITE, 1.);
            self.brand(960., 1012., 276., 1.)
        } else {
            self.title(slogan(), 408., 94., BLACK, fade(t, 0.5, 3.48, 0.44));
            self.label(
                reveal(18),
                (960., 785.),
                43.,
                Code,
                0.5,
                WHITE,
                smooth(t, 4.78, 5.25),
            );
            self.panel(rect(0., 0., 1920., 1080.), 0., 0, smooth(t, 6.94, 7.5), 0.)
        }
    }
}
