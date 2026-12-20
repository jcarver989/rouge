use crate::art::{Font::Code, RED, Stage, WHITE, rect, unit};
use crate::{FPS, Film, STARTS};
use rouge::prelude::*;

pub const LAST: u32 = 193 * FPS + FPS / 2 - 1;
const LEFT: f32 = 146.;
const RIGHT: f32 = 1110.;

pub(super) fn marker(frame: u32) -> f32 {
    LEFT + (RIGHT - LEFT) * frame as f32 / LAST as f32
}

impl Film {
    pub fn scrub(&self, frame: Signal<u32>) -> impl View + use<> {
        Theme::provide(UiPalette::dark());
        let assets = self.assets.clone();
        let seek =
            move |x| frame.set_if_changed((unit(x, LEFT, RIGHT) * LAST as f32).round() as u32);
        let track = div()
            .absolute()
            .top(720.)
            .w(1280.)
            .h(64.)
            .bg(Color::rgb(0x1d1d20))
            .test_id("timeline")
            .cursor(Cursor::Pointer)
            .on_pointer_down(move |e| {
                if e.button == PointerButton::Primary {
                    seek(e.local().x);
                }
            })
            .on_drag(move |e| {
                seek(e.local_position.x);
            })
            .child(
                canvas(move |p| {
                    let n = frame.get();
                    let mut s = Stage {
                        p,
                        assets: &assets,
                        t: n as f32 / FPS as f32,
                    };
                    let x = marker(n);
                    let time = format!("{:02}:{:02}:{:02}", n / FPS / 60, n / FPS % 60, n % FPS);
                    s.label(&time, (24., 39.), 21., Code, 0., WHITE, 1.);
                    s.label(
                        &format!("FRAME {n:05}"),
                        (1256., 38.),
                        18.,
                        Code,
                        1.,
                        0xc5c5cc,
                        1.,
                    );
                    s.panel(rect(LEFT, 29., RIGHT - LEFT, 6.), 3., 0x54545b, 1., 0.);
                    s.panel(rect(LEFT, 29., x - LEFT, 6.), 3., RED, 1., 0.);
                    for &cue in STARTS.iter() {
                        s.panel(rect(marker(cue), 41., 1.5, 4.), 0., WHITE, 0.38, 0.);
                    }
                    s.dot((x, 32.), 9., WHITE, 1.);
                })
                .absolute()
                .inset(0.)
                .element(|d| d.pass_through()),
            );
        let size = window_size();
        let content = div()
            .absolute()
            .w(1280.)
            .h(784.)
            .left(move || (size.get().width - 1280.) / 2.)
            .top(move || (size.get().height - 784.) / 2.)
            .scale(move || (size.get().width / 1280.).min(size.get().height / 784.))
            .child(self.stage(frame).left(-320.).top(-180.).scale(2. / 3.))
            .child(track);
        div()
            .size_full()
            .bg(Color::BLACK)
            .overflow_hidden()
            .child(content)
    }
}
