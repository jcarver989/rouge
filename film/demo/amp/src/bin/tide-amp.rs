use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, BuildStreamError, DefaultStreamConfigError, PlayStreamError, SampleFormat,
    StreamConfig, default_host,
};
use rouge::AppError;
use rouge::prelude::*;
use rouge::render::surface_channel;
use std::env::args;
use std::sync::Arc;
use std::thread::spawn;
use thiserror::Error;
use tide_amp::dsp::Controls;
use tide_amp::player::{BLOCK, Player};
use tide_amp::scope::{HISTORY, Scope};
use tide_amp::tape::Tape;
use tide_amp::view::{Engine, amp};

#[derive(Debug, Error)]
enum AmpError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error("no audio output device")]
    NoOutput,
    #[error("the output device does not take 32-bit float samples")]
    Format,
    #[error(transparent)]
    Config(#[from] DefaultStreamConfigError),
    #[error(transparent)]
    Build(#[from] BuildStreamError),
    #[error(transparent)]
    Play(#[from] PlayStreamError),
}

fn main() -> Result<(), AmpError> {
    let silent = args().any(|arg| arg == "--silent");
    let controls = Arc::new(Controls::default());
    let tape = Arc::new(Tape::new(HISTORY * 2));
    let device = default_host()
        .default_output_device()
        .ok_or(AmpError::NoOutput)?;
    let supported = device.default_output_config()?;
    if supported.sample_format() != SampleFormat::F32 {
        return Err(AmpError::Format);
    }
    let sample_rate = supported.sample_rate().0 as f32;
    let channels = usize::from(supported.channels());
    let open = |buffer_size: BufferSize| {
        let config = StreamConfig {
            buffer_size,
            ..supported.config()
        };
        let mut player = Player::new(sample_rate, controls.clone(), tape.clone());
        device.build_output_stream(
            &config,
            move |out: &mut [f32], _| {
                player.fill(out, channels);
                if silent {
                    out.fill(0.0);
                }
            },
            |error| eprintln!("tide-amp: {error}"),
            None,
        )
    };
    let stream = open(BufferSize::Fixed(BLOCK as u32)).or_else(|_| open(BufferSize::Default))?;
    stream.play()?;
    let (producer, source) = surface_channel();
    spawn(move || Scope::new(producer, tape).run());
    let engine = Engine {
        sample_rate,
        block: BLOCK,
    };
    let options = WindowOptions::default()
        .title("Tide Amp")
        .size(1280.0, 720.0);
    App::new()
        .window(options, move || amp(controls, source, engine))
        .run()?;
    Ok(())
}
