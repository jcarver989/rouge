use crate::common::{
    BLACK, BLUE, CLEAR, Canvas, Draw, GREEN, RED, WHITE, backdrop, full, quads, render_layers,
    render_layers_on, split_scene,
};
use rouge_render::headless::{Image, assert_near};
use rouge_render::testing::{Pattern, TestSurface};
use rouge_render::{
    Affine, AlphaMode, Atlas, Blur, Color, Command, Corners, DrawList, DrawLists, Edges,
    EffectDraw, Glass, GpuError, Group, ImageData, ImageQuad, Inputs, LayerDraw, ListKey, Node,
    Origin, Pixels, Point, Quad, Rect, ShaderEffect, Shadow, Sprite, SurfaceDraw, Trim, Warmup,
    blur_reach,
};
use std::error::Error;
use std::f32::consts::FRAC_PI_4;
use std::iter::repeat_n;
use std::mem::replace;

#[test]
fn solid_quad_fills_exactly_its_bounds() -> Result<(), GpuError> {
    let list = quads([Quad::new(Rect::new(10.0, 20.0, 30.0, 40.0), Color::RED)]);
    let img = render(1.0, 100, Color::TRANSPARENT, list)?;
    assert_near(img.pixel(10, 20), RED, "top-left inside");
    assert_near(img.pixel(39, 59), RED, "bottom-right inside");
    assert_near(img.pixel(25, 40), RED, "center");
    assert_near(img.pixel(9, 20), CLEAR, "left of quad");
    assert_near(img.pixel(10, 19), CLEAR, "above quad");
    assert_near(img.pixel(40, 59), CLEAR, "right of quad");
    assert_near(img.pixel(39, 60), CLEAR, "below quad");
    Ok(())
}

#[test]
fn scale_factor_maps_logical_to_device_pixels() -> Result<(), GpuError> {
    let list = quads([Quad::new(Rect::new(10.0, 10.0, 20.0, 20.0), Color::RED)]);
    let img = render(2.0, 100, Color::WHITE, list)?;
    assert_near(img.pixel(20, 20), RED, "device origin is doubled");
    assert_near(img.pixel(59, 59), RED, "device extent is doubled");
    assert_near(img.pixel(19, 19), WHITE, "outside");
    assert_near(img.pixel(60, 60), WHITE, "outside");
    Ok(())
}

#[test]
fn stacked_quads_meet_without_seams_at_fractional_scales() -> Result<(), GpuError> {
    let row = |index: u8, clipped: bool| {
        let bounds = Rect::new(0.0, f32::from(index) * 20.0, 100.0, 20.0);
        Quad {
            clip: if clipped { bounds } else { Rect::EVERYTHING },
            ..Quad::new(bounds, Color::RED)
        }
    };
    for clipped in [false, true] {
        let img = render(
            1.875,
            160,
            Color::BLACK,
            quads((0..4).map(|index| row(index, clipped))),
        )?;
        for y in 0..150 {
            assert_near(
                img.pixel(10, y),
                RED,
                &format!("row pixel {y}, clipped: {clipped}"),
            );
        }
        assert_near(img.pixel(10, 150), [0, 0, 0, 255], "below the last row");
    }
    Ok(())
}

#[test]
fn translated_clipped_rows_share_device_pixel_edges() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(100, 1.0, Color::BLACK)?;
    let list = canvas.add(quads((0_u8..4).map(|index| {
        let bounds = Rect::new(0.0, f32::from(index) * 10.0, 20.0, 10.0);
        Quad {
            clip: bounds,
            ..Quad::new(bounds, Color::RED)
        }
    })));
    for (transform, bottom) in [(Affine::IDENTITY, 41), (Affine::scale(1.0, 2.0), 81)] {
        let mut layer = Draw::new(list);
        layer.transform = transform.then(&Affine::translate(0.0, 0.5));
        canvas.frame(&[layer]);
        let image = canvas.image()?;
        assert_eq!(image.pixel(10, 0), [0, 0, 0, 255]);
        for y in 1..bottom {
            assert_eq!(image.pixel(10, y), RED, "y={y}, transform={transform:?}");
        }
        assert_eq!(image.pixel(10, bottom), [0, 0, 0, 255]);
    }
    Ok(())
}

#[test]
fn rounded_corners_are_cut_and_antialiased() -> Result<(), GpuError> {
    let list = quads([Quad {
        corner_radii: Corners::all(50.0),
        ..full(Color::RED)
    }]);
    let img = render(1.0, 100, Color::TRANSPARENT, list)?;
    assert_near(img.pixel(50, 50), RED, "center of circle");
    assert_near(img.pixel(2, 2), CLEAR, "outside the rounded corner");
    assert_near(img.pixel(97, 97), CLEAR, "outside the opposite corner");
    assert_near(img.pixel(50, 0), RED, "top of circle");
    let partial = (0..50).any(|i| (17..240).contains(&img.pixel(i, i)[3]));
    assert!(partial, "expected an antialiased edge pixel");
    Ok(())
}

#[test]
fn per_corner_radii_are_independent() -> Result<(), GpuError> {
    let corner_radii = Corners {
        top_left: 40.0,
        ..Corners::ZERO
    };
    let img = render(
        1.0,
        100,
        Color::TRANSPARENT,
        quads([Quad {
            corner_radii,
            ..full(Color::RED)
        }]),
    )?;
    assert_near(img.pixel(3, 3), CLEAR, "rounded top-left");
    assert_near(img.pixel(96, 3), RED, "square top-right");
    assert_near(img.pixel(96, 96), RED, "square bottom-right");
    assert_near(img.pixel(3, 96), RED, "square bottom-left");
    Ok(())
}

#[test]
fn border_is_drawn_inside_bounds_with_per_side_widths() -> Result<(), GpuError> {
    let list = quads([Quad {
        border_color: Color::BLUE,
        border_widths: Edges {
            top: 10.0,
            right: 0.0,
            bottom: 4.0,
            left: 20.0,
        },
        ..full(Color::RED)
    }]);
    let img = render(1.0, 100, Color::TRANSPARENT, list)?;
    assert_near(img.pixel(50, 5), BLUE, "top border");
    assert_near(img.pixel(50, 12), RED, "just below top border");
    assert_near(img.pixel(10, 50), BLUE, "left border");
    assert_near(img.pixel(22, 50), RED, "just right of left border");
    assert_near(img.pixel(97, 50), RED, "no right border");
    assert_near(img.pixel(50, 97), BLUE, "bottom border");
    assert_near(img.pixel(50, 94), RED, "just above bottom border");
    Ok(())
}

#[test]
fn hairline_borders_are_whole_device_pixels_wherever_they_sit() -> Result<(), GpuError> {
    let boxed = |top: f32| Quad {
        border_color: Color::BLUE,
        border_widths: Edges {
            top: 1.0,
            ..Edges::ZERO
        },
        ..Quad::new(Rect::new(0.0, top, 100.0, 10.0), Color::RED)
    };
    let img = render(
        1.875,
        160,
        Color::BLACK,
        quads([0.0, 12.0, 24.0, 36.0, 48.0].map(boxed)),
    )?;
    assert_eq!(
        runs(column(&img), BLUE),
        vec![2; 5],
        "every border is 2 device pixels"
    );
    Ok(())
}

#[test]
fn lines_are_whole_device_pixels_wherever_they_sit() -> Result<(), GpuError> {
    let offsets = [0.0, 4.0, 8.0, 12.0, 16.0];
    let horizontal = offsets.map(|y| Quad::line(Rect::new(0.0, y, 100.0, 1.0), Color::BLUE));
    let vertical = offsets.map(|x| Quad::line(Rect::new(x, 0.0, 1.0, 100.0), Color::BLUE));
    let img = render(1.875, 160, Color::BLACK, quads(horizontal))?;
    assert_eq!(runs(column(&img), BLUE), vec![2; 5], "horizontal lines");
    let img = render(1.875, 160, Color::BLACK, quads(vertical))?;
    assert_eq!(runs(row(&img), BLUE), vec![2; 5], "vertical lines");
    Ok(())
}

#[test]
fn quads_keep_their_device_size_wherever_they_sit() -> Result<(), GpuError> {
    let strip = |top: f32| Quad::new(Rect::new(0.0, top, 100.0, 8.0), Color::RED);
    let img = render(
        1.875,
        160,
        Color::BLACK,
        quads([4.0, 16.0, 28.0, 40.0].map(strip)),
    )?;
    assert_eq!(
        runs(column(&img), RED),
        vec![15; 4],
        "8 logical pixels are 15 device pixels"
    );
    Ok(())
}

#[test]
fn translucent_quads_blend_in_gamma_space() -> Result<(), GpuError> {
    let list = quads([Quad::new(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Color::BLACK.with_alpha(0.5),
    )]);
    let img = render(1.0, 10, Color::WHITE, list)?;
    assert_near(
        img.pixel(5, 5),
        [128, 128, 128, 255],
        "mid-gray as in CSS, not linear-light 188",
    );
    Ok(())
}

#[test]
fn clip_rect_limits_drawing() -> Result<(), GpuError> {
    let list = quads([Quad {
        clip: Rect::new(20.0, 30.0, 10.0, 10.0),
        ..full(Color::RED)
    }]);
    let img = render(1.0, 100, Color::TRANSPARENT, list)?;
    assert_near(img.pixel(20, 30), RED, "inside clip");
    assert_near(img.pixel(29, 39), RED, "inside clip");
    assert_near(img.pixel(19, 30), CLEAR, "outside clip");
    assert_near(img.pixel(30, 39), CLEAR, "outside clip");
    Ok(())
}

#[test]
fn later_primitives_draw_on_top_across_kinds() -> Result<(), GpuError> {
    let bounds = Rect::new(0.0, 0.0, 10.0, 10.0);
    let mut list = quads([Quad::new(bounds, Color::RED)]);
    list.push_shadow(Shadow::new(bounds, Color::BLACK, 0.0));
    list.push_quad(Quad::new(Rect::new(0.0, 0.0, 5.0, 10.0), Color::BLUE));
    let img = render(1.0, 10, Color::TRANSPARENT, list)?;
    assert_near(img.pixel(2, 5), BLUE, "last quad wins");
    assert_near(
        img.pixel(7, 5),
        [0, 0, 0, 255],
        "the shadow covers the first quad",
    );
    Ok(())
}

#[test]
fn shadow_is_soft_and_falls_off_with_distance() -> Result<(), GpuError> {
    let mut list = DrawList::new();
    list.push_shadow(Shadow {
        corner_radii: Corners::all(4.0),
        ..Shadow::new(Rect::new(40.0, 40.0, 40.0, 40.0), Color::BLACK, 16.0)
    });
    let img = render(1.0, 120, Color::TRANSPARENT, list)?;
    let alpha = |x, y| img.pixel(x, y)[3];
    assert!(
        alpha(60, 60) > 200,
        "dense in the middle, got {}",
        alpha(60, 60)
    );
    let edge = alpha(40, 60);
    assert!(
        (100..156).contains(&edge),
        "a Gaussian covers about half at the edge, got {edge}"
    );
    assert!(
        alpha(34, 60) < edge && alpha(34, 60) > alpha(26, 60),
        "monotonic falloff"
    );
    assert_eq!(alpha(5, 60), 0, "nothing far away");
    for (x, y) in [(79, 60), (60, 40), (60, 79)] {
        assert!(
            (i32::from(alpha(x, y)) - i32::from(edge)).abs() <= 12,
            "symmetry at {x},{y}"
        );
    }
    Ok(())
}

#[test]
fn alpha_sprites_are_tinted_and_pixel_exact() -> Result<(), Box<dyn Error>> {
    let draw = |scale| {
        let mut canvas = Canvas::new(16, scale, Color::WHITE)?;
        let atlas = canvas.atlas();
        atlas.insert(&ImageData::alpha8(40, 9, vec![255; 360])?)?;
        let mask = atlas.insert(&ImageData::alpha8(3, 2, vec![255, 128, 0, 0, 128, 255])?)?;
        let mut list = DrawList::new();
        list.push_sprite(Sprite {
            origin: Point::new(4.0, 6.0),
            clip: Rect::EVERYTHING,
            color: Color::RED,
            pixels: Pixels::Atlas(mask),
        });
        let key = canvas.add(list);
        canvas.frame(&[Draw::new(key)]);
        Ok::<_, Box<dyn Error>>(canvas.image()?)
    };
    let img = draw(1.0)?;
    assert_near(img.pixel(4, 6), RED, "full coverage");
    assert_near(
        img.pixel(5, 6),
        [255, 127, 127, 255],
        "half coverage over white",
    );
    assert_near(img.pixel(6, 6), WHITE, "no coverage");
    assert_near(img.pixel(4, 7), WHITE, "second row starts empty");
    assert_near(img.pixel(6, 7), RED, "second row ends full");
    assert_near(img.pixel(3, 6), WHITE, "left of the mask");
    assert_near(img.pixel(7, 7), WHITE, "right of the mask");
    assert_near(img.pixel(4, 8), WHITE, "below the mask");

    let img = draw(2.0)?;
    assert_near(img.pixel(8, 12), RED, "origin scaled");
    assert_near(img.pixel(10, 13), RED, "one texel per device pixel");
    assert_near(img.pixel(11, 13), WHITE, "not stretched");
    Ok(())
}

