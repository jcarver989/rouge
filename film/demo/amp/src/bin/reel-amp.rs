use rouge::core::testing::TestError;
use rouge::prelude::*;
use rouge::render::surface_channel;
use shoot::{FPS, Shoot, ShootError};
use std::env::args;
use std::fs::{read, write};
use std::io::Error as IoError;
use std::sync::Arc;
use std::time::Instant;
use thiserror::Error;
use tide_amp::dsp::{Amp, Controls, Knob};
use tide_amp::guitar::{Take, finale};
use tide_amp::player::{BLOCK, Player};
use tide_amp::scope::{HISTORY, Scope};
use tide_amp::tape::Tape;
use tide_amp::view::{Engine, amp};

const RATE: u32 = 48_000;
const PER_FRAME: usize = RATE as usize / FPS as usize;
const LEAD_SECONDS: f64 = 0.5;
const REEL_SECONDS: f64 = 23.0;
const TURN_SECONDS: f64 = 2.0;
const TURNED_SECONDS: f64 = 3.5;
const TONE_SECONDS: f64 = 14.6;
const TONED_SECONDS: f64 = 15.5;
const TREBLE_TO: f32 = 7.0;
const FINALE_PEAK: f32 = 0.708;
const TAIL_SECONDS: f64 = 3.0;
const GAIN_TO: f32 = 8.0;
const TRAVEL: f32 = 160.0;

