use rouge::AppError;
use rouge::prelude::*;
use rouge::widgets::{Side, Tiles, tiles::LayoutError};

fn main() -> Result<(), AppError> {
    App::new()
        .window(WindowOptions::default().title("Tiles"), || {
            let tiles = Tiles::new();
            match populate(tiles) {
                Ok(()) => tiles.view().into_any(),
                Err(error) => text(error.to_string()).into_any(),
            }
        })
        .run()
}

fn populate(tiles: Tiles) -> Result<(), LayoutError> {
    let notes = tiles.open("Notes", || {
        text_input(signal(String::new())).placeholder("Write a note")
    })?;
    let tasks = tiles.open("Tasks", || text("Review notes"))?;
    tiles.split(notes, tasks, Side::Right)
}
