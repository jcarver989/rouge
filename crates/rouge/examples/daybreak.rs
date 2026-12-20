#[path = "shared/daybreak/mod.rs"]
mod daybreak;

use daybreak::{daybreak, relief};
use rouge::AppError;
use rouge::core::ImageLoadError;
use rouge::prelude::*;
use thiserror::Error;

#[derive(Debug, Error)]
enum DaybreakError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error(transparent)]
    Image(#[from] ImageLoadError),
}

fn main() -> Result<(), DaybreakError> {
    let image = relief()?;
    let window = WindowOptions::default()
        .title("Daybreak")
        .size(1280.0, 720.0);
    App::new().window(window, move || daybreak(image)).run()?;
    Ok(())
}
