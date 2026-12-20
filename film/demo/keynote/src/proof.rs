use crate::art::{Stage, WHITE, XY, fade, lerp, rect, smooth, travel};
use crate::scrub::marker;
use crate::{AssetError, FPS, Film};
use rouge::core::testing::TestUi;
use rouge::prelude::*;
use rouge::render::ImageQuad;
use rouge::widgets::testing::component_test;
use std::cell::RefCell;

const START: u32 = 199 * FPS + FPS / 2;
const END: u32 = 209 * FPS;
const SIGNATURE: u32 = 191 * FPS + FPS / 2;
const DEVICES: u32 = 156 * FPS + FPS / 4;

fn gesture(t: f32) -> (XY, bool) {
    let handle = (marker(SIGNATURE), 752.);
    let rewind = (marker(DEVICES), 752.);
    let phone = (1079.3, 497.);
    let point = if t < 1. {
        lerp((1170., 626.), handle, travel(t, 0.15, 0.94))
    } else if t < 3.55 {
        lerp(handle, rewind, smooth(t, 1.14, 3.35))
    } else if t < 4.6 {
        let q = travel(t, 3.66, 4.51);
        let (x, y) = lerp(rewind, phone, q);
        (x + 115. * q * (1. - q), y)
    } else {
        let x = phone.0 + 80. * smooth(t, 4.83, 6.06) - 84. * smooth(t, 6.31, 7.16)
            + 38. * smooth(t, 7.28, 8.04);
        lerp((x, phone.1), (1227., 468.), travel(t, 8.31, 8.78))
    };
    (point, (1.04..3.49).contains(&t) || (4.71..8.2).contains(&t))
}

struct Replay {
    ui: Option<TestUi>,
    next: u32,
    pressed: bool,
    runtime: Runtime,
}

impl Drop for Replay {
    fn drop(&mut self) {
        let _entered = self.runtime.enter();
        drop(self.ui.take());
    }
}

impl Replay {
    fn new(film: &Film) -> Self {
        let runtime = Runtime::new();
        let _entered = runtime.enter();
        let ui = component_test()
            .size(1280., 784.)
            .scale(3.)
            .build(|| film.scrub(signal(SIGNATURE)));
        Self {
            ui: Some(ui),
            next: 0,
            pressed: false,
            runtime,
        }
    }

    fn image(&mut self, frame: u32) -> Result<ImageData, AssetError> {
        let _entered = self.runtime.enter();
        let ui = self.ui.as_mut().expect("active scrub window");
        while self.next <= frame {
            let ((x, y), down) = gesture(self.next as f32 / FPS as f32);
            ui.pointer_moved(Point::new(x, y));
            if down != self.pressed {
                if down {
                    ui.pointer_down(PointerButton::Primary);
                } else {
                    ui.pointer_up(PointerButton::Primary);
                }
                self.pressed = down;
            }
            ui.advance(1. / FPS as f64);
            self.next += 1;
        }
        let image = ui.render()?;
        Ok(ImageData::premultiplied_rgba8(
            image.width,
            image.height,
            image.pixels,
        )?)
    }
}

impl Film {
    pub(super) fn proof(&self, frame: Signal<u32>) -> impl View + use<> {
        let film = self.clone();
        let active = memo(move || (START..END).contains(&frame.get()));
        dynamic(move || {
            let host = div().absolute().inset(0.).pass_through();
            if !active.get() {
                return host;
            }
            let film = film.clone();
            let replay = RefCell::new(Replay::new(&film));
            host.child(
                canvas(move |p| {
                    let i = frame.get().saturating_sub(START);
                    let mut replay = replay.borrow_mut();
                    if i + 1 < replay.next {
                        *replay = Replay::new(&film);
                    }
                    let image = replay.image(i).expect("render scrub window");
                    let mut stage = Stage {
                        p,
                        assets: &film.assets,
                        t: i as f32 / FPS as f32,
                    };
                    stage.window(image);
                })
                .absolute()
                .inset(0.)
                .element(|d| d.pass_through()),
            )
        })
    }
}

impl Stage<'_> {
    fn window(&mut self, image: ImageData) {
        let t = self.t;
        let focus = travel(t, 3.58, 4.95);
        let k = 1.12 + 0.12 * focus - 0.04 * (1. - travel(t, 0., 0.7));
        let x = 960. - 640. * k;
        let y = 540. - 376. * k;
        let w = 1280. * k;
        let r = 15. * k;
        let full = rect(x, y - 32. * k, w, 816. * k);
        self.panel(rect(0., 0., 1920., 1080.), 0., 0x111119, 1., 0.);
        self.glow((1850., 50.), 1300., 0xe67a59, 0.32);
        self.glow((0., 1090.), 1300., 0x526391, 0.48);
        self.panel(
            rect(
                x - 10.,
                full.origin.y + 10.,
                w + 20.,
                full.size.height + 13.,
            ),
            r + 10.,
            0,
            0.16,
            0.,
        );
        self.image("titlebar", rect(x, full.origin.y, w, 32. * k), 0., 1.);
        let mut content = ImageQuad::new(rect(x, y, w, 784. * k), image);
        content.corner_radii = Corners {
            bottom_left: r,
            bottom_right: r,
            ..Corners::ZERO
        };
        self.p.image_quad(content);
        self.panel(full, r, WHITE, 0.22, 1.);
        let ((cx, cy), pressed) = gesture(t);
        let point = (x + cx * k, y + cy * k);
        if pressed {
            self.ring(point, 17., WHITE, 0.65, 2.);
        }
        self.pointer(
            point,
            if pressed { 0.78 } else { 0.95 },
            smooth(t, 0.18, 0.52),
        );
        self.panel(
            rect(0., 0., 1920., 1080.),
            0.,
            0,
            1. - fade(t, 0., 9.5, 0.44),
            0.,
        );
    }
}
