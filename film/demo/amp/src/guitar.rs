use std::f32::consts::TAU;

pub const BEAT_SECONDS: f32 = 0.5;
pub const BAR_BEATS: f32 = 4.0;
pub const INTRO_BARS: usize = 1;
pub const LOOP_BARS: usize = 8;
pub const FINALE_BARS: usize = 13;
pub const ROOTS: [u8; 4] = [50, 46, 41, 48];
pub const CLIMB: [u8; 6] = [65, 69, 70, 72, 74, 76];
pub const SUMMIT: u8 = 77;

const STRUM_SECONDS: f32 = 0.014;
const RELEASE_SECONDS: f32 = 0.03;
const PEAK: f32 = 0.5;
const BITE: f32 = 14.0;
const LAST_RING: f32 = 1.7;
const LAST_BEATS: f32 = 20.0;

#[derive(Clone, Copy)]
struct Note {
    beat: f32,
    key: u8,
    beats: f32,
    velocity: f32,
    muted: bool,
    ring: f32,
}

const fn note(beat: f32, key: u8, beats: f32, velocity: f32) -> Note {
    Note {
        beat,
        key,
        beats,
        velocity,
        muted: false,
        ring: 1.0,
    }
}

const CHORDS: [[u8; 4]; 4] = [
    [50, 57, 62, 65],
    [46, 53, 58, 62],
    [41, 48, 53, 57],
    [48, 55, 60, 64],
];

const PICKED: [Note; 5] = [
    note(1.5, 57, 1.0, 0.7),
    note(2.0, 62, 1.0, 0.8),
    note(2.5, 65, 1.0, 0.75),
    note(3.0, 69, 0.5, 0.9),
    note(3.5, 67, 0.5, 0.8),
];

const LEADS: [[[Note; 4]; 4]; 2] = [
    [
        [
            note(1.5, 69, 0.5, 0.85),
            note(2.0, 72, 0.5, 0.9),
            note(2.5, 74, 1.5, 1.0),
            note(2.5, 62, 1.5, 0.6),
        ],
        [
            note(1.5, 74, 0.5, 0.85),
            note(2.0, 72, 0.5, 0.9),
            note(2.5, 70, 1.5, 1.0),
            note(2.5, 58, 1.5, 0.6),
        ],
        [
            note(1.5, 69, 0.5, 0.85),
            note(2.0, 72, 0.5, 0.9),
            note(2.5, 77, 1.5, 1.0),
            note(2.5, 65, 1.5, 0.6),
        ],
        [
            note(1.5, 76, 0.5, 0.85),
            note(2.0, 74, 0.5, 0.9),
            note(2.5, 72, 1.0, 1.0),
            note(3.5, 67, 0.5, 0.9),
        ],
    ],
    [
        [
            note(1.5, 74, 0.5, 0.85),
            note(2.0, 77, 0.5, 0.9),
            note(2.5, 81, 1.5, 1.0),
            note(2.5, 69, 1.5, 0.6),
        ],
        [
            note(1.5, 77, 0.5, 0.85),
            note(2.0, 74, 0.5, 0.9),
            note(2.5, 77, 1.5, 1.0),
            note(2.5, 65, 1.5, 0.6),
        ],
        [
            note(1.5, 72, 0.5, 0.85),
            note(2.0, 77, 0.5, 0.9),
            note(2.5, 81, 1.5, 1.0),
            note(2.5, 69, 1.5, 0.6),
        ],
        [
            note(1.5, 79, 0.5, 0.85),
            note(2.0, 76, 0.5, 0.9),
            note(2.5, 74, 1.0, 1.0),
            note(3.5, 72, 0.5, 0.9),
        ],
    ],
];

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

pub fn hertz(key: u8) -> f32 {
    440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0)
}

fn pluck(track: &mut [f32], rate: f32, delay: f32, played: Note, noise: &mut Noise) {
    let cents = noise.next() * 2.5;
    let pitch = hertz(played.key) * 2f32.powf(cents / 1200.0);
    let period = rate / pitch;
    let damping = if played.muted {
        0.5
    } else {
        0.32 + 0.1 * (1.0 - played.velocity)
    };
    let length = (period - damping - 0.1).floor() as usize;
    let fraction = period - damping - length as f32;
    let tuning = (1.0 - fraction) / (1.0 + fraction);
    let sustain = if played.muted {
        0.42
    } else {
        played.ring * (5.5 - f32::from(played.key.saturating_sub(40)) * 0.07)
    };
    let feedback = 10f32.powf(-3.0 / (sustain * pitch));
    let mut string = vec![0.0; length];
    let pick = 0.16 + 0.04 * noise.next();
    let brightness = if played.muted { 0.5 } else { 1.0 } * (0.25 + 0.6 * played.velocity);
    let mut colour = -0.5;
    for (index, sample) in string.iter_mut().enumerate() {
        let along = index as f32 / length as f32;
        let shape = if along < pick {
            along / pick
        } else {
            (1.0 - along) / (1.0 - pick)
        };
        colour += brightness * (shape - 0.5 + 0.04 * noise.next() - colour);
        *sample = colour * played.velocity;
    }
    let mean = string.iter().sum::<f32>() / length as f32;
    for sample in &mut string {
        *sample -= mean;
    }
    let start = ((played.beat * BEAT_SECONDS + delay) * rate) as usize;
    let release = (RELEASE_SECONDS * rate) as usize;
    let sounding = (played.beats * BEAT_SECONDS * rate) as usize;
    let held = sounding.saturating_sub(release);
    let (mut at, mut previous, mut passed_in, mut passed_out) = (0, 0.0, 0.0, 0.0);
    for (index, slot) in track.iter_mut().skip(start).take(sounding).enumerate() {
        let out = string[at];
        let damped = (1.0 - damping) * out + damping * previous;
        previous = out;
        let tuned = tuning * damped + passed_in - tuning * passed_out;
        passed_in = damped;
        passed_out = tuned;
        string[at] = tuned * feedback;
        at = (at + 1) % length;
        let fade = if index < held {
            1.0
        } else {
            1.0 - (index - held) as f32 / release as f32
        };
        *slot += out * fade;
    }
}