#[test]
fn sprites_respect_clip_and_atlas_updates_reach_the_gpu() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(8, 1.0, Color::WHITE)?;
    let first = canvas
        .atlas()
        .insert(&ImageData::alpha8(2, 2, vec![255; 4])?)?;
    let mut list = DrawList::new();
    list.push_sprite(Sprite {
        origin: Point::ZERO,
        clip: Rect::EVERYTHING,
        color: Color::RED,
        pixels: Pixels::Atlas(first),
    });
    let key = canvas.add(list);
    canvas.frame(&[Draw::new(key)]);

    let second = canvas
        .atlas()
        .insert(&ImageData::alpha8(4, 4, vec![255; 16])?)?;
    let list = canvas.list(key)?;
    list.clear();
    list.push_sprite(Sprite {
        origin: Point::ZERO,
        clip: Rect::new(0.0, 0.0, 2.0, 4.0),
        color: Color::BLUE,
        pixels: Pixels::Atlas(second),
    });
    let stats = canvas.frame(&[Draw::new(key)]);
    assert_eq!(stats.atlas_bytes_uploaded, 16, "only the new mask");
    let img = canvas.image()?;
    assert_near(
        img.pixel(1, 3),
        BLUE,
        "the mask added after the first frame was uploaded",
    );
    assert_near(img.pixel(2, 3), WHITE, "clipped");
    Ok(())
}

#[test]
fn sprites_draw_images_outside_the_atlas_texel_for_texel() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(8, 2.0, Color::WHITE)?;
    let image = ImageData::alpha8(3, 1, vec![255, 0, 255])?;
    let mut list = DrawList::new();
    list.push_sprite(Sprite {
        origin: Point::new(1.0, 1.0),
        clip: Rect::EVERYTHING,
        color: Color::RED,
        pixels: Pixels::Image(image),
    });
    let key = canvas.add(list);
    let stats = canvas.frame(&[Draw::new(key)]);
    let img = canvas.image()?;
    assert_near(img.pixel(2, 2), RED, "first texel");
    assert_near(img.pixel(3, 2), WHITE, "second texel is empty");
    assert_near(img.pixel(4, 2), RED, "third texel");
    assert_near(img.pixel(5, 2), WHITE, "not stretched by the scale");
    assert_eq!(stats.images, 1);
    Ok(())
}

#[test]
fn quads_join_the_batch_of_the_sprites_around_them() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(8, 1.0, Color::WHITE)?;
    let mask = canvas
        .atlas()
        .insert(&ImageData::alpha8(2, 2, vec![255; 4])?)?;
    let mut list = DrawList::new();
    list.push_quad(Quad::new(Rect::new(0.0, 4.0, 2.0, 2.0), Color::BLUE));
    for x in [0.0, 4.0] {
        list.push_sprite(Sprite {
            origin: Point::new(x, 0.0),
            clip: Rect::EVERYTHING,
            color: Color::RED,
            pixels: Pixels::Atlas(mask),
        });
        list.push_quad(Quad::new(Rect::new(x + 2.0, 0.0, 2.0, 2.0), Color::BLUE));
    }
    let key = canvas.add(list);
    let stats = canvas.frame(&[Draw::new(key)]);
    let img = canvas.image()?;
    assert_near(img.pixel(1, 5), BLUE, "a quad before any sprite");
    assert_near(img.pixel(5, 1), RED, "a sprite after a quad");
    assert_near(img.pixel(7, 1), BLUE, "a quad after a sprite");
    assert_eq!(stats.draw_calls, 1);
    Ok(())
}

#[test]
fn a_reset_atlas_grows_and_draws_only_what_was_packed_since() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(8, 1.0, Color::WHITE)?;
    let old = canvas
        .atlas()
        .insert(&ImageData::alpha8(4, 4, vec![255; 16])?)?;
    let key = canvas.add(sprite_list(Pixels::Atlas(old), Color::RED));
    canvas.frame(&[Draw::new(key)]);
    let before = canvas.memory().atlas;

    let filler = ImageData::alpha8(Atlas::MAX_IMAGE, Atlas::MAX_IMAGE, vec![255; 1 << 16])?;
    while canvas.atlas().insert(&filler).is_ok() {}
    canvas.atlas().reset();
    let new = canvas
        .atlas()
        .insert(&ImageData::alpha8(2, 2, vec![255; 4])?)?;
    assert_eq!(
        (new.x, new.y),
        (old.x, old.y),
        "the new mask reuses old space"
    );
    canvas
        .list(key)?
        .replace(sprite_list(Pixels::Atlas(new), Color::RED));
    canvas.frame(&[Draw::new(key)]);
    let img = canvas.image()?;
    assert_near(img.pixel(1, 1), RED, "the new mask is drawn");
    assert_near(img.pixel(3, 3), WHITE, "nothing of the old masks remains");
    assert_eq!(canvas.memory().atlas, before * 2, "a full atlas doubles");
    Ok(())
}

#[test]
fn color_sprites_keep_their_colors_and_take_only_the_alpha() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(8, 1.0, Color::WHITE)?;
    let blue = [0, 0, 255, 255];
    let mask = canvas
        .atlas()
        .insert(&ImageData::alpha8(2, 2, vec![255; 4])?)?;
    let emoji = canvas
        .atlas()
        .insert(&ImageData::rgba8(2, 2, blue.repeat(4))?)?;
    let mut list = sprite_list(Pixels::Atlas(mask), Color::RED);
    list.push_sprite(Sprite {
        origin: Point::new(2.0, 0.0),
        clip: Rect::EVERYTHING,
        color: Color::RED,
        pixels: Pixels::Atlas(emoji),
    });
    list.push_sprite(Sprite {
        origin: Point::new(4.0, 0.0),
        clip: Rect::EVERYTHING,
        color: Color::new(0.0, 0.0, 0.0, 0.5),
        pixels: Pixels::Atlas(emoji),
    });
    let key = canvas.add(list);
    let stats = canvas.frame(&[Draw::new(key)]);
    let img = canvas.image()?;
    assert_near(img.pixel(0, 0), RED, "an alpha sprite takes the color");
    assert_near(img.pixel(2, 0), BLUE, "a color sprite keeps its own colors");
    assert_near(
        img.pixel(4, 0),
        [127, 127, 255, 255],
        "a color sprite takes only the alpha",
    );
    assert_eq!(stats.draw_calls, 2, "each format is its own batch");
    Ok(())
}

#[test]
fn layer_transform_moves_scales_and_rotates_content() -> Result<(), GpuError> {
    let draw = |transform| {
        render_layers(100, |canvas| {
            vec![Draw {
                transform,
                ..Draw::new(canvas.add(square(Color::RED)))
            }]
        })
    };

    let moved = draw(Affine::translate(40.0, 30.0))?;
    assert_near(moved.pixel(50, 40), RED, "translated origin");
    assert_near(moved.pixel(69, 59), RED, "translated extent");
    assert_near(moved.pixel(15, 15), CLEAR, "old position is empty");
    assert_near(moved.pixel(70, 59), CLEAR, "exact edge is preserved");

    let center = Point::new(20.0, 20.0);
    let scaled = draw(Affine::scale(2.0, 2.0).about(center))?;
    assert_near(scaled.pixel(0, 0), RED, "grew to the corner");
    assert_near(scaled.pixel(39, 39), RED, "doubled extent");
    assert_near(scaled.pixel(40, 40), CLEAR, "but no further");

    let rotated = draw(Affine::rotate(FRAC_PI_4).about(center))?;
    assert_near(rotated.pixel(20, 20), RED, "center stays covered");
    assert_near(
        rotated.pixel(11, 11),
        CLEAR,
        "corners are cut off by a 45 degree turn",
    );
    assert_near(
        rotated.pixel(20, 8),
        RED,
        "the diamond's top point extends past the old edge",
    );
    let soft = (0..40).any(|x| (21..235).contains(&rotated.pixel(x, 14)[3]));
    assert!(soft, "rotated edges are antialiased");
    Ok(())
}

#[test]
fn layer_opacity_fades_content_and_layers_stack_in_order() -> Result<(), GpuError> {
    let img = render_layers(40, |canvas| {
        let faded = Draw {
            transform: Affine::translate(10.0, 0.0),
            opacity: 0.5,
            ..Draw::new(canvas.add(square(Color::BLUE)))
        };
        vec![Draw::new(canvas.add(square(Color::RED))), faded]
    })?;
    assert_near(img.pixel(12, 20), RED, "only the bottom layer");
    assert_near(
        img.pixel(25, 20),
        [127, 0, 127, 255],
        "half-transparent blue over red",
    );
    assert_near(
        img.pixel(35, 20),
        [0, 0, 127, 127],
        "half-transparent blue over nothing",
    );

    let hidden = render_layers(40, |canvas| {
        vec![Draw {
            opacity: 0.0,
            ..Draw::new(canvas.add(square(Color::RED)))
        }]
    })?;
    assert_near(
        hidden.pixel(20, 20),
        CLEAR,
        "fully transparent layer draws nothing",
    );
    Ok(())
}

#[test]
fn unchanged_lists_are_not_uploaded_again() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let a = canvas.add(square(Color::RED));
    let b = canvas.add(square(Color::BLUE));
    let frame = |canvas: &mut Canvas, x: f32| {
        canvas.frame(&[
            Draw::new(a),
            Draw {
                transform: Affine::translate(x, 0.0),
                ..Draw::new(b)
            },
        ])
    };

    let first = frame(&mut canvas, 0.0);
    assert_eq!(
        first.instance_bytes_uploaded,
        2 * INSTANCE_BYTES,
        "both lists uploaded once"
    );
    assert_eq!((first.layers, first.draw_calls), (2, 2));
    canvas.list(a)?.replace(square(Color::RED));
    let identical = frame(&mut canvas, 0.0);
    assert_eq!(
        (identical.instance_bytes_uploaded, identical.damaged),
        (0, 0)
    );
    for x in 1..10 {
        assert_eq!(
            frame(&mut canvas, x as f32).instance_bytes_uploaded,
            0,
            "transforms send no instances"
        );
    }

    let list = canvas.list(a)?;
    list.clear();
    list.push_quad(Quad::new(Rect::new(0.0, 0.0, 5.0, 5.0), Color::RED));
    assert_eq!(
        frame(&mut canvas, 0.0).instance_bytes_uploaded,
        INSTANCE_BYTES,
        "only the rebuilt list"
    );
    assert_eq!(frame(&mut canvas, 0.0).instance_bytes_uploaded, 0);

    let list = canvas.list(a)?;
    list.clear();
    for i in 0..1000 {
        let at = Rect::new((i % 50) as f32, (40 + i / 50) as f32, 1.0, 1.0);
        list.push_quad(Quad::new(at, Color::RED));
    }
    assert_eq!(
        frame(&mut canvas, 0.0).instance_bytes_uploaded,
        1000 * INSTANCE_BYTES,
        "a longer list grows the buffer"
    );
    let img = canvas.image()?;
    assert_near(img.pixel(0, 40), RED, "first");
    assert_near(img.pixel(49, 59), RED, "last");
    assert_near(img.pixel(0, 60), WHITE, "beyond");
    Ok(())
}

#[test]
fn many_layers_grow_the_uniform_buffer() -> Result<(), GpuError> {
    let img = render_layers(20, |canvas| {
        let list = canvas.add(quads([Quad::new(
            Rect::new(0.0, 0.0, 1.0, 1.0),
            Color::WHITE,
        )]));
        Vec::from_fn(200, |i| Draw {
            transform: Affine::translate((i % 20) as f32, (i / 20) as f32),
            ..Draw::new(list)
        })
    })?;
    assert_near(img.pixel(0, 0), WHITE, "first layer");
    assert_near(img.pixel(19, 9), WHITE, "last layer");
    assert_near(img.pixel(0, 10), CLEAR, "beyond the last layer");
    Ok(())
}

