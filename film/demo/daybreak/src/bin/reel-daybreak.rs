use daybreak::{daybreak, relief};
use rouge::core::ImageLoadError;
use rouge::prelude::*;
use shoot::{Shoot, ShootError};
use thiserror::Error;

#[derive(Debug, Error)]
enum ReelError {
    #[error(transparent)]
    Shoot(#[from] ShootError),
    #[error(transparent)]
    Image(#[from] ImageLoadError),
}

fn main() -> Result<(), ReelError> {
    let image = relief()?;
    let mut take = Shoot::new("keynote/daybreak", move || daybreak(image))?;
    let track = take.rect("time")?;
    let at = |t: f32| {
        Point::new(
            track.origin.x + 8.0 + t * (track.size.width - 16.0),
            track.center().y,
        )
    };
    let panel = take.rect("panel")?;
    take.note(
        "panel",
        format!(
            "{} {} {} {}",
            panel.origin.x, panel.origin.y, panel.size.width, panel.size.height
        ),
    );
    take.mark("clock");
    take.place(at(0.0625));
    take.press();
    take.glide(at(0.71), 2.0)?;
    take.glide(at(0.5), 0.9)?;
    take.release();
    take.hold(0.25)?;
    let clock = take.ui().text_of("clock");
    take.claim(
        clock.as_deref() == Some("7:30 AM"),
        "Clock follows the time slider",
    )?;
    take.place(at(0.0625));
    take.click()?;
    take.place(Point::new(590.0, 150.0));
    take.press();
    take.place(Point::new(380.0, 581.0));
    take.release();
    take.hold(0.12)?;
    take.mark("map");
    take.place(Point::new(368.0, 565.0));
    take.press();
    take.glide(Point::new(578.0, 221.0), 4.5)?;
    take.release();
    take.mark("ridge");
    take.glide(at(0.0625), 0.9)?;
    take.press();
    take.mark("sunrise");
    take.glide(at(0.56), 3.4)?;
    take.glide(at(0.223), 1.85)?;
    take.release();
    take.glide(Point::new(454.0, 467.0), 0.75)?;
    take.mark("orbit");
    take.press();
    take.glide(Point::new(950.0, 466.0), 5.7)?;
    take.release();
    take.hold(0.35)?;
    take.finish()?;
    Ok(())
}
