#[path = "shared/aptos/mod.rs"]
mod aptos;

use rouge::AppError;
use rouge::prelude::*;

fn main() -> Result<(), AppError> {
    let options = WindowOptions::default()
        .title("Aptos Creek survey")
        .size(1180.0, 720.0);
    App::new().window(options, aptos::survey).run()
}