fn perform(notes: &[(Note, f32)], bars: usize, rate: f32) -> Vec<f32> {
    let seconds = bars as f32 * BAR_BEATS * BEAT_SECONDS;
    let mut track = vec![0.0; (seconds * rate) as usize];
    let mut noise = Noise(0x9e37_79b9);
    for (played, delay) in notes {
        pluck(&mut track, rate, *delay, *played, &mut noise);
    }
    let (mut low, mut band) = (0.0, 0.0);
    let pickup = 2.0 * (TAU * 3200.0 / rate * 0.5).sin();
    let resonance = 1.0 / 1.2;
    let (mut body, mut before) = (0.0, 0.0);
    let lift = 1.0 - (-TAU * 60.0 / rate).exp();
    for sample in &mut track {
        let bite = *sample + BITE * (*sample - before);
        before = *sample;
        low += pickup * band;
        let high = bite - low - resonance * band;
        band += pickup * high;
        body += lift * (low - body);
        *sample = low - body;
    }
    let loudest = track.iter().fold(1e-6f32, |peak, x| peak.max(x.abs()));
    for sample in &mut track {
        *sample *= PEAK / loudest;
    }
    track
}

fn strum(notes: &mut Vec<(Note, f32)>, beat: f32, keys: &[u8], beats: f32, velocity: f32) {
    for (string, key) in keys.iter().enumerate() {
        let played = note(beat, *key, beats, velocity - string as f32 * 0.06);
        notes.push((played, string as f32 * STRUM_SECONDS));
    }
}

fn let_ring(notes: &mut [(Note, f32)], from: usize) {
    for (played, _) in &mut notes[from..] {
        played.ring = LAST_RING;
    }
}

pub struct Take {
    pub samples: Vec<f32>,
    pub intro: usize,
}

impl Take {
    pub fn at(&self, position: usize) -> f32 {
        if position < self.samples.len() {
            self.samples[position]
        } else {
            let lap = self.samples.len() - self.intro;
            self.samples[self.intro + (position - self.samples.len()) % lap]
        }
    }
}

pub fn riff(sample_rate: f32) -> Take {
    let mut notes = Vec::new();
    strum(&mut notes, 0.0, &CHORDS[0], 3.0, 0.95);
    notes.extend(PICKED.map(|played| (played, 0.0)));
    for bar in INTRO_BARS..INTRO_BARS + LOOP_BARS {
        let start = bar as f32 * BAR_BEATS;
        strum(&mut notes, start, &CHORDS[bar % 4][..3], 1.5, 0.95);
        let line = LEADS[((bar - INTRO_BARS) / 4) % 2][bar % 4];
        notes.extend(line.map(|played| {
            let moved = Note {
                beat: start + played.beat,
                ..played
            };
            (moved, 0.0)
        }));
    }
    Take {
        samples: perform(&notes, INTRO_BARS + LOOP_BARS, sample_rate),
        intro: (INTRO_BARS as f32 * BAR_BEATS * BEAT_SECONDS * sample_rate) as usize,
    }
}

pub fn finale(sample_rate: f32) -> Vec<f32> {
    let mut notes = Vec::new();
    for (bar, root) in ROOTS.iter().enumerate() {
        for eighth in 0..8 {
            let beat = bar as f32 * BAR_BEATS + eighth as f32 * 0.5;
            let accent = if eighth % 4 == 0 { 0.12 } else { 0.0 };
            let build = 0.72 + 0.16 * (bar as f32 * 8.0 + eighth as f32) / 32.0 + accent;
            for key in [*root, root + 7] {
                let chug = Note {
                    muted: true,
                    ..note(beat, key, 0.5, build)
                };
                notes.push((chug, 0.0));
            }
        }
    }
    let rise = [ROOTS[0], ROOTS[1], ROOTS[3], ROOTS[3]];
    for (bar, root) in rise.iter().enumerate() {
        let beat = (4 + bar) as f32 * BAR_BEATS;
        strum(&mut notes, beat, &[*root, root + 7, root + 12], 4.0, 0.85);
    }
    let climb = [
        (16.5, 1.5, CLIMB[0]),
        (18.0, 2.0, CLIMB[1]),
        (20.5, 3.5, CLIMB[2]),
        (24.5, 1.5, CLIMB[3]),
        (26.0, 2.0, CLIMB[4]),
        (28.0, 2.0, CLIMB[5]),
        (30.0, 2.0, CLIMB[5]),
    ];
    notes.extend(climb.map(|(beat, beats, key)| (note(beat, key, beats, 1.0), 0.0)));
    let last = notes.len();
    strum(&mut notes, 32.0, &[41, 48, 53, 69], LAST_BEATS, 0.95);
    notes.push((note(32.0, SUMMIT, LAST_BEATS, 1.0), 4.0 * STRUM_SECONDS));
    let_ring(&mut notes, last);
    perform(&notes, FINALE_BARS, sample_rate)
}
