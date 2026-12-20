use rouge::prelude::*;
use shoot::{FPS, HEIGHT, Shoot, ShootError, WIDTH};
use std::env::args;
use std::f32::consts::PI;
use std::time::Instant;
use tide_canvas::{Camera, LAYERS, SUBJECT, board, canvas, home, viewport, world};

const TOUR: usize = 11;
const PICK: usize = 3_277;

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn pivot(from: Camera, to: Camera) -> Point {
    let span = from.zoom - to.zoom;
    let fixed = Point::new(
        (to.offset.x - from.offset.x) / span,
        (to.offset.y - from.offset.y) / span,
    );
    Point::new(
        from.offset.x + fixed.x * from.zoom,
        from.offset.y + fixed.y * from.zoom,
    )
}

fn zoom(shoot: &mut Shoot, from: f32, to: f32, seconds: f64) -> Result<(), ShootError> {
    let frames = (seconds * FPS).round() as usize;
    let mut last = from;
    for frame in 1..=frames {
        let t = ease(frame as f32 / frames as f32);
        let next = (from.ln() + (to.ln() - from.ln()) * t).exp();
        shoot.ui().pinch(next / last);
        last = next;
        shoot.frame()?;
    }
    Ok(())
}

fn drag(shoot: &mut Shoot, from: Point, by: Point, seconds: f64) -> Result<(), ShootError> {
    shoot.glide(from, 0.35)?;
    shoot.press();
    shoot.hold(0.05)?;
    shoot.glide(from + by, seconds)?;
    shoot.release();
    shoot.frame()
}

fn spot(rect: Rect) -> String {
    format!(
        "{:.1} {:.1} {:.1} {:.1}",
        rect.origin.x, rect.origin.y, rect.size.width, rect.size.height
    )
}

fn mounted(shoot: &mut Shoot) -> Result<usize, ShootError> {
    let outline = shoot.ui().play("outline --within rows")?;
    Ok(outline.matches("row-").count())
}

