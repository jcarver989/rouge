use rouge::AppError;
use rouge::core::ImageLoadError;
use rouge::prelude::*;
use thiserror::Error;
use tide_photo::{darkroom, photograph};

#[derive(Debug, Error)]
enum PhotoError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error(transparent)]
    Image(#[from] ImageLoadError),
}

fn main() -> Result<(), PhotoError> {
    let photo = photograph()?;
    let options = WindowOptions::default()
        .title("Tide Photo")
        .size(1280.0, 720.0);
    App::new().window(options, move || darkroom(photo)).run()?;
    Ok(())
}