#[test]
fn layers_spanning_many_uniform_pages_each_keep_their_own_transform() -> Result<(), GpuError> {
    let img = render_layers(40, |canvas| {
        let list = canvas.add(quads([Quad::new(
            Rect::new(0.0, 0.0, 1.0, 1.0),
            Color::WHITE,
        )]));
        Vec::from_fn(1600, |i| Draw {
            transform: Affine::translate((i % 40) as f32, (i / 40) as f32),
            ..Draw::new(list)
        })
    })?;
    for (x, y) in (0..40).flat_map(|y| (0..40).map(move |x| (x, y))) {
        assert_near(img.pixel(x, y), WHITE, "every layer lands on its own pixel");
    }
    Ok(())
}

#[test]
fn lists_uploaded_before_the_instance_buffer_grows_still_draw() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let early = canvas.add(square(Color::BLUE));
    canvas.frame(&[Draw::new(early)]);

    let mut late = DrawList::new();
    for i in 0..2000 {
        let at = Rect::new((i % 50) as f32, (40 + i / 50 % 20) as f32, 1.0, 1.0);
        late.push_quad(Quad::new(at, Color::RED));
    }
    let late = canvas.add(late);
    let stats = canvas.frame(&[Draw::new(early), Draw::new(late)]);
    assert_eq!(
        stats.instance_bytes_uploaded,
        2000 * INSTANCE_BYTES,
        "only the new list is uploaded"
    );
    let img = canvas.image()?;
    assert_near(
        img.pixel(20, 20),
        BLUE,
        "the earlier list survives the growth",
    );
    assert_near(img.pixel(49, 59), RED, "the new list is drawn");
    Ok(())
}

#[test]
fn cloned_lists_can_grow_and_reuse_slots_without_disturbing_the_original()
-> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let bounds = Rect::new(0.0, 0.0, 2.0, 2.0);
    let blue = quads(repeat_n(Quad::new(bounds, Color::BLUE), 512));
    let kept = canvas.add(blue.clone());
    let mut plateau = None;
    for (color, pixel) in [(Color::RED, RED), (Color::GREEN, [0, 255, 0, 255])]
        .into_iter()
        .cycle()
        .take(16)
    {
        let copy = canvas.add(blue.clone());
        let draws = [Draw::new(kept), moved(copy, 10.0, 0.0)];
        canvas.frame(&draws);
        canvas.list(copy)?.push_quad(Quad::new(bounds, color));
        assert_eq!(
            canvas.frame(&draws).instance_bytes_uploaded,
            513 * INSTANCE_BYTES
        );
        let memory = canvas.memory().instances;
        assert_eq!(*plateau.get_or_insert(memory), memory);
        let image = canvas.image()?;
        assert_near(image.pixel(1, 1), BLUE, "original");
        assert_near(image.pixel(11, 1), pixel, "grown copy");
        canvas.remove(copy);
    }
    Ok(())
}

#[test]
fn removing_a_list_frees_only_its_own_slot_across_scenes() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let kept = canvas.add(square(Color::RED));
    let mut other = DrawLists::new();
    let theirs = other.insert(square(Color::BLUE));
    let doomed = other.insert(square(Color::BLUE));
    let draws = [Draw::new(theirs), moved(doomed, 20.0, 0.0)];
    assert_eq!(
        canvas.frame(&[Draw::new(kept)]).instance_bytes_uploaded,
        INSTANCE_BYTES
    );
    assert_eq!(
        canvas.frame_of(&mut other, &draws).instance_bytes_uploaded,
        2 * INSTANCE_BYTES
    );
    other.remove(doomed);
    let memory = canvas.memory().instances;
    for _ in 0..3 {
        let replacement = other.insert(square(Color::RED));
        let draws = [Draw::new(theirs), moved(replacement, 20.0, 0.0)];
        assert_eq!(
            canvas.frame_of(&mut other, &draws).instance_bytes_uploaded,
            INSTANCE_BYTES,
            "only the new list is uploaded"
        );
        assert_near(canvas.image()?.pixel(45, 20), RED, "into the freed slot");
        assert_eq!(
            canvas.frame(&[Draw::new(kept)]).instance_bytes_uploaded,
            0,
            "the other scene keeps its slot"
        );
        other.remove(replacement);
    }
    assert_eq!(canvas.memory().instances, memory);
    Ok(())
}

#[test]
fn appended_lists_match_the_same_primitives_pushed_in_place() -> Result<(), Box<dyn Error>> {
    let piece = |at: Point| -> Result<DrawList, Box<dyn Error>> {
        let place = |x: f32, y: f32, w: f32, h: f32| Rect::new(at.x + x, at.y + y, w, h);
        let mut list = quads([Quad::new(place(0.0, 0.0, 12.0, 12.0), Color::RED)]);
        list.push_quad(Quad {
            clip: place(2.0, 2.0, 4.0, 20.0),
            ..Quad::new(place(0.0, 0.0, 12.0, 12.0), Color::BLUE)
        });
        list.push_image(ImageQuad {
            clip: place(12.0, 0.0, 6.0, 12.0),
            ..ImageQuad::new(place(12.0, 0.0, 12.0, 12.0), checker()?)
        });
        Ok(list)
    };
    let places = [Point::new(3.0, 5.0), Point::new(30.5, 40.25)];
    let source = piece(Point::ZERO)?;
    let (mut appended, mut pushed) = (DrawList::new(), DrawList::new());
    appended.append(&DrawList::new(), 0..0, Point::new(500.0, 500.0));
    assert!(appended.is_empty() && appended.extent().is_none());
    for at in places {
        appended.append(&source, 0..1, at);
        appended.append(&source, 1..source.len(), at);
        let piece = piece(at)?;
        pushed.append(&piece, 0..piece.len(), Point::ZERO);
    }
    assert_eq!(appended.len(), 2 * source.len());
    assert_eq!(appended.extent(), pushed.extent());
    assert_eq!(source.extent(), piece(Point::ZERO)?.extent());
    let appended = render(1.0, 64, Color::WHITE, appended)?;
    let pushed = render(1.0, 64, Color::WHITE, pushed)?;
    assert!(appended.pixels == pushed.pixels);
    assert_near(appended.pixel(7, 9), BLUE, "the clip moved with its quad");
    assert_near(appended.pixel(13, 9), RED, "and still clips");
    Ok(())
}

#[test]
fn backdrop_passes_are_counted_and_absent_without_effects() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let scene = canvas.add(split_scene());
    let glass = Draw {
        backdrop: Some(backdrop(Rect::new(0.0, 0.0, 20.0, 20.0), 8.0)),
        ..Draw::default()
    };

    let plain = canvas.frame(&[Draw::new(scene)]);
    assert_eq!(plain.backdrop_passes, 0, "no effects, no offscreen work");
    let two = canvas.frame(&[Draw::new(scene), glass, glass]);
    assert_eq!(two.backdrop_passes, 2);
    let hidden = canvas.frame(&[
        Draw::new(scene),
        Draw {
            opacity: 0.0,
            ..glass
        },
    ]);
    assert_eq!(
        hidden.backdrop_passes, 0,
        "a hidden glass layer costs nothing"
    );
    Ok(())
}

#[test]
fn backdrops_that_do_not_overlap_share_one_pass_break() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let scene = canvas.add(split_scene());
    let glass = |x: f32, y: f32| Draw {
        backdrop: Some(backdrop(Rect::new(x, y, 16.0, 16.0), 2.0)),
        ..Draw::default()
    };

    let stats = canvas.frame(&[Draw::new(scene), glass(0.0, 0.0), glass(40.0, 40.0)]);
    assert_eq!(
        (stats.backdrop_passes, stats.backdrop_blurs),
        (1, 2),
        "one break serves both"
    );

    let stats = canvas.frame(&[Draw::new(scene), glass(4.0, 4.0), glass(14.0, 14.0)]);
    assert_eq!(
        (stats.backdrop_passes, stats.backdrop_blurs),
        (2, 2),
        "the second must see the first"
    );
    Ok(())
}

#[test]
fn a_backdrop_is_reused_until_something_behind_it_changes() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let (scene, above) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
    let glass = Draw {
        backdrop: Some(backdrop(Rect::new(20.0, 0.0, 40.0, 40.0), 8.0)),
        ..Draw::default()
    };
    let frame = [Draw::new(scene), glass];

    let first = canvas.frame(&frame);
    assert_eq!((first.backdrop_passes, first.backdrops_reused), (1, 0));
    let blurred = canvas.image()?.pixel(40, 20);
    assert!(
        blurred[0] > 20 && blurred[0] < 235,
        "a blurred edge: {blurred:?}"
    );

    let again = canvas.frame(&frame);
    assert_eq!(
        (
            again.backdrop_passes,
            again.backdrop_blurs,
            again.backdrops_reused
        ),
        (0, 0, 1)
    );
    assert_eq!(
        canvas.image()?.pixel(40, 20),
        blurred,
        "the reused texture gives the same picture"
    );

    let on_top = canvas.frame(&[Draw::new(scene), glass, Draw::new(above)]);
    assert_eq!(
        (on_top.backdrop_passes, on_top.backdrops_reused),
        (0, 1),
        "drawing above it changes nothing behind"
    );
    assert_eq!(canvas.image()?.pixel(15, 15), RED);

    let changed = canvas.frame(&[
        Draw {
            opacity: 0.5,
            ..Draw::new(scene)
        },
        glass,
    ]);
    assert_eq!(
        (changed.backdrop_passes, changed.backdrops_reused),
        (1, 0),
        "a change behind re-blurs"
    );
    Ok(())
}

#[test]
fn a_change_behind_a_backdrop_but_away_from_it_keeps_the_blur() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let (scene, mark) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
    let glass = Draw {
        backdrop: Some(backdrop(Rect::new(44.0, 44.0, 16.0, 16.0), 2.0)),
        ..Draw::default()
    };
    let mark_at = |x: f32, y: f32| Draw {
        transform: Affine::translate(x, y),
        ..Draw::new(mark)
    };

    canvas.frame(&[Draw::new(scene), mark_at(0.0, 0.0), glass]);
    let moved = canvas.frame(&[Draw::new(scene), mark_at(2.0, 0.0), glass]);
    assert_eq!(
        (moved.backdrop_blurs, moved.backdrops_reused),
        (0, 1),
        "the mark never reaches the blurred region"
    );

    let reaching = canvas.frame(&[Draw::new(scene), mark_at(30.0, 30.0), glass]);
    assert_eq!(
        (reaching.backdrop_blurs, reaching.backdrops_reused),
        (1, 0),
        "a mark moved under the glass re-blurs"
    );
    Ok(())
}

#[test]
fn memory_accounts_for_the_retained_scene_and_its_buffers() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    assert_eq!(
        canvas.memory().scene,
        0,
        "nothing is retained before a frame"
    );
    let scene = canvas.add(split_scene());
    canvas.frame(&[Draw::new(scene)]);

    let memory = canvas.memory();
    assert_eq!(
        memory.scene,
        64 * 64 * 4,
        "one retained window-sized target"
    );
    assert_eq!(memory.groups + memory.backdrops + memory.scratch, 0);
    assert!(memory.total() > memory.scene, "buffers are counted too");
    Ok(())
}

#[test]
fn a_group_that_shrinks_a_little_keeps_its_texture() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(256, 1.0, Color::WHITE)?;
    let mark = canvas.add(DrawList::new());
    let mut frame = |width: f32| -> Result<u64, Box<dyn Error>> {
        let list = canvas.list(mark)?;
        list.clear();
        list.push_quad(Quad::new(Rect::new(0.0, 0.0, width, 40.0), Color::RED));
        let commands = [Command::Group(group(1)), grouped(mark)];
        canvas.scene_frame(&faded(), &[], &commands);
        Ok(canvas.memory().groups)
    };
    let wide = frame(200.0)?;
    assert!(wide > 0, "the group is rasterized into its own texture");
    assert_eq!(frame(190.0)?, wide, "a slightly smaller group reuses it");
    assert_eq!(frame(200.0)?, wide, "and so does growing back");
    Ok(())
}

