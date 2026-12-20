use rouge::AppError;
use rouge::prelude::*;
use std::env::args;
use tide_canvas::canvas;

fn main() -> Result<(), AppError> {
    let original = args().any(|arg| arg == "--original");
    let options = WindowOptions::default()
        .title("Tide Canvas")
        .size(1280.0, 720.0);
    App::new().window(options, move || canvas(original)).run()
}
