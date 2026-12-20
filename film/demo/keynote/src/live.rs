use super::{Assets, Clock};
use crate::art::*;
use rouge::prelude::*;
use tide_canvas::{Camera, home, viewport, world};

fn driven<T: Copy + PartialEq + 'static>(
    clock: Clock,
    f: impl Fn(f32) -> T + 'static,
) -> Signal<T> {
    let v = signal(untrack(|| f(clock.time())));
    effect(move || {
        v.set_if_changed(f(clock.time()));
    });
    v
}
fn screen(size: Size, clock: Clock, pose: impl Fn(f32) -> (XY, f32, f32) + Copy + 'static) -> Div {
    let (w, h) = (size.width, size.height);
    div()
        .absolute()
        .w(w)
        .h(h)
        .left(-w / 2.)
        .top(-h / 2.)
        .layer()
        .overflow_hidden()
        .translate_x(move || pose(clock.time()).0.0)
        .translate_y(move || pose(clock.time()).0.1)
        .scale(move || pose(clock.time()).1 / w)
        .opacity(move || pose(clock.time()).2)
}
pub fn device_pose(i: usize, u: f32, rouge: bool) -> (XY, f32, f32) {
    let start = if rouge {
        0.55 + 0.93 * i as f32
    } else {
        0.82 + i as f32
    };
    let p = travel(u, start, start + 0.82);
    (
        (
            [385., 1126., 1682.][i] + 94. * (1. - p),
            503. + 47. * (1. - p),
        ),
        0.95 * (0.88 + 0.12 * p),
        smooth(u, start, start + 0.28),
    )
}
pub fn exposure(t: f32) -> f32 {
    let u = t - 167.15;
    -1.4 + 2.15 * smooth(u, 0., 1.7) - 0.55 * smooth(u, 1.7, 2.4) + 0.2 * smooth(u, 2.4, 2.9)
}
pub fn time(t: f32) -> f32 {
    match t {
        x if x < 142.5 => {
            0.0625 + 0.6475 * smooth(t, 138.86, 140.86) - 0.21 * smooth(t, 140.86, 141.76)
        }
        x if x < 153. => {
            if t < 150.29 {
                0.0625
            } else {
                0.5
            }
        }
        x if x < 159. => 0.0625 + 0.4375 * travel(t, 156.28, 158.28),
        _ => 0.0625 + 0.4975 * smooth(t, 174., 177.4) - 0.337 * smooth(t, 177.4, 179.25),
    }
}
fn camera(t: f32) -> Point {
    let tilt = if t < 96. {
        smooth(t, 86.33, 90.74)
    } else if t < 171. {
        0.
    } else {
        smooth(t, 171., 173.5)
    };
    let orbit = smooth(t, 180., 185.7);
    Point::new(
        -0.22 - 210. / 380. * (1. - tilt) + 496. / 380. * orbit,
        tilt * 344. / 360. + orbit / 360.,
    )
}
pub(super) fn fly(t: f32) -> Camera {
    let window = Size::new(1280., 720.);
    let view = viewport(window, false).size;
    let size = world();
    let from = home(window);
    let to = Camera::fitting(
        Rect {
            origin: Point::ZERO,
            size,
        },
        view,
        (view.width / size.width).min(view.height / size.height),
    );
    let start = if t < 75. { 66.24 } else { 162.87 };
    let zoom = mix(from.zoom.ln(), to.zoom.ln(), smooth(t, start, start + 2.16)).exp();
    let q = unit(zoom, from.zoom, to.zoom);
    Camera {
        zoom,
        offset: Point::new(
            mix(from.offset.x, to.offset.x, q),
            mix(from.offset.y, to.offset.y, q),
        ),
    }
}
pub fn mount(scene: usize, clock: Clock, assets: &Assets) -> Div {
    let mut stack = div().absolute().inset(0.);
    let full = Size::new(1280., 720.);
    match scene {
        6 => {
            let view = tide_canvas::with_camera(false, driven(clock, fly));
            let board = screen(full, clock, |t| {
                let k = 3.15 - 1.74 * travel(t, 65.38, 66.) - 0.41 * travel(t, 66., 66.91);
                ((960. - 44. * k, 540.), 1920. * k, fade(t, 65.38, 69., 0.56))
            })
            .child(view);
            stack = stack
                .child(super::gallery::photo(clock, assets))
                .child(board);
        }
        8 => {
            let terrain = daybreak::terrain(
                assets["relief"].clone(),
                signal(0.0625),
                driven(clock, camera),
                driven(clock, |t| {
                    let q = smooth(t, 84., 87.);
                    let span = 2624. / (3840. * mix(1.09, 1., q));
                    rect((1. - span) / 2., 148. * (1. - q) / 2160., span, span)
                }),
            );
            stack = stack.child(
                screen(full, clock, |t| {
                    let q = travel(t, 90.71, 92.51);
                    ((960., 540. + 95. * q), mix(1920., 800., q), 1.)
                })
                .rounded(Corners::all(25.))
                .mask(Mask::shape())
                .child(terrain),
            );
        }
        13 | 15 => {
            let time = driven(clock, time);
            let panel = daybreak::controls(time).bg(Color::rgb(0x191e25));
            stack = stack.child(
                screen(Size::new(344., 189.), clock, move |t| {
                    (
                        (1401., 575.),
                        740.,
                        if scene == 13 {
                            smooth(t, 137.14, 137.58)
                        } else {
                            1.
                        },
                    )
                })
                .child(panel),
            );
        }
        16 => {
            let shared = driven(clock, time);
            for (i, (w, h, ox, oy, width)) in [
                (1000., 700., 0., 37., 624.),
                (1280., 720., 0., 12., 660.),
                (430., 900., 0., 14., 266.),
            ]
            .into_iter()
            .enumerate()
            {
                let view = daybreak::terrain(
                    assets["relief"].clone(),
                    shared,
                    signal(Point::new(-0.22, 0.955)),
                    signal(rect(0., 0., 1., 1.)),
                );
                stack = stack.child(
                    screen(Size::new(w, h), clock, move |t| {
                        let ((x, y), k, a) = device_pose(i, t - 153., true);
                        ((x + k * ox, y + k * oy), width * k, a)
                    })
                    .child(
                        div()
                            .absolute()
                            .inset(0.)
                            .rounded(Corners::all([24., 29., 64.][i]))
                            .mask(Mask::shape())
                            .child(view),
                    )
                    .child(daybreak::controls(shared).absolute().right(28.).bottom(28.)),
                );
            }
        }
        18 => {
            let view = tide_canvas::with_camera(false, driven(clock, fly));
            stack = stack.child(
                screen(full, clock, |_| ((960., 601.), 1420., 1.))
                    .rounded(Corners::all(17.))
                    .mask(Mask::shape())
                    .child(view),
            )
        }
        19..=22 => {
            if scene == 19 {
                let photo =
                    tide_photo::with_exposure(assets["photo"].clone(), driven(clock, exposure));
                stack = stack.child(screen(full, clock, |_| ((960., 540.), 1920., 1.)).child(photo))
            }
            let time = driven(clock, time);
            let zoom = |t| travel(t, 179.29, 180.95);
            let crop = driven(clock, move |t| {
                let r = travel(t, 182.16, 185.93);
                let w = 1920. + 1110. * zoom(t) + 690. * r;
                let span = 1920. / w;
                rect(
                    (1. - span) / 2. - 570. * r / w,
                    339. * r / (w * 9. / 16.),
                    span,
                    span,
                )
            });
            let terrain =
                daybreak::terrain(assets["relief"].clone(), time, driven(clock, camera), crop);
            stack = stack.child(
                screen(full, clock, |t| {
                    (
                        (960., 540.),
                        1920.,
                        travel(t, 169.98, 171.) * (1. - travel(t, 186., 186.94)),
                    )
                })
                .child(terrain)
                .child(
                    daybreak::controls(time)
                        .absolute()
                        .right(28.)
                        .bottom(28.)
                        .translate_x(move || 255. * zoom(clock.time()))
                        .translate_y(move || 345. * zoom(clock.time()))
                        .scale(move || 1. + 0.58 * zoom(clock.time())),
                ),
            );
        }
        _ => {}
    }
    stack
}