#[test]
fn a_group_is_rasterized_again_when_only_the_scale_changes() -> Result<(), Box<dyn Error>> {
    let split = || {
        quads([
            Quad::new(Rect::new(0.0, 0.0, 100.0, 40.0), Color::RED),
            Quad::new(Rect::new(0.0, 40.0, 100.0, 60.0), Color::BLUE),
        ])
    };
    let commands = |list| [Command::Group(group(1)), grouped(list)];
    let mut retained = Canvas::new(64, 1.0, Color::WHITE)?;
    let list = retained.add(split());
    retained.scene_frame(&faded(), &[], &commands(list));
    retained.resize(64, 2.0);
    retained.scene_frame(&faded(), &[], &commands(list));
    let mut fresh = Canvas::new(64, 2.0, Color::WHITE)?;
    let list = fresh.add(split());
    fresh.scene_frame(&faded(), &[], &commands(list));
    let diff = retained.image()?.diff(&fresh.image()?, 0);
    assert!(diff.is_empty(), "{diff}");
    Ok(())
}

#[test]
fn a_group_composites_its_content_like_a_layer_at_the_same_opacity() -> Result<(), GpuError> {
    let content = || {
        quads([Quad {
            corner_radii: Corners::all(7.5),
            ..Quad::new(Rect::new(10.3, 12.0, 30.0, 20.0), Color::RED)
        }])
    };
    let scissor = Some(Rect::new(0.0, 0.0, 60.0, 45.0));
    let mut composited = Canvas::new(64, 1.5, Color::WHITE)?;
    let list = composited.add(content());
    let [outer, inner] = faded();
    let outer = Node {
        transform: Affine::translate(6.0, 4.0),
        scissor,
        offset: Some((9, 6)),
        ..outer
    };
    let inner = Node {
        scissor: scissor.map(|scissor| scissor.translate(Point::new(-9.0, -6.0))),
        ..inner
    };
    let commands = [Command::Group(group(1)), grouped(list)];
    composited.scene_frame(&[outer, inner], &[], &commands);
    let mut layered = Canvas::new(64, 1.5, Color::WHITE)?;
    let list = layered.add(content());
    layered.frame(&[Draw {
        transform: Affine::translate(6.0, 4.0),
        opacity: 0.5,
        scissor,
        ..Draw::new(list)
    }]);

    let (grouped, layered) = (composited.image()?, layered.image()?);
    assert_near(
        grouped.pixel(40, 30),
        [255, 128, 128, 255],
        "the group is half red",
    );
    let diff = grouped.diff(&layered, 1);
    assert!(diff.is_empty(), "{diff}");
    Ok(())
}

#[test]
fn a_group_whose_node_has_no_offset_draws_its_content_directly() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let mark = canvas.add(overlapping_marks());
    let [outer, inner] = faded();
    let commands = [Command::Group(group(1)), grouped(mark)];
    let through = canvas.scene_frame(&[outer, inner], &[], &commands);
    assert_eq!(
        through.groups, 1,
        "a translucent node draws through its group"
    );
    let half = canvas.image()?;

    let direct = Node {
        offset: None,
        opacity: 1.0,
        ..outer
    };
    let drawn = canvas.scene_frame(&[direct, direct], &[], &commands);
    assert_eq!(drawn.groups, 0, "an opaque one draws its content in place");
    assert!(drawn.damaged > 0, "and redraws what the group covered");
    let mut plain = Canvas::new(64, 1.0, Color::WHITE)?;
    let alone = plain.add(overlapping_marks());
    plain.frame(&[Draw::new(alone)]);
    let diff = canvas.image()?.diff(&plain.image()?, 0);
    assert!(diff.is_empty(), "{diff}");
    assert_ne!(half, canvas.image()?, "it no longer fades");

    canvas.scene_frame(&[outer, inner], &[], &commands);
    let diff = canvas.image()?.diff(&half, 0);
    assert!(diff.is_empty(), "back through the group: {diff}");
    Ok(())
}

#[test]
fn a_blurred_group_fades_with_its_opacity_and_stays_within_its_reach() -> Result<(), GpuError> {
    let draw = |opacity: f32| {
        let mut canvas = Canvas::new(96, 1.0, Color::TRANSPARENT)?;
        let mark = canvas.add(quads([Quad::new(
            Rect::new(30.0, 30.0, 36.0, 36.0),
            Color::RED,
        )]));
        let bounds = Rect::new(0.0, 0.0, 96.0, 96.0);
        let blur = EffectDraw::new(&Blur::new(4.0), bounds);
        let [outer, inner] = faded();
        let nodes = [Node { opacity, ..outer }, inner];
        let group = Group {
            effect: Some(0),
            ..group(1)
        };
        canvas.scene_frame(&nodes, &[blur], &[Command::Group(group), grouped(mark)]);
        canvas.image()
    };
    let (solid, faded) = (draw(1.0)?, draw(0.5)?);

    assert_near(solid.pixel(48, 48), RED, "the middle stays solid");
    let edge = solid.pixel(30, 48);
    assert!(edge[3] > 40 && edge[3] < 220, "the edge is soft: {edge:?}");
    let beyond = 30 - blur_reach(4.0) as u32 - 1;
    assert_eq!(solid.pixel(beyond, 48), CLEAR, "nothing beyond the reach");
    for (x, y) in [(48, 48), (30, 48), (27, 27)] {
        let half = solid.pixel(x, y).map(|channel| channel / 2);
        assert_near(faded.pixel(x, y), half, "half as strong at half opacity");
    }
    Ok(())
}

#[test]
fn content_effects_inside_a_group_draw_nothing_beyond_their_content() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let inside = Rect::new(16.0, 16.0, 32.0, 32.0);
    let mark = canvas.add(quads([Quad::new(inside, Color::RED)]));
    let inner = Group {
        effect: Some(0),
        ..group(2)
    };
    let outer = Group { len: 2, ..group(1) };
    canvas.scene_frame(
        &[through_group()],
        &[EffectDraw::new(&Spread, inside)],
        &[
            Command::Group(outer),
            Command::Group(inner),
            Command::Draw(LayerDraw::new(0, mark)),
        ],
    );

    let image = canvas.image()?;
    assert_eq!(image.pixel(16, 30), RED, "the content");
    assert_eq!(image.pixel(47, 47), RED);
    for (x, y) in [(15, 30), (10, 30), (48, 30), (30, 9), (30, 53)] {
        assert_eq!(
            image.pixel(x, y),
            WHITE,
            "the margin at {x},{y} stays clear"
        );
    }
    Ok(())
}

#[test]
fn group_quads_and_surfaces_draw_in_order_between_primitives() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let mut surface = attached(&mut canvas, 8, 8)?;
    surface.present(Pattern::Solid(GREEN))?;
    canvas.surfaces().latch();
    let square = |canvas: &mut Canvas, at: f32, size: f32, color: Color| {
        canvas.add(quads([Quad::new(Rect::new(at, at, size, size), color)]))
    };
    let below = square(&mut canvas, 0.0, 40.0, Color::RED);
    let grouped = square(&mut canvas, 10.0, 40.0, Color::BLUE);
    let above = square(&mut canvas, 20.0, 40.0, Color::BLACK);
    let top = square(&mut canvas, 40.0, 10.0, Color::RED);
    let commands = [
        Command::Draw(LayerDraw::new(0, below)),
        Command::Group(group(1)),
        Command::Draw(LayerDraw::new(0, grouped)),
        Command::Draw(LayerDraw::new(0, above)),
        Command::Surface(SurfaceDraw {
            node: 0,
            id: surface.id(),
            bounds: Rect::new(30.0, 30.0, 30.0, 30.0),
        }),
        Command::Draw(LayerDraw::new(0, top)),
    ];
    let stats = canvas.scene_frame(&[through_group()], &[], &commands);

    let image = canvas.image()?;
    assert_eq!(image.pixel(5, 5), RED, "the first layer");
    assert_eq!(
        image.pixel(15, 15),
        BLUE,
        "the group covers what came before it"
    );
    assert_eq!(
        image.pixel(25, 25),
        BLACK,
        "and is covered by what comes after"
    );
    assert_eq!(image.pixel(35, 35), GREEN, "the surface covers that layer");
    assert_eq!(image.pixel(45, 45), RED, "and is covered by the last one");
    assert_eq!((stats.groups, stats.surfaces), (1, 1));
    Ok(())
}

#[test]
fn a_surface_takes_rounded_corners_opacity_and_its_alpha_mode() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let mut surface = attached(&mut canvas, 16, 16)?;
    let draw = SurfaceDraw {
        node: 0,
        id: surface.id(),
        bounds: Rect::new(8.0, 8.0, 48.0, 48.0),
    };
    let mut show = |alpha: AlphaMode, node: Node| -> Result<Image, Box<dyn Error>> {
        surface.pump()?;
        surface.present_frame(Pattern::Solid([0, 0, 128, 128]), |frame| frame.alpha(alpha))?;
        canvas.surfaces().latch();
        canvas.scene_frame(&[node], &[], &[Command::Surface(draw)]);
        Ok(canvas.image()?)
    };

    let blended = show(AlphaMode::Premultiplied, Node::default())?;
    assert_near(
        blended.pixel(32, 32),
        [127, 127, 255, 255],
        "blended over the clear",
    );
    let opaque = show(AlphaMode::Opaque, Node::default())?;
    assert_near(
        opaque.pixel(32, 32),
        [0, 0, 128, 255],
        "the frame's alpha is ignored",
    );
    let styled = Node {
        radii: Corners::all(16.0),
        opacity: 0.5,
        ..Node::default()
    };
    let faded = show(AlphaMode::Opaque, styled)?;
    assert_near(
        faded.pixel(32, 32),
        [128, 128, 192, 255],
        "half over the clear",
    );
    assert_eq!(faded.pixel(9, 9), WHITE, "the corner is cut");
    Ok(())
}

#[test]
fn a_surface_drawn_bottom_up_matches_one_drawn_top_down() -> Result<(), Box<dyn Error>> {
    let draw = |flipped: bool| -> Result<Image, Box<dyn Error>> {
        let mut canvas = Canvas::new(64, 1.5, Color::WHITE)?;
        let mut surface = attached(&mut canvas, 16, 16)?;
        let pattern = Pattern::quadrants([RED, GREEN, BLUE, [255, 255, 255, 128]]);
        if flipped {
            surface.present_flipped(pattern, |frame| frame.origin(Origin::BottomLeft))?;
        } else {
            surface.present(pattern)?;
        }
        canvas.surfaces().latch();
        let node = Node {
            transform: Affine::translate(4.0, 2.0).then(&Affine::rotate(0.2)),
            radii: Corners::all(6.0),
            ..Node::default()
        };
        let draw = SurfaceDraw {
            node: 0,
            id: surface.id(),
            bounds: Rect::new(4.0, 4.0, 30.0, 24.0),
        };
        canvas.scene_frame(&[node], &[], &[Command::Surface(draw)]);
        Ok(canvas.image()?)
    };
    let (upright, flipped) = (draw(false)?, draw(true)?);
    assert!(upright.any(Rect::new(0.0, 0.0, 64.0, 64.0), |pixel| pixel == GREEN));
    let diff = upright.diff(&flipped, 0);
    assert!(diff.is_empty(), "{diff}");
    Ok(())
}

#[test]
fn trimming_frees_every_cache_and_the_next_frame_redraws_it_in_full() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let (scene, mark) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
    let glass = LayerDraw {
        node: 1,
        list: None,
        backdrop: Some(0),
    };
    let commands = [
        Command::Draw(LayerDraw::new(1, scene)),
        Command::Group(group(1)),
        grouped(mark),
        Command::Draw(glass),
    ];
    let effects = [backdrop(Rect::new(20.0, 20.0, 24.0, 24.0), 4.0)];
    canvas.scene_frame(&faded(), &effects, &commands);
    let (first, held) = (canvas.image()?, canvas.memory());
    assert!(
        held.scene > 0 && held.groups > 0 && held.backdrops > 0 && held.scratch > 0,
        "{held:?}"
    );

    canvas.trim(Trim::LowMemory);
    let trimmed = canvas.memory();
    assert_eq!(
        (
            trimmed.scene,
            trimmed.groups,
            trimmed.group_blurs,
            trimmed.backdrops,
            trimmed.scratch,
            trimmed.images,
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert!(trimmed.total() < held.total(), "{trimmed:?}");

    let stats = canvas.scene_frame(&faded(), &effects, &commands);
    assert_eq!(
        (stats.group_passes, stats.damaged),
        (1, 64 * 64),
        "everything is drawn again"
    );
    assert!(canvas.image()?.pixels == first.pixels, "and looks the same");
    Ok(())
}

#[test]
fn a_low_memory_trim_returns_the_memory_to_the_driver() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(512, 1.0, Color::WHITE)?;
    let scene = canvas.add(split_scene());
    canvas.frame(&[Draw::new(scene)]);
    let retained = canvas.memory().scene;
    assert!(retained > 0, "the frame retained a scene texture");
    let (textures, bytes) = (canvas.live_textures(), canvas.allocated_bytes());
    canvas.trim(Trim::LowMemory);
    assert!(
        canvas.live_textures() < textures,
        "the GPU backend released the scene texture"
    );
    if let Some(before) = bytes {
        let after = canvas
            .allocated_bytes()
            .ok_or("allocator report disappeared after trim")?;
        let freed = before.saturating_sub(after);
        assert!(
            freed >= retained,
            "freed {freed} bytes of the {retained} byte scene"
        );
    }
    Ok(())
}

