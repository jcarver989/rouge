use rouge::core::testing::{TestResult, TestUi};
use rouge::prelude::Point;
use rouge::render::surface_channel;
use rouge::widgets::testing::component_test;
use std::sync::Arc;
use tide_amp::dsp::{Amp, Controls, Knob};
use tide_amp::guitar::{
    BAR_BEATS, BEAT_SECONDS, CLIMB, FINALE_BARS, INTRO_BARS, LOOP_BARS, ROOTS, SUMMIT, finale,
    hertz, riff,
};
use tide_amp::player::{BLOCK, Player};
use tide_amp::scope::{HISTORY, POINTS, trace};
use tide_amp::tape::Tape;
use tide_amp::view::{Engine, amp};

const RATE: f32 = 48_000.0;

#[test]
fn more_gain_adds_harmonics() {
    let clean = harmonics(2.0);
    let driven = harmonics(9.0);
    assert!(
        driven > clean * 4.0,
        "harmonic share rose from {clean} to {driven}"
    );
}

#[test]
fn output_stays_bounded_at_every_setting() {
    let controls = Controls::default();
    for knob in Knob::ALL {
        controls.set(knob, Knob::MAX);
    }
    let mut amp = Amp::new(RATE);
    let input: Vec<f32> = (0..48_000)
        .map(|n| if n % 97 < 48 { 4.0 } else { -4.0 })
        .collect();
    let mut output = vec![0.0; input.len()];
    amp.process(&controls, &input, &mut output);
    assert!(output.iter().all(|x| x.is_finite() && x.abs() < 0.9));
}

#[test]
fn the_riff_keeps_two_second_bars_over_its_chord_roots() {
    let take = riff(RATE);
    let bar = (BAR_BEATS * BEAT_SECONDS * RATE) as usize;
    assert_eq!(bar, 96_000);
    assert_eq!(take.intro, INTRO_BARS * bar);
    assert_eq!(take.samples.len(), (INTRO_BARS + LOOP_BARS) * bar);
    assert_eq!(take.at(take.samples.len()), take.samples[take.intro]);
    for index in 0..INTRO_BARS + LOOP_BARS {
        let root = hertz(ROOTS[index % 4]);
        let chord = &take.samples[index * bar + 2_400..index * bar + 26_400];
        let (at_root, between) = (tone(chord, root), tone(chord, root * 1.4));
        assert!(at_root > between * 8.0, "bar {index}: {at_root} {between}");
    }
}

#[test]
fn the_finale_climbs_to_the_note_below_its_last_chord() {
    let guitar = finale(RATE);
    let bar = (BAR_BEATS * BEAT_SECONDS * RATE) as usize;
    assert_eq!(guitar.len(), FINALE_BARS * bar);
    assert!(CLIMB.is_sorted() && CLIMB[5] + 1 == SUMMIT);
    let leading = &guitar[15 * 48_000 + 2_400..16 * 48_000 - 2_400];
    let resolved = &guitar[16 * 48_000 + 4_800..18 * 48_000];
    let (before, after) = (hertz(CLIMB[5]), hertz(SUMMIT));
    assert!(tone(leading, before) > tone(leading, after) * 4.0);
    assert!(tone(resolved, after) > tone(resolved, before) * 4.0);
    assert!(tone(resolved, hertz(41)) > tone(resolved, hertz(41) * 1.4) * 8.0);
}

#[test]
fn the_player_feeds_the_scope_what_it_plays() {
    let tape = Arc::new(Tape::new(HISTORY * 2));
    let mut player = Player::new(RATE, Arc::new(Controls::default()), tape.clone());
    let mut played = vec![0.0; 9_600];
    player.render(&mut played);
    let mut seen = vec![0.0; HISTORY];
    tape.latest(&mut seen);
    assert_eq!(seen, played[played.len() - HISTORY..]);
    let points = trace(&seen);
    assert_eq!(points.len(), POINTS);
    assert!(points.iter().any(|point| point.abs() > 0.02));
}

#[rouge::test]
fn turning_a_knob_reaches_the_audio_controls() -> TestResult {
    let controls = Arc::new(Controls::default());
    let (_producer, source) = surface_channel();
    let view = controls.clone();
    let engine = Engine {
        sample_rate: RATE,
        block: BLOCK,
    };
    let mut ui: TestUi = component_test()
        .size(1280.0, 720.0)
        .build(move || amp(view, source, engine));
    assert_eq!(ui.text_of("gain-value").as_deref(), Some("3.0"));
    let grip = ui.center_of("gain")?;
    ui.drag(grip, Point::new(grip.x, grip.y - 80.0));
    assert_eq!(ui.text_of("gain-value").as_deref(), Some("8.0"));
    assert_eq!(controls.get(Knob::Gain), 8.0);
    assert_eq!(controls.get(Knob::Master), Knob::Master.initial());
    Ok(())
}

fn tone(samples: &[f32], hertz: f32) -> f32 {
    let (mut real, mut imaginary) = (0.0f64, 0.0f64);
    for (n, sample) in samples.iter().enumerate() {
        let phase = std::f64::consts::TAU * f64::from(hertz) * n as f64 / f64::from(RATE);
        real += f64::from(*sample) * phase.cos();
        imaginary += f64::from(*sample) * phase.sin();
    }
    (real.hypot(imaginary) / samples.len() as f64) as f32
}

fn harmonics(gain: f32) -> f32 {
    let controls = Controls::default();
    controls.set(Knob::Gain, gain);
    let mut amp = Amp::new(RATE);
    let input: Vec<f32> = (0..48_000)
        .map(|n| 0.2 * (std::f32::consts::TAU * 220.0 * n as f32 / RATE).sin())
        .collect();
    let mut output = vec![0.0; input.len()];
    amp.process(&controls, &input, &mut output);
    let settled = &output[24_000..];
    let overtones: f32 = (2..=8).map(|n| tone(settled, 220.0 * n as f32)).sum();
    overtones / tone(settled, 220.0)
}
