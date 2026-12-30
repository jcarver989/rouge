use crate::common::{
    BLUE, CLEAR, Canvas, Draw, RED, TestResult, WHITE, faded_group, full, moved, quads, square,
};
use rouge_render::headless::assert_near;
use rouge_render::{Affine, Color, Corners, Rect};

const HOLE: Rect = Rect::new(8.0, 8.0, 48.0, 48.0);

#[test]
fn a_cutout_clears_what_is_beneath_it_and_nothing_drawn_after_it() -> TestResult {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let below = canvas.add(quads([full(Color::RED)]));
    let above = canvas.add(square(Color::BLUE));
    canvas.frame(&[Draw::new(below), Draw::cutout(HOLE), Draw::new(above)]);
    let image = canvas.image()?;
    assert_eq!(image.pixel(4, 4), RED, "outside");
    assert_eq!(image.pixel(8, 8), CLEAR, "the first pixel inside");
    assert_eq!(image.pixel(55, 55), CLEAR, "the last pixel inside");
    assert_eq!(image.pixel(56, 56), RED, "the first pixel past the end");
    assert_eq!(image.pixel(20, 20), BLUE, "later content covers the hole");
    Ok(())
}

#[test]
fn a_cutout_takes_rounded_corners_opacity_and_its_scissor() -> TestResult {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let styled = Draw {
        radii: Corners::all(16.0),
        opacity: 0.5,
        scissor: Some(Rect::new(0.0, 0.0, 40.0, 64.0)),
        ..Draw::cutout(HOLE)
    };
    canvas.frame(&[styled]);
    let image = canvas.image()?;
    assert_eq!(image.pixel(9, 9), WHITE, "the corner is kept");
    assert_near(image.pixel(32, 32), [128; 4], "half cleared");
    assert_eq!(image.pixel(41, 32), WHITE, "the scissor limits it");
    Ok(())
}

#[test]
fn a_cutout_inside_groups_clears_everything_beneath_them() -> TestResult {
    type Case = (&'static str, fn(Vec<Draw>) -> Draw, [u8; 4]);
    let cases: [Case; 4] = [
        ("plain", |draws| Draw::group(1, draws), CLEAR),
        ("faded", |draws| faded_group(1, draws), [128; 4]),
        (
            "nested",
            |draws| Draw::group(1, [Draw::group(2, draws)]),
            CLEAR,
        ),
        (
            "nested and faded",
            |draws| faded_group(1, [Draw::group(2, draws)]),
            [128; 4],
        ),
    ];
    for (label, group, expected) in cases {
        let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
        let content = canvas.add(quads([full(Color::BLACK)]));
        let frame = [group(vec![Draw::new(content), Draw::cutout(HOLE)])];
        for pass in ["drawn", "cached"] {
            canvas.frame(&frame);
            assert_near(
                canvas.image()?.pixel(32, 32),
                expected,
                &format!("{label}, {pass}"),
            );
        }
    }
    Ok(())
}

#[test]
fn a_moving_cutout_restores_what_it_leaves() -> TestResult {
    let hole = Rect::new(4.0, 4.0, 20.0, 20.0);
    Canvas::check_frames(
        64,
        1.5,
        Color::WHITE,
        [(0.0, 1.0), (7.0, 1.0), (7.5, 0.5), (12.0, 0.0), (3.0, 1.0)],
        |canvas| {
            let list = canvas.add(square(Color::RED));
            move |(y, opacity)| {
                let cutout = Draw {
                    transform: Affine::translate(0.0, y),
                    opacity,
                    ..Draw::cutout(hole)
                };
                vec![moved(list, 0.0, 0.0), cutout]
            }
        },
    )?;
    Ok(())
}

#[test]
fn a_moving_group_carries_its_cutout() -> TestResult {
    let hole = Rect::new(4.0, 4.0, 20.0, 20.0);
    Canvas::check_frames(64, 1.0, Color::WHITE, [0, 5, 9, 9, 2], |canvas| {
        let list = canvas.add(square(Color::RED));
        move |y| {
            let group = Draw::group(1, [Draw::new(list), Draw::cutout(hole)]);
            vec![Draw {
                transform: Affine::translate(0.0, y as f32),
                offset: Some((0, y)),
                ..group
            }]
        }
    })?;
    Ok(())
}