#[test]
fn a_low_memory_trim_keeps_the_images_on_screen() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let image = |canvas: &mut Canvas| -> Result<ListKey, Box<dyn Error>> {
        let mut list = DrawList::new();
        list.push_image(ImageQuad::new(Rect::new(0.0, 0.0, 8.0, 8.0), checker()?));
        Ok(canvas.add(list))
    };
    let (shown, gone) = (image(&mut canvas)?, image(&mut canvas)?);
    canvas.frame(&[Draw::new(shown), Draw::new(gone)]);
    let both = canvas.memory().images;
    canvas.frame(&[Draw::new(shown)]);

    canvas.trim(Trim::LowMemory);
    assert_eq!(
        canvas.memory().images,
        both / 2,
        "only the image still drawn is kept"
    );
    let stats = canvas.frame(&[Draw::new(shown)]);
    assert_eq!(stats.image_bytes_uploaded, 0, "so it is not uploaded again");
    Ok(())
}

#[test]
fn a_cache_the_last_frame_left_unused_expires_after_ten_seconds() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let mark = canvas.add(square(Color::RED));
    let grouped = |key| [Command::Group(group(key)), grouped(mark)];
    canvas.scene_frame(&faded(), &[], &[grouped(1), grouped(2)].concat());
    let both = canvas.memory().groups;
    canvas.advance(1.0);
    canvas.scene_frame(&faded(), &[], &grouped(2));
    assert_eq!(canvas.memory().groups, both, "kept in case it comes back");
    assert_eq!(canvas.next_expiry(), Some(10.0));

    canvas.trim(Trim::Expired(9.0));
    assert_eq!(canvas.memory().groups, both, "not yet");
    canvas.trim(Trim::Expired(10.0));
    assert_eq!(
        canvas.memory().groups,
        both / 2,
        "only the group still drawn is kept"
    );
    assert_eq!(canvas.next_expiry(), None, "nothing else is waiting");
    Ok(())
}

#[test]
fn sustained_large_damage_draws_straight_into_the_target() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let panel = canvas.add(quads([Quad::new(
        Rect::new(0.0, 0.0, 60.0, 60.0),
        Color::RED,
    )]));
    let mark = canvas.add(square(Color::BLUE));
    let mut shown = Color::RED;
    let mut frame = |canvas: &mut Canvas, color: Color, x: f32| -> Result<_, Box<dyn Error>> {
        let bounds = Rect::new(0.0, 0.0, 60.0, 60.0);
        if replace(&mut shown, color) != color {
            *canvas.list(panel)? = quads([Quad::new(bounds, color)]);
        }
        let layers = [Draw::new(panel), moved(mark, x, 0.0)];
        let stats = canvas.frame(&layers);
        let expected = render_layers_on(64, Color::WHITE, |fresh| {
            let panel = fresh.add(quads([Quad::new(bounds, color)]));
            let mark = fresh.add(square(Color::BLUE));
            vec![Draw::new(panel), moved(mark, x, 0.0)]
        })?;
        assert!(
            canvas.image()?.pixels == expected.pixels,
            "{color:?} at {x}"
        );
        Ok((stats.direct, stats.damaged))
    };
    let full = 64 * 64;
    assert_eq!(
        frame(&mut canvas, Color::RED, 0.0)?,
        (0, full),
        "the first frame"
    );
    assert_eq!(
        frame(&mut canvas, Color::GREEN, 0.0)?,
        (1, full),
        "a second one"
    );
    assert_eq!(frame(&mut canvas, Color::RED, 0.0)?, (1, full));
    assert_eq!(
        frame(&mut canvas, Color::RED, 4.0)?,
        (0, full),
        "a small change redraws the skipped scene in full"
    );
    let (direct, damaged) = frame(&mut canvas, Color::RED, 8.0)?;
    assert!(direct == 0 && damaged < full, "and then only what changed");
    Ok(())
}

#[test]
fn drawing_straight_into_the_target_holds_no_scene() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let bounds = Rect::new(0.0, 0.0, 60.0, 60.0);
    let panel = canvas.add(quads([Quad::new(bounds, Color::RED)]));
    let mark = canvas.add(square(Color::BLUE));
    let held = 64 * 64 * 4;
    canvas.frame(&[Draw::new(panel), moved(mark, 0.0, 0.0)]);
    assert_eq!(canvas.memory().scene, held, "the first frame");
    for color in [Color::GREEN, Color::RED] {
        *canvas.list(panel)? = quads([Quad::new(bounds, color)]);
        let stats = canvas.frame(&[Draw::new(panel), moved(mark, 0.0, 0.0)]);
        assert_eq!(
            (stats.direct, canvas.memory().scene),
            (1, 0),
            "{color:?} is drawn without a scene"
        );
    }
    let stats = canvas.frame(&[Draw::new(panel), moved(mark, 4.0, 0.0)]);
    assert_eq!(
        (stats.direct, stats.damaged, canvas.memory().scene),
        (0, 64 * 64, held),
        "a small change builds the scene again"
    );
    Ok(())
}

#[test]
fn a_resize_stays_straight_in_the_target_until_it_settles() -> Result<(), GpuError> {
    let stats = Canvas::check_sized_frames(
        1.0,
        Color::WHITE,
        [
            (64, 0.0),
            (60, 0.0),
            (56, 0.0),
            (52, 0.0),
            (52, 4.0),
            (52, 8.0),
        ],
        |canvas| {
            let (scene, mark) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
            move |x| [Draw::new(scene), moved(mark, x, 0.0)]
        },
    )?;
    assert_eq!(stats.map(|stats| stats.direct), [0, 1, 1, 1, 0, 0]);
    assert_eq!(
        stats[4].damaged,
        52 * 52,
        "the first settled frame is whole"
    );
    assert!(stats[5].damaged < 52 * 52 / 4, "{}", stats[5].damaged);
    Ok(())
}

#[test]
fn a_resize_of_a_settled_scene_goes_straight_into_the_target() -> Result<(), GpuError> {
    let stats = Canvas::check_sized_frames(
        1.0,
        Color::WHITE,
        [
            (64, 0.0),
            (64, 4.0),
            (60, 4.0),
            (56, 4.0),
            (56, 8.0),
            (56, 12.0),
        ],
        |canvas| {
            let (scene, mark) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
            move |x| [Draw::new(scene), moved(mark, x, 0.0)]
        },
    )?;
    assert_eq!(stats.map(|stats| stats.direct), [0, 0, 1, 1, 0, 0]);
    assert_eq!(
        stats[4].damaged,
        56 * 56,
        "the first settled frame is whole"
    );
    assert!(stats[5].damaged < 56 * 56 / 4, "{}", stats[5].damaged);
    Ok(())
}

#[test]
fn a_backdrop_that_is_not_blurred_again_lets_frames_go_straight_into_the_target()
-> Result<(), GpuError> {
    let glass = wide_glass(Rect::new(16.0, 16.0, 160.0, 160.0));
    let stats = Canvas::check_frames(
        256,
        1.0,
        Color::WHITE,
        [(0, 100.0), (1, 100.0), (2, 100.0), (2, 104.0), (2, 108.0)],
        |canvas| {
            let frame = under_glass(canvas, &[glass]);
            let veils = [Color::RED, Color::GREEN, Color::BLUE].map(|color| {
                let color = Color { a: 0.5, ..color };
                let veil = Quad::new(Rect::new(0.0, 0.0, 256.0, 256.0), color);
                canvas.add(quads([veil]))
            });
            move |(veil, x): (usize, f32)| {
                let mut layers = frame((1.0, x, 100.0));
                layers.push(Draw::new(veils[veil]));
                layers
            }
        },
    )?;
    assert_eq!(stats.map(|stats| stats.direct), [0, 1, 1, 0, 0]);
    assert_eq!(stats.map(|stats| stats.backdrop_blurs), [1, 0, 0, 1, 1]);
    assert_eq!(stats[3].damaged, 256 * 256, "the scene is built again");
    assert!(
        stats[4].damaged < GLASS_PIXELS / 2,
        "and the glass keeps what is behind it: {}",
        stats[4].damaged
    );
    Ok(())
}

#[test]
fn glass_coming_and_going_between_small_changes_matches_a_full_redraw() -> Result<(), GpuError> {
    let glass = wide_glass(Rect::new(16.0, 16.0, 224.0, 224.0));
    let stats = Canvas::check_frames(
        256,
        1.0,
        Color::WHITE,
        [
            (false, 0.0),
            (true, 0.0),
            (true, 4.0),
            (false, 4.0),
            (false, 8.0),
            (true, 8.0),
            (true, 12.0),
        ],
        |canvas| {
            let frame = under_glass(canvas, &[]);
            move |(shown, x)| {
                let mut layers = frame((1.0, x, 100.0));
                layers.extend(shown.then_some(glass));
                layers
            }
        },
    )?;
    for frame in [2, 4, 6] {
        assert!(
            stats[frame].damaged < GLASS_PIXELS / 2,
            "frame {frame}: {}",
            stats[frame].damaged
        );
    }
    Ok(())
}

#[test]
fn a_frame_that_reads_the_scene_is_not_drawn_straight_into_the_target() -> Result<(), Box<dyn Error>>
{
    let mut canvas = Canvas::new(64, 1.0, Color::WHITE)?;
    let panel = canvas.add(square(Color::RED));
    let glass = Draw {
        backdrop: Some(backdrop(Rect::new(0.0, 0.0, 32.0, 32.0), 4.0)),
        ..Draw::default()
    };
    for color in [Color::RED, Color::GREEN, Color::RED] {
        *canvas.list(panel)? = quads([Quad::new(Rect::new(0.0, 0.0, 60.0, 60.0), color)]);
        let stats = canvas.frame(&[Draw::new(panel), glass]);
        assert_eq!(stats.direct, 0, "glass samples the retained scene");
    }
    Ok(())
}

#[test]
fn an_opaque_quad_covering_the_window_becomes_the_clear_color() -> Result<(), Box<dyn Error>> {
    let mut canvas = Canvas::new(100, 1.0, Color::WHITE)?;
    let background = canvas.add(quads([full(Color::RED)]));
    let mark = canvas.add(square(Color::BLUE));
    let stats = canvas.frame(&[Draw::new(background)]);
    assert_eq!(stats.draw_calls, 0, "nothing is drawn over the clear");
    assert_near(canvas.image()?.pixel(50, 50), RED, "the background");

    let stats = canvas.frame(&[Draw::new(background), moved(mark, 40.0, 40.0)]);
    assert!(stats.damaged < 100 * 100, "a partial redraw");
    let image = canvas.image()?;
    assert_near(image.pixel(55, 55), BLUE, "the mark");
    assert_near(image.pixel(10, 10), RED, "the background around it");

    let translucent = Color {
        a: 0.5,
        ..Color::RED
    };
    *canvas.list(background)? = quads([full(translucent)]);
    let stats = canvas.frame(&[Draw::new(background)]);
    assert_eq!(stats.draw_calls, 1, "a translucent quad is blended");
    *canvas.list(background)? = quads([Quad::new(Rect::new(0.0, 0.0, 90.0, 100.0), Color::RED)]);
    let stats = canvas.frame(&[Draw::new(background)]);
    assert_eq!(stats.draw_calls, 1, "and so is one that leaves a gap");
    assert_eq!(canvas.image()?.pixel(95, 50), WHITE);
    Ok(())
}

#[test]
fn a_frame_redraws_only_what_changed_and_matches_a_full_redraw() -> Result<(), GpuError> {
    let [first, moved_once, unchanged] =
        Canvas::check_frames(64, 1.0, Color::WHITE, [0.0, 4.0, 4.0], |canvas| {
            let (scene, mark) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
            move |x| [Draw::new(scene), moved(mark, x, 0.0)]
        })?;

    assert_eq!(first.damaged, 64 * 64, "the first frame is drawn whole");
    assert!(
        moved_once.damaged > 0 && moved_once.damaged < 64 * 64 / 4,
        "only around the mark: {}",
        moved_once.damaged
    );
    assert_eq!(unchanged.damaged, 0, "an unchanged frame redraws nothing");
    Ok(())
}

