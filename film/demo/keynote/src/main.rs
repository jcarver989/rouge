use keynote::{AssetError, FPS, FRAMES, Film, LAST, slogan};
use rouge::{
    AppError, core::testing::TestError, prelude::*, render::headless::EncodeError,
    widgets::testing::component_test,
};
use std::env::{args, var_os};
use std::fs::write;
use std::io::{self, Write};
use std::num::ParseIntError;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use thiserror::Error;

#[derive(Debug, Error)]
enum Error {
    #[error(transparent)]
    Assets(#[from] AssetError),
    #[error(transparent)]
    Ui(#[from] TestError),
    #[error(transparent)]
    App(#[from] AppError),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Encode(#[from] EncodeError),
    #[error(transparent)]
    Number(#[from] ParseIntError),
    #[error("Usage: keynote [play [FRAME] | scrub [FRAME] | render START END | still FRAME ...]")]
    Usage,
}
fn main() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plates = var_os("ROUGE_PLATES")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("build/altitude/build/keynote"));
    let mut argv = args().skip(1);
    let mode = argv.next().unwrap_or_else(|| "play".into());
    let frames = argv
        .map(|x| x.parse::<u32>())
        .collect::<Result<Vec<_>, _>>()?;
    let film = Film::load(&plates)?;
    if mode == "scrub" {
        let first = match frames.as_slice() {
            [] => 191 * FPS + FPS / 2,
            [frame] if *frame <= LAST => *frame,
            _ => return Err(Error::Usage),
        };
        let options = WindowOptions::default()
            .title("Rouge — Launch Film")
            .size(1280., 784.);
        App::new()
            .window(options, move || film.scrub(signal(first)))
            .run()?;
        return Ok(());
    }
    if mode == "play" {
        let first = match frames.as_slice() {
            [] => 0,
            [frame] if *frame < FRAMES => *frame,
            _ => return Err(Error::Usage),
        };
        let options = WindowOptions::default()
            .title(format!("Rouge — {}", slogan().replace('\n', " ")))
            .size(1280., 720.);
        App::new()
            .window(options, move || {
                let frame = signal(first);
                let start = Instant::now();
                if var_os("ROUGE_SCRIPT").is_none() {
                    let player = Command::new("ffplay")
                        .args(["-nodisp", "-autoexit", "-loglevel", "error"])
                        .arg("-ss")
                        .arg((first as f64 / FPS as f64).to_string())
                        .arg(root.join("keynote/contour.m4a"))
                        .stdin(Stdio::null())
                        .spawn();
                    match player {
                        Ok(mut player) => on_cleanup(move || {
                            let _ = player.kill();
                            let _ = player.wait();
                        }),
                        Err(e) => eprintln!("Silent playback: {e}"),
                    }
                    spawn(async move {
                        loop {
                            let n = first + (start.elapsed().as_secs_f64() * FPS as f64) as u32;
                            frame.set_if_changed(n.min(FRAMES - 1));
                            if n >= FRAMES {
                                break;
                            }
                            sleep(Duration::from_millis(8)).await;
                        }
                    });
                }
                film.view(frame)
            })
            .run()?;
        return Ok(());
    }
    let indices: Box<dyn Iterator<Item = u32>> = match (mode.as_str(), frames.as_slice()) {
        ("render", [start, end]) if start < end && *end <= FRAMES => Box::new(*start..*end),
        ("still", [_, ..]) if frames.iter().all(|&i| i <= FRAMES) => {
            Box::new(frames.iter().copied())
        }
        _ => return Err(Error::Usage),
    };
    let _runtime = Runtime::new().enter();
    let frame = signal(frames[0]);
    let mut ui = component_test()
        .size(1920., 1080.)
        .scale(2.)
        .build(move || film.view(frame));
    let mut output = io::stdout().lock();
    let start = Instant::now();
    for i in indices {
        frame.set(i);
        ui.advance(1. / FPS as f64);
        let image = ui.render()?;
        if mode == "still" {
            write(format!("{i:05}.png"), image.to_png()?)?
        } else {
            output.write_all(&image.pixels)?
        }
        if i % 180 == 0 {
            eprintln!("Frame {i} at {:.1}s", start.elapsed().as_secs_f32())
        }
    }
    Ok(())
}