fn tour() -> Result<(), ShootError> {
    let start = Instant::now();
    let window = Size::new(WIDTH, HEIGHT);
    let view = viewport(window, false);
    let origin = view.origin;
    let mut shoot = Shoot::new("canvas", || canvas(false))?;
    shoot.frame()?;
    shoot.note("mount_ms", start.elapsed().as_millis());
    let near = home(window);
    let whole = Rect::new(0.0, 0.0, world().width, world().height);
    let fit = (view.size.width / whole.size.width).min(view.size.height / whole.size.height);
    let far = Camera::fitting(whole, view.size, fit);
    let close = Camera::fitting(board(TOUR), view.size, 0.62);
    shoot.glide(pivot(near, far) + origin, 0.7)?;
    shoot.hold(0.2)?;

    shoot.mark("zoom");
    let before = shoot.ui().passes();
    zoom(&mut shoot, near.zoom, far.zoom, 2.1)?;
    shoot.mark("whole");
    shoot.hold(0.5)?;
    shoot.glide(pivot(far, close) + origin, 0.6)?;
    zoom(&mut shoot, far.zoom, close.zoom, 2.0)?;
    shoot.hold(0.6)?;
    let after = shoot.ui().passes();
    shoot.note("zoom_layouts", after.0 - before.0);
    shoot.note("zoom_paints", after.1 - before.1);
    shoot.claim(after == before, "zooming runs no layout and no paint")?;

    shoot.mark("pan");
    let before = shoot.ui().passes();
    let grip = Point::new(origin.x + 700.0, origin.y + 420.0);
    drag(&mut shoot, grip, Point::new(-560.0, -250.0), 1.1)?;
    let grip = Point::new(origin.x + 640.0, origin.y + 200.0);
    drag(&mut shoot, grip, Point::new(-470.0, 230.0), 1.0)?;
    shoot.hold(0.6)?;
    let after = shoot.ui().passes();
    shoot.note("pan_layouts", after.0 - before.0);
    shoot.note("pan_paints", after.1 - before.1);
    shoot.claim(after == before, "panning runs no layout and no paint")?;

    shoot.mark("rows");
    let panel = shoot.rect("panel")?;
    shoot.glide(Point::new(panel.center().x, panel.origin.y + 300.0), 0.5)?;
    let frames = 80;
    for frame in 0..frames {
        let t = (frame as f32 + 0.5) / frames as f32;
        let speed = (t * PI).sin().powi(2);
        shoot.ui().scroll(Point::new(0.0, -speed * 6_800.0));
        shoot.frame()?;
    }
    shoot.hold(0.4)?;
    let target = shoot.rect(&format!("layer-{PICK}"))?;
    shoot.claim(
        view.covers(&target),
        "the layer to pick is inside the viewport",
    )?;
    shoot.glide(target.center(), 0.7)?;
    shoot.click()?;
    shoot.hold(0.4)?;
    let rows = mounted(&mut shoot)?;
    shoot.note("rows", LAYERS);
    shoot.note("mounted", rows);
    shoot.claim(rows < 40, "the layers panel mounts only the rows on screen")?;
    shoot.ui().play(&format!("expect exists row-{PICK}"))?;

    shoot.mark("rest");
    let idle = shoot.ui().compositor_frames(1.0)?;
    shoot.note("idle_frames", idle);
    shoot.claim(idle == 0, "nothing is drawn at rest")?;
    shoot.hold(1.5)?;
    shoot.mark("still");
    shoot.hold(0.1)?;

    shoot.note("layers", LAYERS);
    for part in ["header", "viewport", "panel", "status", "rail"] {
        let rect = shoot.rect(part)?;
        shoot.note(part, spot(rect));
    }
    let selected = shoot.rect(&format!("layer-{PICK}"))?;
    shoot.note("selected", spot(selected));
    let row = shoot.rect(&format!("row-{PICK}"))?;
    shoot.note("selected_row", spot(row));
    shoot.note("selected_layer", PICK);

    let frames = 240;
    let before = shoot.ui().passes();
    let clock = Instant::now();
    for frame in 0..frames {
        let way = if frame < frames / 2 { -4.0 } else { 4.0 };
        shoot.ui().scroll(Point::new(way, way * 0.5));
        shoot.ui().advance(1.0 / FPS);
        shoot.ui().draw()?;
    }
    let cost = clock.elapsed().as_secs_f64() * 1000.0 / f64::from(frames);
    let after = shoot.ui().passes();
    shoot.claim(after == before, "the timed pan runs no layout and no paint")?;
    shoot.note("frame_ms", format!("{cost:.3}"));
    shoot.finish()
}

fn beat(name: &str, original: bool) -> Result<(), ShootError> {
    let mut shoot = Shoot::new(name, move || canvas(original))?;
    shoot.hold(0.6)?;
    let layer = shoot.rect(&format!("layer-{SUBJECT}"))?;
    shoot.note("subject", SUBJECT);
    shoot.note("subject_rect", spot(layer));
    shoot.glide(layer.center(), 0.9)?;
    shoot.hold(0.15)?;
    shoot.mark("select");
    shoot.click()?;
    shoot.hold(1.0)?;
    let picked = shoot.ui().text_of("selection").unwrap_or_default();
    shoot.note("selected", &picked);
    shoot.claim(picked != "No selection", "clicking the layer selects it")?;
    let focus = shoot.rect("focus")?;
    shoot.glide(focus.center(), 0.9)?;
    shoot.hold(0.15)?;
    shoot.mark("focus");
    shoot.click()?;
    shoot.hold(if original { 2.0 } else { 1.6 })?;
    let kept = shoot.ui().text_of("selection").unwrap_or_default();
    shoot.note("after_focus", &kept);
    let lost = kept == "No selection";
    shoot.claim(
        lost == original,
        "only the original build loses the selection",
    )?;
    shoot.finish()
}

fn main() -> Result<(), ShootError> {
    let reel = args().nth(1);
    let wanted = |name: &str| reel.as_deref().is_none_or(|reel| reel == name);
    if wanted("canvas") {
        tour()?;
    }
    if wanted("bug") {
        beat("bug", true)?;
    }
    if wanted("fixed") {
        beat("fixed", false)?;
    }
    Ok(())
}