#[test]
fn a_small_change_encodes_only_the_layers_it_touches() -> Result<(), GpuError> {
    let [first, nudged] = Canvas::check_frames(256, 1.0, Color::WHITE, [0.0, 4.0], |canvas| {
        let marks: Vec<_> = (0..8).map(|_| canvas.add(square(Color::BLUE))).collect();
        let moving = canvas.add(square(Color::RED));
        move |x| {
            let row = marks.iter().enumerate();
            let mut layers: Vec<_> = row
                .map(|(i, mark)| moved(*mark, i as f32 * 30.0, 0.0))
                .collect();
            layers.push(moved(moving, x, 200.0));
            layers
        }
    })?;
    assert_eq!(first.draw_calls, 9, "the first frame draws every layer");
    assert_eq!(nudged.draw_calls, 1, "only the moved layer is encoded");
    Ok(())
}

#[test]
fn a_layer_moved_among_many_damages_what_it_does_alone() -> Result<(), GpuError> {
    let alone = Canvas::check_frames(256, 1.0, Color::WHITE, [100.0, 104.0], |canvas| {
        let moving = canvas.add(square(Color::RED));
        move |x| [moved(moving, x, 100.0)]
    })?;
    let among = Canvas::check_frames(256, 1.0, Color::WHITE, [100.0, 104.0], |canvas| {
        let dots: Vec<_> = (0..400)
            .map(|_| {
                canvas.add(quads([Quad::new(
                    Rect::new(0.0, 0.0, 4.0, 4.0),
                    Color::BLUE,
                )]))
            })
            .collect();
        let moving = canvas.add(square(Color::RED));
        move |x| {
            let at = |index: usize| ((index % 20) as f32 * 12.0, (index / 20) as f32 * 12.0);
            let mut layers: Vec<_> = (dots.iter().enumerate())
                .map(|(index, dot)| moved(*dot, at(index).0, at(index).1))
                .collect();
            layers.insert(200, moved(moving, x, 100.0));
            layers
        }
    })?;
    assert_eq!(among[1].damaged, alone[1].damaged);
    assert_eq!(
        among[1].damaged,
        28 * 24,
        "the old and new bounds of the mark"
    );
    Ok(())
}

#[test]
fn a_layer_turning_into_a_copy_of_its_neighbours_matches_a_full_redraw() -> Result<(), GpuError> {
    let [_, copied, _] =
        Canvas::check_frames(64, 1.0, Color::WHITE, [20.0, 0.0, 20.0], |canvas| {
            let (red, blue) = (
                canvas.add(square(Color::RED)),
                canvas.add(square(Color::BLUE)),
            );
            move |x| {
                [
                    Draw::new(red),
                    moved(blue, 5.0, 5.0),
                    moved(red, x, 0.0),
                    Draw::new(red),
                ]
            }
        })?;
    assert!(copied.damaged > 0, "a duplicate is still a change");
    Ok(())
}

#[test]
fn swapping_the_order_of_unchanged_layers_matches_a_full_redraw() -> Result<(), GpuError> {
    Canvas::check_frames(64, 1.0, Color::WHITE, [false, true], |canvas| {
        let (red, blue) = (
            canvas.add(square(Color::RED)),
            canvas.add(square(Color::BLUE)),
        );
        move |swapped| {
            let mut layers = [Draw::new(red), moved(blue, 5.0, 5.0)];
            if swapped {
                layers.swap(0, 1);
            }
            layers
        }
    })?;
    Ok(())
}

#[test]
fn a_change_under_glass_redraws_what_it_blurs_and_matches_a_full_redraw() -> Result<(), GpuError> {
    let [_, under] = Canvas::check_frames(128, 1.0, Color::WHITE, [0.0, 70.0], |canvas| {
        let (scene, mark) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
        let glass = Draw {
            backdrop: Some(backdrop(Rect::new(88.0, 88.0, 32.0, 32.0), 4.0)),
            ..Draw::default()
        };
        move |xy| [Draw::new(scene), moved(mark, xy, xy), glass]
    })?;
    assert_eq!(under.backdrop_blurs, 1);
    assert!(
        under.damaged < 128 * 128,
        "still not the whole frame: {}",
        under.damaged
    );
    Ok(())
}

#[test]
fn a_small_change_under_wide_glass_redraws_only_the_glass_it_can_reach() -> Result<(), GpuError> {
    let bounds = Rect::new(16.0, 16.0, 224.0, 224.0);
    let refracting = EffectDraw::new(&Glass::new().blur(4.0).edge_width(14.0), bounds);
    let cases = [
        (1.0, backdrop(bounds, 4.0), 100.0, 104.0),
        (2.0, backdrop(bounds, 4.0), 100.0, 104.0),
        (2.0, backdrop(bounds, 4.0), 0.0, 4.0),
        (2.0, backdrop(bounds, 16.0), 0.0, 4.0),
        (2.0, refracting, 0.0, 4.0),
    ];
    for (case, (scale, effect, from, to)) in cases.into_iter().enumerate() {
        let size = (256.0 * scale) as u32;
        let [_, nudged] = Canvas::check_frames(size, scale, Color::WHITE, [from, to], |canvas| {
            let (scene, mark) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
            let glass = Draw {
                backdrop: Some(effect),
                ..Draw::default()
            };
            move |x| [Draw::new(scene), moved(mark, x, 100.0), glass]
        })?;
        let glass_pixels = (224.0 * scale) as u64 * (224.0 * scale) as u64;
        assert_eq!(
            nudged.backdrop_blurs, 1,
            "the blur is redone in case {case}"
        );
        assert!(
            nudged.damaged > 0 && nudged.damaged < glass_pixels / 2,
            "but only glass within reach of the mark is redrawn in case {case}: {}",
            nudged.damaged
        );
    }
    Ok(())
}

#[test]
fn removing_a_layer_over_a_transparent_clear_matches_a_full_redraw() -> Result<(), GpuError> {
    let [_, removed] =
        Canvas::check_frames(64, 1.0, Color::TRANSPARENT, [true, false], |canvas| {
            let (red, blue) = (
                canvas.add(square(Color::RED)),
                canvas.add(square(Color::BLUE)),
            );
            move |show_blue| {
                let mut layers = vec![Draw::new(red)];
                if show_blue {
                    layers.push(moved(blue, 20.0, 20.0));
                }
                layers
            }
        })?;
    assert!(removed.damaged < 64 * 64, "only where blue was");
    Ok(())
}

#[test]
fn a_change_beside_a_clipped_backdrop_matches_a_full_redraw() -> Result<(), GpuError> {
    Canvas::check_frames(128, 1.0, Color::WHITE, [0.0, 62.0], |canvas| {
        let (scene, mark) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
        let glass = Draw {
            backdrop: Some(backdrop(Rect::new(60.0, 60.0, 40.0, 40.0), 6.0)),
            scissor: Some(Rect::new(60.0, 60.0, 20.0, 40.0)),
            ..Draw::default()
        };
        move |x| [Draw::new(scene), moved(mark, x, 50.0), glass]
    })?;
    Ok(())
}

#[test]
fn a_change_under_overlapping_backdrops_matches_a_full_redraw() -> Result<(), GpuError> {
    let [_, under] = Canvas::check_frames(128, 1.0, Color::WHITE, [0.0, 20.0], |canvas| {
        let (scene, mark) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
        let glass = |x: f32, y: f32| Draw {
            backdrop: Some(backdrop(Rect::new(x, y, 40.0, 40.0), 4.0)),
            ..Draw::default()
        };
        let (lower, upper) = (glass(30.0, 30.0), glass(55.0, 55.0));
        move |x| [Draw::new(scene), moved(mark, x, 15.0), lower, upper]
    })?;
    assert_eq!(under.backdrop_blurs, 2, "both glasses see the change");
    Ok(())
}

#[test]
fn small_changes_under_glass_after_a_full_frame_match_a_full_redraw() -> Result<(), GpuError> {
    let glass = wide_glass(Rect::new(16.0, 16.0, 224.0, 224.0));
    let [_, nudged, elsewhere] = Canvas::check_frames(
        256,
        1.0,
        Color::WHITE,
        [(1.0, 0.0, 100.0), (1.0, 4.0, 100.0), (1.0, 150.0, 40.0)],
        |canvas| under_glass(canvas, &[glass]),
    )?;
    for (what, stats) in [("nudged", nudged), ("moved elsewhere", elsewhere)] {
        assert_eq!(stats.backdrop_blurs, 1, "{what}");
        assert!(
            stats.damaged < GLASS_PIXELS / 2,
            "{what}: only glass within reach is redrawn: {}",
            stats.damaged
        );
    }
    Ok(())
}

#[test]
fn a_small_change_under_glass_after_full_frames_is_drawn_in_full_once() -> Result<(), GpuError> {
    let glass = wide_glass(Rect::new(16.0, 16.0, 224.0, 224.0));
    let [.., first, second] = Canvas::check_frames(
        256,
        1.0,
        Color::WHITE,
        [
            (1.0, 0.0, 100.0),
            (0.5, 0.0, 100.0),
            (1.0, 0.0, 100.0),
            (1.0, 4.0, 100.0),
            (1.0, 8.0, 100.0),
        ],
        |canvas| under_glass(canvas, &[glass]),
    )?;
    assert_eq!(
        first.damaged,
        256 * 256,
        "the glass kept no copy of what is behind it"
    );
    assert!(
        second.damaged < GLASS_PIXELS / 2,
        "and keeps one again: {}",
        second.damaged
    );
    Ok(())
}

#[test]
fn a_backdrop_copy_left_unused_expires_after_ten_seconds() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(256, 1.0, Color::WHITE)?;
    let glass = wide_glass(Rect::new(16.0, 16.0, 224.0, 224.0));
    let (frame, above) = (
        under_glass(&mut canvas, &[glass]),
        canvas.add(square(Color::RED)),
    );
    canvas.frame(&frame((1.0, 0.0, 100.0)));
    let kept = canvas.memory().backdrops;
    canvas.advance(1.0);
    let mut layers = frame((1.0, 0.0, 100.0));
    layers.push(moved(above, 200.0, 200.0));
    let stats = canvas.frame(&layers);
    assert_eq!(stats.backdrops_reused, 1, "drawing above it reads nothing");
    assert_eq!(canvas.next_expiry(), Some(10.0));

    canvas.trim(Trim::Expired(9.0));
    assert_eq!(canvas.memory().backdrops, kept, "not yet");
    canvas.trim(Trim::Expired(10.0));
    let released = canvas.memory().backdrops;
    assert!(released < kept / 2, "{released} of {kept} bytes");
    assert_eq!(canvas.next_expiry(), None, "nothing else is waiting");

    canvas.advance(10.0);
    let stats = canvas.frame(&frame((1.0, 4.0, 100.0)));
    assert_eq!(stats.damaged, 256 * 256, "a small change needs it back");
    assert_eq!(canvas.memory().backdrops, kept);
    let stats = canvas.frame(&frame((1.0, 8.0, 100.0)));
    assert!(stats.damaged < GLASS_PIXELS / 2, "{}", stats.damaged);
    Ok(())
}

#[test]
fn a_backdrop_redrawn_in_full_twice_lets_go_of_its_copy() -> Result<(), GpuError> {
    let mut canvas = Canvas::new(256, 1.0, Color::WHITE)?;
    let frame = under_glass(
        &mut canvas,
        &[wide_glass(Rect::new(16.0, 16.0, 224.0, 224.0))],
    );
    canvas.frame(&frame((1.0, 0.0, 100.0)));
    let kept = canvas.memory().backdrops;
    canvas.frame(&frame((0.5, 0.0, 100.0)));
    let released = canvas.memory().backdrops;
    assert!(released < kept / 2, "{released} of {kept} bytes");
    canvas.frame(&frame((0.5, 4.0, 100.0)));
    assert_eq!(
        canvas.memory().backdrops,
        kept,
        "a small change needs it back"
    );
    Ok(())
}

