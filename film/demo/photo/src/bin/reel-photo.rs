use rouge::core::ImageLoadError;
use rouge::prelude::*;
use shoot::{Shoot, ShootError};
use thiserror::Error;
use tide_photo::{darkroom, photograph};

#[derive(Debug, Error)]
enum FilmError {
    #[error(transparent)]
    Shoot(#[from] ShootError),
    #[error(transparent)]
    Image(#[from] ImageLoadError),
}

fn main() -> Result<(), FilmError> {
    let photo = photograph()?;
    let mut shoot = Shoot::new("photo", move || darkroom(photo))?;
    let track = shoot.rect("exposure")?;
    let at = |stops: f32| {
        Point::new(
            track.origin.x + track.size.width * (stops + 2.0) / 4.0,
            track.center().y,
        )
    };
    for id in ["exposure", "stops", "card", "photo"] {
        let rect = shoot.rect(id)?;
        let (origin, size) = (rect.origin, rect.size);
        shoot.note(
            id,
            format!("{} {} {} {}", origin.x, origin.y, size.width, size.height),
        );
    }
    shoot.place(Point::new(700.0, 760.0));
    shoot.hold(0.4)?;
    shoot.glide(at(-1.4), 1.0)?;
    shoot.hold(0.15)?;
    shoot.press();
    shoot.mark("drag");
    shoot.glide(at(0.75), 1.7)?;
    shoot.glide(at(0.2), 0.7)?;
    shoot.glide(at(0.4), 0.5)?;
    shoot.hold(0.2)?;
    shoot.release();
    shoot.mark("drop");
    shoot.hold(1.0)?;
    shoot.press();
    shoot.mark("again");
    shoot.frame()?;
    let step = Point::new(at(0.4).x - 12.0, at(0.4).y);
    let (_, explanation) = shoot.ui().explain(|ui| ui.pointer_moved(step));
    let patches = explanation.patches.len();
    shoot.claim(
        patches == 5,
        &format!("one drag step sends five patches:\n{explanation}"),
    )?;
    shoot.claim(
        explanation
            .to_string()
            .contains("layer effect -> composite"),
        "the photograph changes in the compositor",
    )?;
    shoot.note("explain", &explanation);
    shoot.note("patches", patches);
    shoot.place(step);
    shoot.glide(at(-0.9), 1.5)?;
    shoot.glide(at(0.7), 1.6)?;
    shoot.glide(at(0.1), 1.2)?;
    shoot.glide(at(0.35), 0.7)?;
    shoot.hold(0.2)?;
    shoot.release();
    shoot.mark("rest");
    shoot.glide(Point::new(980.0, 420.0), 0.8)?;
    shoot.hold(1.0)?;
    shoot.finish()?;
    Ok(())
}
