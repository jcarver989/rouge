use rouge::core::testing::{TestError, TestUi};
use rouge::prelude::{Point, PointerButton, Rect, Runtime, View};
use rouge::reactive::Entered;
use rouge::render::headless::EncodeError;
use rouge::widgets::testing::component_test;
use std::env::var_os;
use std::fmt::Write as _;
use std::fs::{create_dir_all, write};
use std::io::{Error as IoError, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use thiserror::Error;

pub const WIDTH: f32 = 1280.0;
pub const HEIGHT: f32 = 720.0;
pub const SCALE: f32 = 1.5;
pub const FPS: f64 = 60.0;

#[derive(Debug, Error)]
pub enum ShootError {
    #[error(transparent)]
    Test(#[from] TestError),
    #[error(transparent)]
    Io(#[from] IoError),
    #[error(transparent)]
    Encode(#[from] EncodeError),
    #[error("{0}")]
    Claim(String),
}

pub struct Shoot {
    encoder: Option<Child>,
    ui: TestUi,
    dir: PathBuf,
    rows: Vec<(usize, Point, bool)>,
    marks: Vec<(String, usize)>,
    notes: Vec<(String, String)>,
    last: Option<(u64, usize)>,
    stills: usize,
    pointer: Point,
    pressed: bool,
    _entered: Entered,
}

impl Shoot {
    pub fn new<T: View>(name: &str, root: impl FnOnce() -> T) -> Result<Shoot, ShootError> {
        let dir = PathBuf::from("build").join(name);
        create_dir_all(&dir)?;
        let entered = Runtime::new().enter();
        let high_resolution = var_os("FILM_UHD").is_some();
        let encoder = if high_resolution {
            Some(
                Command::new("ffmpeg")
                    .args([
                        "-loglevel",
                        "error",
                        "-y",
                        "-f",
                        "rawvideo",
                        "-pixel_format",
                        "rgba",
                        "-video_size",
                        "3840x2160",
                        "-i",
                        "-",
                        "-q:v",
                        "3",
                        "-pix_fmt",
                        "yuvj444p",
                        "-threads",
                        "3",
                        "-start_number",
                        "0",
                    ])
                    .arg(dir.join("%05d.jpg"))
                    .stdin(Stdio::piped())
                    .spawn()?,
            )
        } else {
            None
        };
        let ui = component_test()
            .size(WIDTH, HEIGHT)
            .scale(if high_resolution { 3.0 } else { SCALE })
            .build(root);
        Ok(Shoot {
            encoder,
            ui,
            dir,
            rows: Vec::new(),
            marks: Vec::new(),
            notes: Vec::new(),
            last: None,
            stills: 0,
            pointer: Point::new(WIDTH * 0.5, HEIGHT + 40.0),
            pressed: false,
            _entered: entered,
        })
    }

    pub fn ui(&mut self) -> &mut TestUi {
        &mut self.ui
    }

    pub fn rect(&mut self, id: &str) -> Result<Rect, ShootError> {
        Ok(self.ui.rect_of(id)?)
    }

    pub fn pointer(&self) -> Point {
        self.pointer
    }

    pub fn frame(&mut self) -> Result<(), ShootError> {
        self.ui.advance(1.0 / FPS);
        let image = self.ui.render()?;
        let digest = image.digest();
        let still = match self.last {
            Some((seen, still)) if seen == digest => still,
            _ => {
                let still = self.stills;
                if let Some(input) = self.encoder.as_mut().and_then(|child| child.stdin.as_mut()) {
                    if (image.width, image.height) != (3840, 2160) {
                        return Err(ShootError::Claim("Expected a UHD capture".into()));
                    }
                    input.write_all(&image.pixels)?;
                } else {
                    write(self.dir.join(format!("{still:05}.png")), image.to_png()?)?;
                }
                self.stills += 1;
                self.last = Some((digest, still));
                still
            }
        };
        self.rows.push((still, self.pointer, self.pressed));
        Ok(())
    }

    pub fn hold(&mut self, seconds: f64) -> Result<(), ShootError> {
        for _ in 0..(seconds * FPS).round() as usize {
            self.frame()?;
        }
        Ok(())
    }

    pub fn place(&mut self, at: Point) {
        self.pointer = at;
        self.ui.pointer_moved(at);
    }

    pub fn glide(&mut self, to: Point, seconds: f64) -> Result<(), ShootError> {
        let from = self.pointer;
        let frames = ((seconds * FPS).round() as usize).max(1);
        for frame in 1..=frames {
            let t = frame as f32 / frames as f32;
            let eased = t * t * (3.0 - 2.0 * t);
            self.place(Point::new(
                from.x + (to.x - from.x) * eased,
                from.y + (to.y - from.y) * eased,
            ));
            self.frame()?;
        }
        Ok(())
    }

    pub fn press(&mut self) {
        self.pressed = true;
        self.ui.pointer_down(PointerButton::Primary);
    }

    pub fn release(&mut self) {
        self.pressed = false;
        self.ui.pointer_up(PointerButton::Primary);
    }

    pub fn click(&mut self) -> Result<(), ShootError> {
        self.press();
        self.hold(0.08)?;
        self.release();
        self.frame()
    }

    pub fn mark(&mut self, name: &str) {
        self.marks.push((name.to_owned(), self.rows.len()));
    }

    pub fn note(&mut self, name: &str, value: impl ToString) {
        self.notes.push((name.to_owned(), value.to_string()));
    }

    pub fn claim(&mut self, holds: bool, claim: &str) -> Result<(), ShootError> {
        if holds {
            Ok(())
        } else {
            Err(ShootError::Claim(claim.to_owned()))
        }
    }

    pub fn finish(mut self) -> Result<(), ShootError> {
        if let Some(mut encoder) = self.encoder.take()
            && !encoder.wait()?.success()
        {
            return Err(ShootError::Claim("Unable to encode UHD capture".into()));
        }
        let mut index = String::new();
        for (name, frame) in &self.marks {
            writeln!(index, "mark\t{name}\t{frame}").map_err(IoError::other)?;
        }
        for (name, value) in &self.notes {
            let value = value.replace('\n', "\\n");
            writeln!(index, "note\t{name}\t{value}").map_err(IoError::other)?;
        }
        for (still, pointer, pressed) in &self.rows {
            let pressed = u8::from(*pressed);
            writeln!(
                index,
                "frame\t{still}\t{:.2}\t{:.2}\t{pressed}",
                pointer.x, pointer.y
            )
            .map_err(IoError::other)?;
        }
        write(self.dir.join("index.tsv"), index)?;
        println!(
            "{}: {} frames, {} stills",
            self.dir.display(),
            self.rows.len(),
            self.stills
        );
        Ok(())
    }
}