#[test]
fn a_small_change_under_glass_after_a_change_beside_it_matches_a_full_redraw()
-> Result<(), GpuError> {
    let glass = wide_glass(Rect::new(16.0, 16.0, 112.0, 224.0));
    let scene = |canvas: &mut Canvas| under_glass(canvas, &[glass]);
    let kept = Canvas::check_frames(
        256,
        1.0,
        Color::WHITE,
        [(1.0, 200.0, 100.0), (1.0, 204.0, 100.0), (1.0, 40.0, 100.0)],
        scene,
    )?;
    assert_eq!(kept.map(|stats| stats.backdrops_reused), [0, 1, 0]);
    assert!(kept[2].damaged < GLASS_PIXELS / 4, "{}", kept[2].damaged);

    let released = Canvas::check_frames(
        256,
        1.0,
        Color::WHITE,
        [
            (1.0, 200.0, 100.0),
            (0.5, 200.0, 100.0),
            (0.5, 204.0, 100.0),
            (0.5, 40.0, 100.0),
            (0.5, 44.0, 100.0),
        ],
        scene,
    )?;
    assert_eq!(
        released.map(|stats| stats.backdrops_reused),
        [0, 0, 1, 0, 0]
    );
    assert_eq!(released[3].damaged, 256 * 256);
    assert!(
        released[4].damaged < GLASS_PIXELS / 4,
        "{}",
        released[4].damaged
    );
    Ok(())
}

#[test]
fn a_small_change_under_glass_after_a_resize_matches_a_full_redraw() -> Result<(), GpuError> {
    let glass = wide_glass(Rect::new(16.0, 16.0, 160.0, 160.0));
    let [_, _, resized, nudged] = Canvas::check_sized_frames(
        1.0,
        Color::WHITE,
        [
            (256, (1.0, 0.0, 100.0)),
            (256, (1.0, 4.0, 100.0)),
            (200, (1.0, 4.0, 100.0)),
            (200, (1.0, 8.0, 100.0)),
        ],
        |canvas| under_glass(canvas, &[glass]),
    )?;
    assert_eq!(resized.damaged, 200 * 200);
    assert!(nudged.damaged < 160 * 160 / 2, "{}", nudged.damaged);
    Ok(())
}

#[test]
fn small_changes_under_overlapping_glass_after_full_frames_match_a_full_redraw()
-> Result<(), GpuError> {
    let (lower, upper) = (
        wide_glass(Rect::new(16.0, 16.0, 160.0, 160.0)),
        wide_glass(Rect::new(80.0, 80.0, 160.0, 160.0)),
    );
    let [.., last] = Canvas::check_frames(
        256,
        1.0,
        Color::WHITE,
        [
            (1.0, 100.0, 100.0),
            (0.5, 100.0, 100.0),
            (0.5, 104.0, 100.0),
            (0.5, 104.0, 104.0),
            (1.0, 104.0, 104.0),
            (1.0, 108.0, 104.0),
        ],
        |canvas| under_glass(canvas, &[lower, upper]),
    )?;
    assert_eq!(last.backdrop_blurs, 2, "both glasses see the change");
    assert!(last.damaged < 256 * 256, "{}", last.damaged);
    Ok(())
}

#[test]
fn a_change_under_one_glass_near_another_it_overlaps_matches_a_full_redraw() -> Result<(), GpuError>
{
    for (blur, near) in [(4.0, 40.0), (8.0, 24.0), (16.0, 0.0)] {
        let glass = |at: f32| Draw {
            backdrop: Some(backdrop(Rect::new(at, at, 100.0, 100.0), blur)),
            ..Draw::default()
        };
        let (lower, upper) = (glass(16.0), glass(100.0));
        Canvas::check_frames(
            256,
            1.0,
            Color::WHITE,
            [0.0, 4.0, 8.0, 12.0, 16.0].map(|step| (1.0, near + step, near + step)),
            |canvas| under_glass(canvas, &[lower, upper]),
        )?;
    }
    Ok(())
}

#[test]
fn small_changes_under_clipped_glass_after_full_frames_match_a_full_redraw() -> Result<(), GpuError>
{
    let glass = Draw {
        scissor: Some(Rect::new(16.0, 16.0, 100.0, 224.0)),
        ..wide_glass(Rect::new(16.0, 16.0, 224.0, 224.0))
    };
    let [.., last] = Canvas::check_frames(
        256,
        1.0,
        Color::WHITE,
        [
            (1.0, 100.0, 100.0),
            (0.5, 100.0, 100.0),
            (0.5, 104.0, 100.0),
            (0.5, 108.0, 100.0),
        ],
        |canvas| under_glass(canvas, &[glass]),
    )?;
    assert!(last.damaged < 256 * 256, "{}", last.damaged);
    Ok(())
}

#[test]
fn glass_redrawn_in_part_frame_after_frame_matches_a_full_redraw() -> Result<(), GpuError> {
    for (case, (size, scale, bounds, blur)) in VEILED_GLASS.into_iter().enumerate() {
        let stats = Canvas::check_frames(
            size,
            scale,
            Color::WHITE,
            [
                (1.0, 1.0, 0.0),
                (1.0, 0.8, 0.0),
                (1.0, 0.6, 0.0),
                (1.0, 0.4, 0.0),
                (1.0, 0.2, 0.0),
                (1.0, 0.2, 4.0),
                (1.0, 0.2, 8.0),
                (1.0, 0.2, 12.0),
            ],
            |canvas| veiled_glass(canvas, size as f32 / scale, scale, bounds, blur),
        )?;
        let window = u64::from(size) * u64::from(size);
        for (frame, stats) in stats.iter().enumerate().skip(1) {
            assert_eq!(stats.backdrop_blurs, 1, "case {case} frame {frame}");
        }
        for (frame, stats) in stats.iter().enumerate().take(5).skip(1) {
            assert!(
                stats.damaged > 0 && stats.damaged < window,
                "case {case} frame {frame} redraws the glass but not the window: {}",
                stats.damaged
            );
        }
        assert!(
            stats[7].damaged < window,
            "case {case}: {}",
            stats[7].damaged
        );
    }
    Ok(())
}

#[test]
fn glass_redrawn_in_full_frame_after_frame_matches_a_full_redraw() -> Result<(), GpuError> {
    for (case, (size, scale, bounds, blur)) in VEILED_GLASS.into_iter().enumerate() {
        let stats = Canvas::check_frames(
            size,
            scale,
            Color::WHITE,
            [
                (1.0, 1.0, 0.0),
                (0.9, 0.8, 0.0),
                (0.8, 0.6, 0.0),
                (0.7, 0.4, 0.0),
                (0.6, 0.2, 0.0),
                (0.6, 0.2, 4.0),
            ],
            |canvas| veiled_glass(canvas, size as f32 / scale, scale, bounds, blur),
        )?;
        let window = u64::from(size) * u64::from(size);
        for (frame, stats) in stats.iter().enumerate().take(5) {
            assert_eq!(stats.damaged, window, "case {case} frame {frame}");
        }
        assert_eq!(stats[5].backdrop_blurs, 1, "case {case}");
    }
    Ok(())
}

#[test]
fn glass_sliding_and_growing_over_stripes_matches_a_full_redraw() -> Result<(), GpuError> {
    for blur in [4.0, 16.0, 24.0] {
        let stats = Canvas::check_frames(
            512,
            1.0,
            Color::WHITE,
            [
                (0.0, 0.0),
                (3.0, 0.0),
                (6.0, 0.0),
                (7.0, 5.0),
                (13.0, 5.0),
                (13.0, 9.0),
            ],
            |canvas| sliding_glass(canvas, blur),
        )?;
        for (frame, stats) in stats.iter().enumerate().skip(1) {
            assert!(
                stats.damaged < 512 * 512,
                "blur {blur} frame {frame}: {}",
                stats.damaged
            );
        }
    }
    Ok(())
}

#[test]
fn glass_taking_another_glass_slot_matches_a_full_redraw() -> Result<(), GpuError> {
    let glass = |x: f32| wide_glass(Rect::new(x, 140.0, 96.0, 96.0));
    let (left, middle, right) = (glass(16.0), glass(80.0), glass(144.0));
    Canvas::check_frames(
        256,
        1.0,
        Color::WHITE,
        [
            [Some(left), Some(middle), None],
            [None, Some(middle), Some(right)],
            [Some(left), None, Some(right)],
            [Some(left), Some(middle), Some(right)],
        ],
        |canvas| {
            let frame = under_glass(canvas, &[]);
            move |glasses: [Option<Draw>; 3]| {
                let mut layers = frame((1.0, 100.0, 100.0));
                layers.extend(glasses.into_iter().flatten());
                layers
            }
        },
    )?;
    Ok(())
}

#[test]
fn backdrop_effects_follow_the_layer_transform() -> Result<(), GpuError> {
    let tint = Glass::frosted(0.0).tint(Color::RED);
    let glass = EffectDraw::new(&tint, Rect::new(40.0, 40.0, 20.0, 20.0));
    let turned = Affine::rotate(FRAC_PI_4).about(Point::new(50.0, 50.0));
    let img = render_layers(100, |canvas| {
        vec![
            Draw::new(canvas.add(quads([full(Color::WHITE)]))),
            Draw {
                backdrop: Some(glass),
                transform: turned,
                ..Draw::default()
            },
        ]
    })?;
    assert_near(img.pixel(50, 50), RED, "the middle is tinted");
    assert_near(
        img.pixel(50, 38),
        RED,
        "a diamond reaches further up than the square did",
    );
    assert_near(
        img.pixel(41, 41),
        WHITE,
        "and its corners no longer cover the square's",
    );
    Ok(())
}

#[test]
fn backing_primitives_take_fill_and_radii_from_the_layer() -> Result<(), GpuError> {
    let mut list = DrawList::new();
    list.push_shadow(Shadow {
        backing: true,
        ..Shadow::new(Rect::new(20.0, 20.0, 60.0, 60.0), Color::BLACK, 0.0)
    });
    list.push_quad(Quad::backing(Rect::new(30.0, 30.0, 40.0, 40.0)));
    let img = render_layers(100, |canvas| {
        vec![Draw {
            fill: Color::BLUE.premultiplied(),
            radii: Corners::all(20.0),
            ..Draw::new(canvas.add(list))
        }]
    })?;
    assert_near(img.pixel(50, 50), BLUE, "filled by the layer");
    assert_near(
        img.pixel(32, 32),
        [0, 0, 0, 255],
        "the quad's corner is cut, showing the shadow",
    );
    assert_near(
        img.pixel(22, 22),
        CLEAR,
        "and the shadow is rounded the same way",
    );
    Ok(())
}

#[test]
fn images_are_sampled_into_their_bounds_between_other_primitives() -> Result<(), Box<dyn Error>> {
    let mut list = quads([full(Color::WHITE)]);
    list.push_image(ImageQuad::new(
        Rect::new(10.0, 10.0, 40.0, 40.0),
        checker()?,
    ));
    list.push_quad(Quad::new(Rect::new(40.0, 40.0, 20.0, 20.0), Color::BLUE));
    let mut canvas = Canvas::new(100, 1.0, Color::TRANSPARENT)?;
    let list = canvas.add(list);
    let offscreen = Draw {
        backdrop: Some(backdrop(Rect::new(-200.0, 0.0, 20.0, 20.0), 2.0)),
        ..moved(list, 200.0, 0.0)
    };
    let hidden = canvas.frame(&[offscreen]);
    assert_eq!(
        (hidden.instance_bytes_uploaded, hidden.image_bytes_uploaded),
        (0, 0)
    );
    assert_eq!(hidden.backdrop_passes, 1);
    assert_near(canvas.image()?.pixel(45, 45), CLEAR, "list is outside");
    let stats = canvas.frame(&[Draw::new(list)]);
    assert_eq!(stats.instance_bytes_uploaded, 3 * INSTANCE_BYTES);
    let img = canvas.image()?;
    assert_near(img.pixel(12, 12), RED, "top-left texel");
    assert_near(img.pixel(48, 12), BLUE, "top-right texel");
    assert_near(img.pixel(12, 48), BLUE, "bottom-left texel");
    assert_near(
        img.pixel(30, 12),
        [121, 0, 134, 255],
        "texels are filtered between their centers",
    );
    assert_near(img.pixel(5, 5), WHITE, "quad drawn before the image");
    assert_near(
        img.pixel(45, 45),
        BLUE,
        "quad drawn after the image covers it",
    );
    assert_near(img.pixel(55, 30), WHITE, "outside the image");
    assert_eq!(
        (stats.images, stats.draw_calls),
        (1, 1),
        "quads sample nothing, so they draw with the image around them"
    );
    assert_eq!(stats.image_bytes_uploaded, 16);
    let again = canvas.frame(&[Draw::new(list)]);
    assert_eq!(
        again.image_bytes_uploaded, 0,
        "an uploaded image stays on the GPU"
    );
    Ok(())
}

