mod art;
mod charts;
mod cloud;
mod gallery;
mod live;
mod proof;
mod scenes;
mod scrub;

use art::{BLACK, COPY, Stage};
use rouge::core::testing::TestError;
use rouge::core::{ImageError, ImageLoadError, decode_image};
use rouge::prelude::*;
use rouge::widgets::testing::component_test;
pub use scrub::LAST;
use serde_json::Value;
use std::collections::HashMap;
use std::fs::read;
use std::io::Error as IoError;
use std::path::Path as Directory;
use std::rc::Rc;
use std::sync::LazyLock;
use thiserror::Error;
use tide_canvas::{LAYERS, grouped};

pub const FPS: u32 = 60;
pub const FRAMES: u32 = 213 * FPS;
static ENDING: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../keynote/ending.json")).expect("native end card")
});

pub fn slogan() -> &'static str {
    ENDING["slogan"].as_str().expect("native slogan")
}

static STARTS: LazyLock<Vec<u32>> = LazyLock::new(|| {
    COPY["chapters"]
        .as_array()
        .expect("chapters")
        .iter()
        .map(|cue| (cue[0].as_f64().expect("time") * FPS as f64).round() as u32)
        .collect()
});
pub fn chapter(frame: u32) -> usize {
    STARTS.partition_point(|&start| start <= frame) - 1
}
#[derive(Clone, Copy)]
struct Clock(Signal<u32>);
impl Clock {
    fn time(self) -> f32 {
        self.0.get() as f32 / FPS as f32
    }
}

#[derive(Debug, Error)]
pub enum AssetError {
    #[error("Could not load {0}: {1}")]
    File(String, #[source] IoError),
    #[error(transparent)]
    Image(#[from] ImageLoadError),
    #[error(transparent)]
    Pixels(#[from] ImageError),
    #[error(transparent)]
    Demo(#[from] TestError),
}
type Assets = HashMap<String, ImageData>;
#[derive(Clone)]
pub struct Film {
    assets: Rc<Assets>,
    counters: Rc<str>,
}

fn preflight(relief: ImageData) -> Result<String, TestError> {
    let _runtime = Runtime::new().enter();
    let test = || component_test().size(1280., 720.);
    let mut day = test().build(move || daybreak::daybreak(relief));
    day.play(art::words("demos", 8))?;
    day.play(art::words("demos", 9))?;
    let camera = signal(live::fly(162.));
    let mut canvas = test().build(move || tide_canvas::with_camera(false, camera));
    let (_, work) = canvas.measure(|ui| {
        for frame in 0..=180 {
            camera.set_if_changed(live::fly(162.5 + frame as f32 / FPS as f32));
            ui.advance(1. / FPS as f64);
        }
    })?;
    Ok(format!(
        "{} layers    ·    {} layouts    ·    {} paints",
        grouped(LAYERS),
        work.frame.layouts,
        work.frame.paints
    ))
}

impl Film {
    pub fn plates() -> impl Iterator<Item = String> {
        let names = [
            "atom",
            "orbit-0",
            "orbit-1",
            "orbit-2",
            "silicon",
            "silicon-close",
            "silicon-macro",
            "enamel",
            "ruby-0",
            "ruby-1",
            "ruby-2",
            "ruby-3",
            "phone",
            "notebook",
            "ridge",
        ];
        names
            .map(|n| format!("{n}.png"))
            .into_iter()
            .chain((0..69).map(|i| format!("pull-{i:02}.png")))
            .chain(["night.jpg".into(), "light.jpg".into()])
    }

    pub fn load(dir: &Directory) -> Result<Self, AssetError> {
        let mut assets = Assets::new();
        for file in Self::plates() {
            let path = dir.join(&file);
            let bytes = read(&path).map_err(|e| AssetError::File(path.display().to_string(), e))?;
            assets.insert(file, decode_image(&bytes)?);
        }
        assets.insert(
            "titlebar".into(),
            decode_image(include_bytes!("../assets/titlebar.png"))?,
        );
        assets.insert("relief".into(), daybreak::relief()?);
        assets.insert("photo".into(), tide_photo::photograph()?);
        for name in ["glow", "up", "down"] {
            let w = if name == "glow" { 256 } else { 1 };
            let mut rgba = Vec::new();
            for y in 0..256 {
                for x in 0..w {
                    let v = y as f32 / 255.;
                    let u = x as f32 / 255.;
                    let alpha = match name {
                        "up" => 1. - v,
                        "down" => v,
                        _ => (1. - 2. * (u - 0.5).hypot(v - 0.5)).max(0.).powf(2.4),
                    };
                    rgba.extend([255, 255, 255, (alpha * 255.).round() as u8])
                }
            }
            assets.insert(name.into(), ImageData::rgba8(w, 256, rgba)?);
        }
        let counters = preflight(assets["relief"].clone())?;
        Ok(Self {
            assets: Rc::new(assets),
            counters: counters.into(),
        })
    }
    fn stage(&self, frame: Signal<u32>) -> Div {
        let clock = Clock(frame);
        let scene = memo(move || chapter(frame.get()));
        let paint = |front: bool| {
            let assets = self.assets.clone();
            let counters = self.counters.clone();
            canvas(move |p| {
                let mut stage = Stage {
                    p,
                    assets: &assets,
                    t: clock.time(),
                };
                if front {
                    stage.foreground(scene.get(), &counters)
                } else {
                    stage.background(scene.get())
                }
            })
            .absolute()
            .inset(0.)
            .element(|d| d.pass_through())
        };
        let assets = self.assets.clone();
        div()
            .absolute()
            .w(1920.)
            .h(1080.)
            .overflow_hidden()
            .bg(Color::rgb(BLACK))
            .test_id("film")
            .child(paint(false))
            .child(dynamic(move || live::mount(scene.get(), clock, &assets)))
            .child(paint(true))
    }
    pub fn view(&self, frame: Signal<u32>) -> impl View + use<> {
        Theme::provide(UiPalette::dark());
        let stage = self.stage(frame).child(self.proof(frame));
        let size = window_size();
        div().size_full().overflow_hidden().bg(Color::BLACK).child(
            stage
                .left(move || (size.get().width - 1920.) / 2.)
                .top(move || (size.get().height - 1080.) / 2.)
                .scale(move || {
                    let s = size.get();
                    (s.width / 1920.).min(s.height / 1080.)
                }),
        )
    }
}