#[derive(Debug, Error)]
enum ReelError {
    #[error(transparent)]
    Shoot(#[from] ShootError),
    #[error(transparent)]
    Test(#[from] TestError),
    #[error(transparent)]
    Io(#[from] IoError),
    #[error("the keynote bass must contain 12 seconds of mono 48 kHz f32 audio")]
    BassLength,
}

struct Stage {
    shoot: Shoot,
    player: Player,
    scope: Scope,
    audio: Vec<f32>,
    frames: usize,
}

impl Stage {
    fn sound(&mut self) {
        let start = self.audio.len();
        self.audio.resize(start + PER_FRAME, 0.0);
        self.player.render(&mut self.audio[start..]);
    }

    fn show(&mut self) -> Result<(), ShootError> {
        if self.scope.pump() == 0 && !self.scope.paint() {
            self.shoot.ui().wait()?;
            let painted = self.scope.pump() > 0 || self.scope.paint();
            self.shoot
                .claim(painted, "the scope paints a frame for every reel frame")?;
        }
        Ok(())
    }

    fn frame(&mut self) -> Result<(), ShootError> {
        self.shoot.ui().advance(0.0);
        self.sound();
        self.show()?;
        self.frames += 1;
        self.shoot.frame()
    }

    fn hold(&mut self, seconds: f64) -> Result<(), ShootError> {
        for _ in 0..(seconds * FPS).round() as usize {
            self.frame()?;
        }
        Ok(())
    }

    fn until(&mut self, seconds: f64) -> Result<(), ShootError> {
        while (self.frames as f64) < seconds * FPS {
            self.frame()?;
        }
        Ok(())
    }

    fn glide_until(&mut self, to: Point, seconds: f64) -> Result<(), ShootError> {
        let left = seconds - self.frames as f64 / FPS;
        self.glide(to, left)
    }

    fn glide(&mut self, to: Point, seconds: f64) -> Result<(), ShootError> {
        let from = self.shoot.pointer();
        let frames = ((seconds * FPS).round() as usize).max(1);
        for frame in 1..=frames {
            let t = frame as f32 / frames as f32;
            let eased = t * t * (3.0 - 2.0 * t);
            self.shoot.place(Point::new(
                from.x + (to.x - from.x) * eased,
                from.y + (to.y - from.y) * eased,
            ));
            self.frame()?;
        }
        Ok(())
    }
}

fn spot(rect: Rect) -> String {
    format!(
        "{} {} {} {}",
        rect.origin.x, rect.origin.y, rect.size.width, rect.size.height
    )
}

fn wave(samples: &[f32]) -> Vec<u8> {
    let data = samples.len() as u32 * 3;
    let mut bytes = Vec::with_capacity(44 + data as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * 3).to_le_bytes());
    bytes.extend_from_slice(&3u16.to_le_bytes());
    bytes.extend_from_slice(&24u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * 8_388_607.0).round() as i32;
        bytes.extend_from_slice(&value.to_le_bytes()[..3]);
    }
    bytes
}

fn stem() -> Vec<f32> {
    let guitar = finale(RATE as f32);
    let controls = Controls::default();
    let mut amp = Amp::new(RATE as f32);
    let ring = RATE as usize / 2;
    let mut out = vec![0.0; guitar.len() + ring];
    let silence = [0.0; BLOCK];
    for (index, block) in out.chunks_mut(BLOCK).enumerate() {
        let start = index * BLOCK;
        let seconds = start as f32 / RATE as f32;
        let gain = if seconds < 7.9 {
            5.0 + 0.8 * seconds / 8.0
        } else if seconds < 16.0 {
            5.8 + 2.2 * ((seconds - 7.9) / 0.1).min(1.0)
        } else {
            6.5
        };
        controls.set(Knob::Gain, gain);
        let end = (start + block.len()).min(guitar.len());
        let dry = if start < end {
            &guitar[start..end]
        } else {
            &silence[..block.len()]
        };
        amp.process(&controls, dry, &mut block[..dry.len()]);
    }
    let fade = RATE as usize;
    let total = out.len();
    for (index, sample) in out[total - fade..].iter_mut().enumerate() {
        *sample *= 1.0 - index as f32 / fade as f32;
    }
    let loudest = out.iter().fold(1e-6f32, |peak, x| peak.max(x.abs()));
    for sample in &mut out {
        *sample *= FINALE_PEAK / loudest;
    }
    out
}

fn main() -> Result<(), ReelError> {
    let controls = Arc::new(Controls::default());
    let tape = Arc::new(Tape::new(HISTORY * 2));
    let (producer, source) = surface_channel();
    let engine = Engine {
        sample_rate: RATE as f32,
        block: BLOCK,
    };
    let lead = (LEAD_SECONDS * f64::from(RATE)) as usize;
    let keynote = args().nth(1).as_deref() == Some("--keynote");
    let player = if keynote {
        let dry = read("build/keynote/bass.f32")?;
        let (frames, rest) = dry.as_chunks::<4>();
        if !rest.is_empty() || frames.len() != RATE as usize * 12 {
            return Err(ReelError::BassLength);
        }
        let samples = frames.iter().copied().map(f32::from_le_bytes).collect();
        Player::from_take(
            RATE as f32,
            controls.clone(),
            tape.clone(),
            Take { samples, intro: 0 },
        )
    } else {
        Player::new(RATE as f32, controls.clone(), tape.clone()).after(lead)
    };
    let scope = Scope::new(producer, tape.clone());
    let view = controls.clone();
    let name = if keynote { "keynote/amp" } else { "amp" };
    let mut shoot = Shoot::new(name, move || amp(view, source, engine))?;
    shoot.ui().draw()?;
    let mut stage = Stage {
        shoot,
        player,
        scope,
        audio: Vec::new(),
        frames: 0,
    };
    let screen = stage.shoot.rect("scope")?;
    let dial = stage.shoot.rect("gain")?;
    let row = stage.shoot.rect("knobs")?;
    stage.shoot.note("scope", spot(screen));
    stage.shoot.note("gain", spot(dial));
    stage.shoot.note("knobs", spot(row));
    stage.shoot.note("sample_rate", RATE);
    stage.shoot.note("block", BLOCK);
    stage.shoot.note("samples_per_frame", PER_FRAME);
    let treble = stage.shoot.rect("treble")?;
    stage.shoot.note("treble", spot(treble));
    let grip = Point::new(dial.center().x, dial.center().y + 14.0);
    let tone = Point::new(treble.center().x, treble.center().y + 14.0);
    let rest = Point::new(tone.x + 84.0, tone.y + 76.0);
    stage.shoot.place(Point::new(grip.x + 78.0, grip.y + 64.0));

    if !keynote {
        stage.until(LEAD_SECONDS)?;
    }
    stage.shoot.mark("play");
    stage.until(1.3)?;
    stage.glide_until(grip, 1.85)?;
    stage.until(TURN_SECONDS)?;
    let gain_from = controls.get(Knob::Gain);
    stage.shoot.mark("turn");
    stage.shoot.press();
    stage.frame()?;
    let travel = (GAIN_TO - gain_from) / Knob::MAX * TRAVEL;
    stage.glide_until(Point::new(grip.x, grip.y - travel), TURNED_SECONDS)?;
    stage.shoot.mark("turned");
    stage.hold(0.25)?;
    stage.shoot.release();
    stage.frame()?;
    let gain_to = controls.get(Knob::Gain);
    let shown = stage.shoot.ui().text_of("gain-value");
    stage.shoot.note("gain_from", gain_from);
    stage.shoot.note("gain_to", gain_to);
    stage.shoot.claim(
        (gain_to - GAIN_TO).abs() < 0.05 && shown.as_deref() == Some("8.0"),
        "dragging the knob sets the gain the audio thread reads",
    )?;
    stage.glide(rest, 1.2)?;

    stage.shoot.ui().advance(0.0);
    stage.sound();
    let surfaces = stage.shoot.ui().surfaces()?.stats();
    let before = stage.shoot.ui().stats();
    stage.show()?;
    let drawn = stage.shoot.ui().draw()?;
    let after = stage.shoot.ui().stats();
    let latched = stage.shoot.ui().surfaces()?.stats();
    stage.frames += 1;
    stage.shoot.frame()?;
    let work = (
        after.layouts - before.layouts,
        after.paints - before.paints,
        after.reactive.effects_run - before.reactive.effects_run,
    );
    stage.shoot.note("surface_frame_layouts", work.0);
    stage.shoot.note("surface_frame_paints", work.1);
    stage.shoot.note("surface_frame_effects", work.2);
    stage.shoot.note(
        "surface_frame_image_bytes_uploaded",
        drawn.image_bytes_uploaded,
    );
    stage.shoot.note(
        "surface_frame_instance_bytes_uploaded",
        drawn.instance_bytes_uploaded,
    );
    stage
        .shoot
        .note("surface_frame_surfaces_sampled", drawn.surfaces);
    stage.shoot.note(
        "surface_frames_latched_in_one_frame",
        latched.frames_latched - surfaces.frames_latched,
    );
    stage.shoot.claim(
        work == (0, 0, 0) && drawn.image_bytes_uploaded == 0 && drawn.surfaces == 1,
        "a scope frame costs no layout, no paint, no effect and no pixel upload",
    )?;

    if keynote {
        stage.until(12.0)?;
        write("build/keynote/amp.wav", wave(&stage.audio))?;
        stage.shoot.finish()?;
        return Ok(());
    }
    stage.until(14.0)?;
    stage.glide_until(tone, 14.5)?;
    stage.until(TONE_SECONDS)?;
    let treble_from = controls.get(Knob::Treble);
    stage.shoot.mark("tone");
    stage.shoot.press();
    stage.frame()?;
    let lift = (TREBLE_TO - treble_from) / Knob::MAX * TRAVEL;
    stage.glide_until(Point::new(tone.x, tone.y - lift), TONED_SECONDS)?;
    stage.shoot.mark("toned");
    stage.hold(0.2)?;
    stage.shoot.release();
    stage.frame()?;
    let treble_to = controls.get(Knob::Treble);
    stage.shoot.note("treble_from", treble_from);
    stage.shoot.note("treble_to", treble_to);
    stage.shoot.claim(
        (treble_to - TREBLE_TO).abs() < 0.05,
        "dragging the treble knob sets the tone the audio thread reads",
    )?;
    stage.glide(rest, 1.0)?;
    stage.until(REEL_SECONDS)?;
    stage.shoot.mark("end");
    let size = stage.scope.size();
    stage
        .shoot
        .note("scope_pixels", format!("{} {}", size.0, size.1));
    stage
        .shoot
        .note("scope_frames_painted", stage.scope.painted());
    let submitted = stage.shoot.ui().surfaces()?.stats();
    stage
        .shoot
        .note("surface_frames_submitted", submitted.frames_submitted);
    stage
        .shoot
        .note("surface_frames_latched", submitted.frames_latched);

    let tail = (TAIL_SECONDS * f64::from(RATE)) as usize;
    let start = stage.audio.len();
    stage.audio.resize(start + tail, 0.0);
    stage.player.render(&mut stage.audio[start..]);
    let fade = RATE as usize;
    let total = stage.audio.len();
    for (index, sample) in stage.audio[total - fade..].iter_mut().enumerate() {
        let left = 1.0 - index as f32 / fade as f32;
        *sample *= left * left;
    }
    let peak = stage.audio.iter().fold(0.0f32, |peak, x| peak.max(x.abs()));
    stage
        .shoot
        .note("audio_seconds", total as f64 / f64::from(RATE));
    stage.shoot.note("audio_peak_dbfs", 20.0 * peak.log10());
    stage.shoot.claim(
        stage.audio.iter().all(|x| x.is_finite()) && peak < 0.89,
        "the rendered audio is finite and peaks below -1 dBFS",
    )?;
    write("build/amp/amp.wav", wave(&stage.audio))?;

    let stem = stem();
    let loudest = stem.iter().fold(0.0f32, |peak, x| peak.max(x.abs()));
    stage
        .shoot
        .note("finale_seconds", stem.len() as f64 / f64::from(RATE));
    stage.shoot.note("finale_peak_dbfs", 20.0 * loudest.log10());
    stage.shoot.note(
        "finale_lead",
        "F4 A4 | Bb4 | C5 D5 | E5 E5 | F5 over F2 C3 F3 A4",
    );
    stage.shoot.note(
        "finale_gain",
        "5.0 to 5.8 over 0-8 s, 8.0 over 8-16 s, 6.5 from 16 s",
    );
    stage.shoot.claim(
        stem.iter().all(|x| x.is_finite()) && (loudest - FINALE_PEAK).abs() < 0.01,
        "the finale stem is finite and peaks at -3 dBFS",
    )?;
    write("build/amp/finale.wav", wave(&stem))?;
    stage.shoot.note(
        "changed_riff",
        "one picked Dm bar, then an 8-bar loop (Bb F C Dm twice) of power chords and lead; bars stay on the 2 s grid",
    );
    stage.shoot.note(
        "changed_tail",
        "amp.wav keeps playing the loop through the 3 s tail and fades over its last second",
    );
    stage.shoot.note(
        "reel_vs_live",
        "reel: the director renders 800 samples and paints one scope frame per film frame on one thread; live: cpal callback thread and a scope thread",
    );

    let bench = Arc::new(Controls::default());
    bench.set(Knob::Gain, GAIN_TO);
    let mut timed = Player::new(RATE as f32, bench, Arc::new(Tape::new(HISTORY)));
    let mut block = [0.0; BLOCK];
    let blocks = 4000;
    let began = Instant::now();
    for _ in 0..blocks {
        timed.render(&mut block);
    }
    let micros = began.elapsed().as_secs_f64() * 1e6 / f64::from(blocks);
    let budget = BLOCK as f64 / f64::from(RATE) * 1e6;
    stage.shoot.note("dsp_us_per_block", format!("{micros:.1}"));
    stage
        .shoot
        .note("block_us_of_audio", format!("{budget:.1}"));
    stage
        .shoot
        .note("realtime_factor", format!("{:.1}", budget / micros));
    stage.shoot.note("dsp_profile", "dev, opt-level 1");
    stage.shoot.claim(
        micros * 4.0 < budget,
        "a block is processed at least 4x faster than it plays",
    )?;
    stage.shoot.finish()?;
    Ok(())
}