#[test]
fn images_take_rounded_corners_clip_source_rect_and_tint() -> Result<(), Box<dyn Error>> {
    let solid = ImageData::rgba8(1, 1, vec![255, 0, 0, 255])?;
    let mut list = DrawList::new();
    let rounded = ImageQuad::new(Rect::new(0.0, 0.0, 40.0, 40.0), solid.clone());
    list.push_image(ImageQuad {
        corner_radii: Corners::all(20.0),
        ..rounded
    });
    let clipped = ImageQuad::new(Rect::new(50.0, 0.0, 40.0, 40.0), solid.clone());
    list.push_image(ImageQuad {
        clip: Rect::new(50.0, 0.0, 20.0, 40.0),
        ..clipped
    });
    let quarter = ImageQuad::new(Rect::new(0.0, 50.0, 40.0, 40.0), checker()?);
    list.push_image(ImageQuad {
        source: Rect::new(0.5, 0.0, 0.5, 0.5),
        ..quarter
    });
    let faded = ImageQuad::new(Rect::new(50.0, 50.0, 40.0, 40.0), solid);
    list.push_image(ImageQuad {
        tint: Color::new(1.0, 1.0, 1.0, 0.5),
        ..faded
    });
    let img = render(1.0, 100, Color::TRANSPARENT, list)?;
    assert_near(img.pixel(20, 20), RED, "center of the rounded image");
    assert_near(img.pixel(1, 1), CLEAR, "corner is cut");
    assert_near(img.pixel(60, 20), RED, "inside the clip");
    assert_near(img.pixel(80, 20), CLEAR, "outside the clip");
    assert_near(img.pixel(5, 55), BLUE, "source rect selects one texel");
    assert_near(
        img.pixel(35, 85),
        BLUE,
        "source rect is clamped at its edges",
    );
    assert_near(
        img.pixel(70, 70),
        [128, 0, 0, 128],
        "tint alpha fades the image",
    );
    Ok(())
}

#[test]
fn alpha_images_are_masks_filled_with_the_tint_and_straight_alpha_is_premultiplied()
-> Result<(), Box<dyn Error>> {
    let mask = ImageData::alpha8(2, 1, vec![255, 0])?;
    let translucent = ImageData::rgba8(1, 1, vec![0, 255, 0, 128])?;
    let mut list = quads([full(Color::WHITE)]);
    let masked = ImageQuad::new(Rect::new(0.0, 0.0, 40.0, 20.0), mask);
    list.push_image(ImageQuad {
        tint: Color::BLUE,
        ..masked
    });
    list.push_image(ImageQuad::new(
        Rect::new(0.0, 50.0, 20.0, 20.0),
        translucent,
    ));
    let img = render(1.0, 100, Color::TRANSPARENT, list)?;
    assert_near(img.pixel(5, 10), BLUE, "covered texel takes the tint");
    assert_near(
        img.pixel(35, 10),
        WHITE,
        "empty texel leaves the background",
    );
    assert_near(
        img.pixel(10, 60),
        [127, 255, 127, 255],
        "half-transparent green over white",
    );
    Ok(())
}

#[test]
fn an_effect_pipeline_is_built_on_first_draw_unless_its_source_was_warmed() -> Result<(), GpuError>
{
    let glass = [Draw {
        backdrop: Some(EffectDraw::new(
            &Glass::new(),
            Rect::new(0.0, 0.0, 30.0, 30.0),
        )),
        ..Draw::default()
    }];
    let mut cold = Canvas::new(64, 1.0, Color::WHITE)?;
    assert_eq!(cold.frame(&glass).pipelines_created, 1);
    assert_eq!(cold.frame(&glass).pipelines_created, 0, "and is reused");

    let warmup = Warmup::default().effect::<GlassTwin>();
    let mut warm = Canvas::warmed(64, 1.0, Color::WHITE, warmup)?;
    assert_eq!(warm.frame(&glass).pipelines_created, 0);
    Ok(())
}

#[test]
fn a_second_surface_reuses_the_effect_pipelines_the_first_one_compiled() -> Result<(), GpuError> {
    let glass = [Draw {
        backdrop: Some(EffectDraw::new(
            &Glass::new(),
            Rect::new(0.0, 0.0, 30.0, 30.0),
        )),
        ..Draw::default()
    }];
    let mut first = Canvas::new(64, 1.0, Color::WHITE)?;
    assert_eq!(first.frame(&glass).pipelines_created, 1);

    let mut second = first.sharing(64, 1.0);
    assert_eq!(
        second.frame(&glass).pipelines_created,
        0,
        "a window sharing a device compiles no shader of its own"
    );
    assert_eq!(
        first.image()?,
        second.image()?,
        "and draws the same thing with them"
    );
    Ok(())
}

fn checker() -> Result<ImageData, Box<dyn Error>> {
    let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
    Ok(ImageData::rgba8(2, 2, [red, blue, blue, red].concat())?)
}

fn render(scale: f32, size: u32, clear: Color, list: DrawList) -> Result<Image, GpuError> {
    let mut canvas = Canvas::new(size, scale, clear)?;
    let list = canvas.add(list);
    canvas.frame(&[Draw::new(list)]);
    canvas.image()
}

fn column(img: &Image) -> Vec<[u8; 4]> {
    (0..img.height).map(|y| img.pixel(10, y)).collect()
}

fn row(img: &Image) -> Vec<[u8; 4]> {
    (0..img.width).map(|x| img.pixel(x, 10)).collect()
}

fn runs(pixels: Vec<[u8; 4]>, color: [u8; 4]) -> Vec<usize> {
    let mut runs = Vec::new();
    let mut length = 0;
    for (at, pixel) in pixels.into_iter().enumerate() {
        assert!(
            pixel == color || pixel == [0, 0, 0, 255] || pixel == RED,
            "pixel {at} is a blend: {pixel:?}"
        );
        if pixel == color {
            length += 1;
        } else if length > 0 {
            runs.push(length);
            length = 0;
        }
    }
    runs
}

fn moved(list: ListKey, x: f32, y: f32) -> Draw {
    Draw {
        transform: Affine::translate(x, y),
        ..Draw::new(list)
    }
}

fn group(key: u64) -> Group {
    Group {
        node: 0,
        key,
        effect: None,
        len: 1,
    }
}

fn faded() -> [Node; 2] {
    let outer = Node {
        opacity: 0.5,
        ..through_group()
    };
    [outer, Node::default()]
}

fn overlapping_marks() -> DrawList {
    quads([
        Quad::new(Rect::new(8.0, 8.0, 32.0, 32.0), Color::RED),
        Quad::new(Rect::new(24.0, 24.0, 32.0, 32.0), Color::BLUE),
    ])
}

fn through_group() -> Node {
    Node {
        offset: Some((0, 0)),
        ..Node::default()
    }
}

fn grouped(list: ListKey) -> Command {
    Command::Draw(LayerDraw::new(1, list))
}

fn square(color: Color) -> DrawList {
    quads([Quad::new(Rect::new(10.0, 10.0, 20.0, 20.0), color)])
}

const GLASS_PIXELS: u64 = 224 * 224;

const VEILED_GLASS: [(u32, f32, Rect, f32); 6] = [
    (256, 1.0, Rect::new(77.0, 69.0, 90.0, 100.0), 8.0),
    (256, 1.0, Rect::new(81.0, 73.0, 94.0, 102.0), 8.0),
    (400, 1.0, Rect::new(139.0, 131.0, 50.0, 70.0), 32.0),
    (400, 1.0, Rect::new(129.0, 161.0, 62.0, 62.0), 32.0),
    (400, 2.0, Rect::new(69.0, 67.0, 25.0, 35.0), 16.0),
    (250, 1.0, Rect::new(13.0, 150.0, 60.0, 60.0), 16.0),
];

fn wide_glass(bounds: Rect) -> Draw {
    Draw {
        backdrop: Some(backdrop(bounds, 4.0)),
        ..Draw::default()
    }
}

fn under_glass(
    canvas: &mut Canvas,
    glasses: &[Draw],
) -> impl Fn((f32, f32, f32)) -> Vec<Draw> + use<> {
    let window = quads([Quad::new(Rect::new(0.0, 0.0, 256.0, 256.0), Color::BLUE)]);
    let background = canvas.add(window);
    let (scene, mark) = (canvas.add(split_scene()), canvas.add(square(Color::RED)));
    let glasses = glasses.to_vec();
    move |(shade, x, y)| {
        let shaded = Draw {
            opacity: shade,
            ..Draw::new(background)
        };
        let mut layers = vec![shaded, Draw::new(scene), moved(mark, x, y)];
        layers.extend_from_slice(&glasses);
        layers
    }
}

fn veiled_glass(
    canvas: &mut Canvas,
    size: f32,
    scale: f32,
    bounds: Rect,
    blur: f32,
) -> impl Fn((f32, f32, f32)) -> Vec<Draw> + use<> {
    let window = Rect::new(0.0, 0.0, size, size);
    let reach = blur_reach(blur * scale) / scale;
    let read = bounds.inflate(reach).intersect(&window);
    let outer = read.inflate(reach).intersect(&window);
    let (inner, far) = (read.max(), outer.max());
    let stripes = (0..(size as u32).div_ceil(16)).map(|stripe| {
        let shade = if stripe % 2 == 0 {
            Color::BLACK
        } else {
            Color::WHITE
        };
        Quad::new(Rect::new(stripe as f32 * 16.0, 0.0, 16.0, size), shade)
    });
    let ring = [
        Rect::new(
            outer.origin.x,
            outer.origin.y,
            outer.size.width,
            read.origin.y - outer.origin.y,
        ),
        Rect::new(outer.origin.x, inner.y, outer.size.width, far.y - inner.y),
        Rect::new(
            outer.origin.x,
            read.origin.y,
            read.origin.x - outer.origin.x,
            read.size.height,
        ),
        Rect::new(inner.x, read.origin.y, far.x - inner.x, read.size.height),
    ];
    let ring = ring
        .into_iter()
        .filter(|rect| !rect.is_empty())
        .map(|rect| Quad::new(rect, Color::BLUE));
    let background = canvas.add(quads(stripes));
    let veil = canvas.add(quads([Quad::new(read, Color::GREEN)]));
    let mark = canvas.add(square(Color::RED));
    let above = canvas.add(quads(ring));
    let tint = Color::new(1.0, 0.0, 1.0, 0.6);
    let glass = Draw {
        backdrop: Some(EffectDraw::new(
            &Glass::frosted(blur).edge_width(12.0).tint(tint),
            bounds,
        )),
        ..Draw::default()
    };
    move |(shade, veiled, x)| {
        let shaded = Draw {
            opacity: shade,
            ..Draw::new(background)
        };
        let veiled = Draw {
            opacity: veiled,
            ..Draw::new(veil)
        };
        vec![
            shaded,
            veiled,
            moved(mark, bounds.origin.x + x, bounds.origin.y),
            glass,
            Draw::new(above),
        ]
    }
}

fn sliding_glass(canvas: &mut Canvas, blur: f32) -> impl Fn((f32, f32)) -> Vec<Draw> + use<> {
    let stripes = (0..32).map(|stripe| {
        let shade = if stripe % 2 == 0 {
            Color::BLACK
        } else {
            Color::WHITE
        };
        Quad::new(Rect::new(stripe as f32 * 16.0, 0.0, 16.0, 512.0), shade)
    });
    let background = canvas.add(quads(stripes));
    move |(x, grow)| {
        let glass = Draw {
            backdrop: Some(backdrop(
                Rect::new(150.0 + x, 170.0, 150.0 + grow, 140.0 + grow),
                blur,
            )),
            ..Draw::default()
        };
        vec![Draw::new(background), glass]
    }
}

struct Spread;

impl ShaderEffect for Spread {
    const WGSL: &'static str =
        "fn effect(input: EffectInput) -> vec4<f32> { return sample_content(input.local); }";
    const INPUTS: Inputs = Inputs::BOTH;

    fn margin(&self) -> f32 {
        8.0
    }
}

struct GlassTwin;

impl ShaderEffect for GlassTwin {
    const WGSL: &'static str = include_str!("../src/shaders/glass.wgsl");
    const INPUTS: Inputs = Inputs::BACKDROP;
}

const INSTANCE_BYTES: u64 = 84;

fn sprite_list(pixels: Pixels, color: Color) -> DrawList {
    let mut list = DrawList::new();
    list.push_sprite(Sprite {
        origin: Point::ZERO,
        clip: Rect::EVERYTHING,
        color,
        pixels,
    });
    list
}

fn attached(canvas: &mut Canvas, width: u32, height: u32) -> Result<TestSurface, Box<dyn Error>> {
    let (mut surface, source) = TestSurface::builder().size(width, height).build();
    canvas.surfaces().attach(source, |_| {});
    surface.pump()?;
    Ok(surface)
}
