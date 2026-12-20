use crate::art::{Font::*, *};
use crate::live::device_pose;
use rouge::render::ImageQuad;
use std::f32::consts::PI;
fn cloud(i: usize) -> &'static str {
    words("cloud", i)
}
impl Stage<'_> {
    fn trips(&mut self, center: XY, k: f32, a: f32) {
        let at = |x: f32, y: f32| (center.0 + (x - 360.) * k, center.1 + (y - 228.) * k);
        let area = |x, y, w, h| {
            let (x, y) = at(x, y);
            rect(x, y, w * k, h * k)
        };
        let orange = 0xff9455;
        self.panel(area(0., 0., 720., 456.), 15. * k, 0x15181e, a, 0.);
        self.panel(area(0., 42., 172., 414.), 9. * k, 0x202329, a, 0.);
        self.label("Waypoints", at(28., 88.), 21. * k, Display, 0., WHITE, a);
        for (i, s) in [
            cloud(4),
            "Saved places",
            "Photos",
            "New Zealand",
            "Dolomites",
            "Patagonia",
        ]
        .into_iter()
        .enumerate()
        {
            let y = 144. + 37. * i as f32 + if i >= 3 { 60. } else { 0. };
            if i == 0 {
                self.panel(area(12., y - 20., 146., 31.), 7. * k, WHITE, 0.11 * a, 0.)
            }
            self.dot(
                at(31., y - 5.),
                5. * k,
                orange,
                if i == 0 { a } else { 0.5 * a },
            );
            self.label(s, at(48., y), 15. * k, Body, 0., WHITE, a)
        }
        let mut photo = ImageQuad::new(
            area(192., 62., 508., 205.),
            self.assets["light.jpg"].clone(),
        );
        photo.source = rect(0., 0.168, 1., 0.604);
        photo.corner_radii = rouge::core::Corners::all(12. * k);
        photo.tint = color(0xffffff, a);
        self.p.image_quad(photo);
        self.label("Aoraki", at(213., 216.), 47. * k, Display, 0., WHITE, a);
        self.label(cloud(5), at(216., 243.), 16. * k, Body, 0., WHITE, a);
        self.label("Itinerary", at(196., 308.), 24. * k, Display, 0., WHITE, a);
        self.panel(area(606., 283., 93., 31.), 16. * k, orange, a, 0.);
        self.label(
            "+ Add stop",
            at(651., 303.),
            14. * k,
            Display,
            0.5,
            BLACK,
            a,
        );
        for (i, (name, time)) in [(6, "5:30 AM"), (8, "6:40 AM"), (7, "9:15 AM")]
            .into_iter()
            .enumerate()
        {
            let y = 349. + i as f32 * 39.;
            self.dot(at(203., y - 6.), 5. * k, orange, a);
            self.label(cloud(name), at(222., y), 16. * k, Body, 0., WHITE, a);
            self.label(time, at(694., y), 15. * k, Body, 1., WHITE, 0.71 * a)
        }
    }
    pub fn fleet(&mut self) {
        let t = self.t;
        let k = 1.98 * 0.094_f32.powf(travel(t, 12.14, 15.44));
        let fold = travel(t, 16.65, 17.99);
        let entry = smooth(t, 12.28, 13.29);
        for j in -6_i32..=6 {
            for i in -7_i32..=7 {
                let center = i == 0 && j == 0;
                let id = (i * 37 + j * 53).unsigned_abs() as usize;
                let k = if center {
                    k
                } else {
                    k / (1. + (id as f32 * 17.2).sin() * 0.053 * k)
                };
                let x = 960. + k * (758. * i as f32 + 379. * j.rem_euclid(2) as f32);
                let y = 540. + 490. * k * j as f32;
                if (x - 960.).abs() > 960. + 415. * k || (y - 540.).abs() > 540. + 262. * k {
                    continue;
                }
                let q = travel(fold, 0.09 * (id % 4) as f32, 0.78 + 0.1 * (id % 3) as f32);
                let s = k * (1. - q);
                let a = if center { 1. } else { entry } * (1. - q * 0.5);
                let c = COLORS[id % 8];
                let area = |l: f32, b: f32, w: f32, h: f32| {
                    rect(x + (l - 360.) * s, y + (b - 228.) * s, w * s, h * s)
                };
                if s > 0.005 && a > 0. {
                    if center {
                        self.trips((x, y), s, a)
                    } else {
                        self.panel(
                            area(0., 0., 720., 456.),
                            16. * s,
                            if id.is_multiple_of(5) {
                                0xb8b8b8
                            } else {
                                0x181c24
                            },
                            a,
                            0.,
                        );
                        self.panel(area(0., 42., 139., 414.), 9. * s, 0x20232e, a, 0.);
                        for r in 0..10 {
                            self.panel(
                                area(
                                    21.,
                                    72. + r as f32 * 34.,
                                    if r % 3 == 0 { 84. } else { 55. },
                                    8.,
                                ),
                                3. * s,
                                WHITE,
                                a * 0.35,
                                0.,
                            )
                        }
                        match id % 4 {
                            0 => {
                                for n in 0..14 {
                                    let h =
                                        44. + 230. * (n as f32 * 0.53 + t + id as f32).sin().abs();
                                    self.panel(
                                        area(166. + n as f32 * 38., 396. - h, 31., h),
                                        6. * s,
                                        c,
                                        a * 0.84,
                                        0.,
                                    )
                                }
                            }
                            1 => {
                                self.image(
                                    if id.is_multiple_of(3) {
                                        "night.jpg"
                                    } else {
                                        "light.jpg"
                                    },
                                    area(161., 65., 537., 256.),
                                    10. * s,
                                    a,
                                );
                                for r in 0..3 {
                                    self.panel(
                                        area(
                                            165.,
                                            345. + r as f32 * 28.,
                                            482. - 62. * r as f32,
                                            10.,
                                        ),
                                        3. * s,
                                        WHITE,
                                        a * 0.44,
                                        0.,
                                    )
                                }
                            }
                            2 => {
                                for n in 0..18 {
                                    let left = 164. + (n % 6) as f32 * 89.;
                                    let top = 75. + (n / 6) as f32 * 117.;
                                    self.panel(
                                        area(left, top, 81., 89.),
                                        6. * s,
                                        COLORS[(id + n) % 8],
                                        a * 0.69,
                                        0.,
                                    );
                                    self.panel(
                                        area(left, top + 95., 60., 6.),
                                        2. * s,
                                        WHITE,
                                        a * 0.58,
                                        0.,
                                    )
                                }
                            }
                            _ => {
                                for r in 0..19 {
                                    let f = (r as f32 * 16.4 + id as f32).sin();
                                    self.panel(
                                        area(
                                            173. + (r % 3) as f32 * 27.,
                                            68. + r as f32 * 19.,
                                            245. + 174. * f,
                                            6.,
                                        ),
                                        3. * s,
                                        COLORS[(id + r) % 8],
                                        0.72 * a,
                                        0.,
                                    )
                                }
                            }
                        }
                    }
                    self.panel(area(0., 0., 720., 42.), 11. * s, 0x282b32, a, 0.);
                    for (l, c) in [(20., 0xff7164), (38., 0xf6c454), (56., 0x65d583)] {
                        self.dot((x + (l - 360.) * s, y - 207. * s), 5. * s, c, a)
                    }
                    self.panel(area(180., 9., 360., 24.), 6. * s, BLACK, 0.5 * a, 0.);
                    if center {
                        self.label(cloud(3), (x, y - 202. * s), 14. * s, Body, 0.5, WHITE, a)
                    }
                }
                let z = travel(fold, 0.34 + 0.035 * (id % 6) as f32, 1.);
                self.dot(
                    (
                        mix(x, 1640., z),
                        mix(y, 633., z) + (z * PI).sin() * (id as f32).cos() * 123.,
                    ),
                    5. - 3. * z,
                    ICE,
                    q * (1. - z),
                );
            }
        }
        let focus = fade(t, 8.78, 17.22, 0.56);
        self.dim(0.55 * focus);
        self.glow((960., 541.), 1244., BLACK, 0.98 * focus);
        self.cue(cloud(0), 9., 12., 507., 111., WHITE);
        self.cue(cloud(1), 12., 16.83, 507., 108., WHITE);
        self.axes(633., 0., smooth(t, 17.35, 18.));
        self.glow((1640., 633.), 167., ICE, fold * 0.31);
        self.dot((1640., 633.), 10., ICE, fold);
    }
    pub fn devices(&mut self, rouge: bool) {
        let u = self.t - if rouge { 153. } else { 45. };
        if rouge {
            self.title(cloud(9), 156., 98., WHITE, 1.)
        } else {
            self.cue(cloud(10), 44.7, 49.25, 156., 91., WHITE);
            self.cue(cloud(11), 49.25, 51.3, 156., 94., WHITE)
        }
        for i in 0..3 {
            let ((x, y), k, a) = device_pose(i, u, rouge);
            if a <= 0. {
                continue;
            }
            let at = |dx, dy| (x + dx * k, y + dy * k);
            let area = |l, t, w, h| rect(x + l * k, y + t * k, w * k, h * k);
            match i {
                0 => {
                    let dy = if rouge { 0. } else { 35.5 };
                    let bounds = area(-312., -220. + dy, 624., 472. - 2. * dy);
                    self.panel(bounds, 19. * k, 0x252832, a, 0.);
                    if !rouge {
                        self.trips(at(0., 37.), 624. / 720. * k, a)
                    }
                    for (j, c) in [0xff7164, 0xf6c454, 0x65d583].into_iter().enumerate() {
                        self.dot(at(-284. + j as f32 * 22., -199. + dy), 6. * k, c, a)
                    }
                    self.panel(
                        area(-141., -211. + dy, 282., 24.),
                        8. * k,
                        BLACK,
                        0.49 * a,
                        0.,
                    );
                    self.label(
                        cloud(if rouge { 2 } else { 3 }),
                        at(0., -194. + dy),
                        15. * k,
                        Body,
                        0.5,
                        WHITE,
                        a,
                    );
                    self.panel(bounds, 19. * k, WHITE, 0.29 * a, 2.)
                }
                1 => {
                    self.plate("notebook.png", at(0., 15.), 840. * k, a);
                    if !rouge {
                        self.trips(at(0., 2.), 636. / 720. * k, a)
                    }
                }
                _ => {
                    self.plate("phone.png", at(0., 14.), 320. * k, a);
                    if !rouge {
                        self.panel(area(-133., -269., 266., 566.), 41. * k, 0x15181e, a, 0.);
                        self.label(cloud(4), at(-113., -176.), 30. * k, Display, 0., WHITE, a);
                        self.image("light.jpg", area(-116., -149., 232., 160.), 10. * k, a);
                        self.label("Aoraki", at(-115., 56.), 30. * k, Display, 0., WHITE, a);
                        self.label(cloud(5), at(-114., 83.), 15. * k, Body, 0., WHITE, a);
                        for (j, index) in [6, 8, 7].into_iter().enumerate() {
                            let y = 135. + 42. * j as f32;
                            self.dot(at(-106., y - 6.), 5., 0xff9455, a);
                            self.label(cloud(index), at(-86., y), 17. * k, Display, 0., WHITE, a)
                        }
                    }
                }
            }
        }
    }
    pub fn device_titles(&mut self, rouge: bool) {
        let u = self.t - if rouge { 153. } else { 45. };
        for (i, (title, react, target)) in [(13, 12, 14), (15, 16, 17), (18, 19, 20)]
            .into_iter()
            .enumerate()
        {
            let ((x, y), k, a) = device_pose(i, u, rouge);
            let x0 = [385., 1126., 1682.][i];
            self.label(cloud(title), (x0, 875.), 62., Display, 0.5, WHITE, a);
            self.label(
                cloud(if rouge { target } else { react }),
                (x0, 944.),
                if rouge { 39. } else { 47. },
                Body,
                0.5,
                if rouge { GOLD } else { ICE },
                a,
            );
            if i == 2 {
                self.panel(
                    rect(x - 37. * k, y - 261. * k, 74. * k, 17. * k),
                    9.,
                    0,
                    a,
                    0.,
                );
                self.label(
                    "9:41",
                    (x - 80. * k, y - 247. * k),
                    13. * k,
                    Display,
                    0.5,
                    WHITE,
                    a,
                );
                self.panel(
                    rect(x - 38. * k, y + 284. * k, 76. * k, 3. * k),
                    2.,
                    WHITE,
                    a,
                    0.,
                );
                if rouge {
                    self.label(cloud(21), (960., 1024.), 34., Body, 0.5, WHITE, a)
                }
            }
        }
        self.dim(1. - fade(u, 0., 6., 0.24))
    }
}
