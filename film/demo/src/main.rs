use std::env;

use ampere_studio::{AmpScope, workspace};
use rouge::AppError;
use rouge::prelude::*;

fn main() -> Result<(), AppError> {
    let original = env::args().any(|arg| arg == "--original");
    App::new()
        .effect::<AmpScope>()
        .window(
            WindowOptions::default()
                .title("Ampere • Neural Amp Studio")
                .size(1440.0, 848.0),
            move || workspace(original),
        )
        .run()
}
