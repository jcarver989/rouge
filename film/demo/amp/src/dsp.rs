use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicU32, Ordering};

const TAPS: usize = 64;
const PHASES: usize = 4;
const PER_PHASE: usize = TAPS / PHASES;
const SMOOTHING_SECONDS: f32 = 0.02;
const CEILING: f32 = 0.85;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    Gain,
    Bass,
    Mid,
    Treble,
    Master,
}

impl Knob {
    pub const ALL: [Knob; 5] = [
        Knob::Gain,
        Knob::Bass,
        Knob::Mid,
        Knob::Treble,
        Knob::Master,
    ];
    pub const MAX: f32 = 10.0;

    pub const fn label(self) -> &'static str {
        match self {
            Knob::Gain => "Gain",
            Knob::Bass => "Bass",
            Knob::Mid => "Mid",
            Knob::Treble => "Treble",
            Knob::Master => "Master",
        }
    }

    pub const fn id(self) -> &'static str {
        match self {
            Knob::Gain => "gain",
            Knob::Bass => "bass",
            Knob::Mid => "mid",
            Knob::Treble => "treble",
            Knob::Master => "master",
        }
    }

    pub const fn initial(self) -> f32 {
        match self {
            Knob::Gain => 3.0,
            Knob::Bass => 5.5,
            Knob::Mid => 4.5,
            Knob::Treble => 6.0,
            Knob::Master => 6.0,
        }
    }
}

#[derive(Debug)]
pub struct Controls {
    values: [AtomicU32; 5],
}

impl Default for Controls {
    fn default() -> Self {
        Controls {
            values: Knob::ALL.map(|knob| AtomicU32::new(knob.initial().to_bits())),
        }
    }
}

impl Controls {
    pub fn get(&self, knob: Knob) -> f32 {
        f32::from_bits(self.values[knob as usize].load(Ordering::Relaxed))
    }

    pub fn set(&self, knob: Knob, value: f32) {
        let value = value.clamp(0.0, Knob::MAX);
        self.values[knob as usize].store(value.to_bits(), Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn new(coefficients: [f32; 5]) -> Biquad {
        let mut biquad = Biquad::default();
        biquad.set(coefficients);
        biquad
    }

    fn set(&mut self, [b0, b1, b2, a1, a2]: [f32; 5]) {
        self.b = [b0, b1, b2];
        self.a = [a1, a2];
    }

    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

fn normalized(b: [f32; 3], a: [f32; 3]) -> [f32; 5] {
    [
        b[0] / a[0],
        b[1] / a[0],
        b[2] / a[0],
        a[1] / a[0],
        a[2] / a[0],
    ]
}

fn low_pass(rate: f32, hertz: f32, q: f32) -> [f32; 5] {
    let (sin, cos) = (TAU * hertz / rate).sin_cos();
    let alpha = sin / (2.0 * q);
    normalized(
        [(1.0 - cos) * 0.5, 1.0 - cos, (1.0 - cos) * 0.5],
        [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
    )
}

fn high_pass(rate: f32, hertz: f32, q: f32) -> [f32; 5] {
    let (sin, cos) = (TAU * hertz / rate).sin_cos();
    let alpha = sin / (2.0 * q);
    normalized(
        [(1.0 + cos) * 0.5, -(1.0 + cos), (1.0 + cos) * 0.5],
        [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
    )
}

fn peak(rate: f32, hertz: f32, q: f32, decibels: f32) -> [f32; 5] {
    let (sin, cos) = (TAU * hertz / rate).sin_cos();
    let alpha = sin / (2.0 * q);
    let gain = 10f32.powf(decibels / 40.0);
    normalized(
        [1.0 + alpha * gain, -2.0 * cos, 1.0 - alpha * gain],
        [1.0 + alpha / gain, -2.0 * cos, 1.0 - alpha / gain],
    )
}

fn shelf(rate: f32, hertz: f32, decibels: f32, high: bool) -> [f32; 5] {
    let (sin, cos) = (TAU * hertz / rate).sin_cos();
    let gain = 10f32.powf(decibels / 40.0);
    let slope = sin * 0.5 * 2f32.sqrt() * 2.0 * gain.sqrt();
    let cos = if high { -cos } else { cos };
    let sign = if high { -1.0 } else { 1.0 };
    normalized(
        [
            gain * ((gain + 1.0) - (gain - 1.0) * cos + slope),
            sign * 2.0 * gain * ((gain - 1.0) - (gain + 1.0) * cos),
            gain * ((gain + 1.0) - (gain - 1.0) * cos - slope),
        ],
        [
            (gain + 1.0) + (gain - 1.0) * cos + slope,
            sign * -2.0 * ((gain - 1.0) + (gain + 1.0) * cos),
            (gain + 1.0) + (gain - 1.0) * cos - slope,
        ],
    )
}

fn tube(volts: f32, bias: f32) -> f32 {
    let shape = |v: f32| {
        if v >= 0.0 {
            v.tanh()
        } else {
            (v * 0.55).tanh() / 0.55
        }
    };
    shape(volts + bias) - shape(bias)
}

#[derive(Clone, Copy, Default)]
struct Blocker {
    pole: f32,
    input: f32,
    output: f32,
}

impl Blocker {
    fn new(rate: f32, hertz: f32) -> Blocker {
        Blocker {
            pole: 1.0 - TAU * hertz / rate,
            ..Blocker::default()
        }
    }

    fn run(&mut self, x: f32) -> f32 {
        self.output = x - self.input + self.pole * self.output;
        self.input = x;
        self.output
    }
}

#[derive(Clone, Copy, Default)]
struct Smooth {
    pole: f32,
    state: f32,
}

impl Smooth {
    fn new(rate: f32, hertz: f32) -> Smooth {
        Smooth {
            pole: 1.0 - (-TAU * hertz / rate).exp(),
            state: 0.0,
        }
    }

    fn run(&mut self, x: f32) -> f32 {
        self.state += self.pole * (x - self.state);
        self.state
    }
}

struct Oversampler {
    taps: [f32; TAPS],
    up: [f32; PER_PHASE],
    down: [f32; TAPS],
    up_at: usize,
    down_at: usize,
}

impl Oversampler {
    fn new() -> Oversampler {
        let mut taps = [0.0; TAPS];
        let middle = (TAPS - 1) as f32 * 0.5;
        let cutoff = 0.45 / PHASES as f32;
        let mut sum = 0.0;
        for (index, tap) in taps.iter_mut().enumerate() {
            let x = index as f32 - middle;
            let sinc = if x.abs() < 1e-6 {
                2.0 * cutoff
            } else {
                (TAU * cutoff * x).sin() / (PI * x)
            };
            let phase = TAU * index as f32 / (TAPS - 1) as f32;
            let window = 0.42 - 0.5 * phase.cos() + 0.08 * (2.0 * phase).cos();
            *tap = sinc * window;
            sum += *tap;
        }
        for tap in &mut taps {
            *tap /= sum;
        }
        Oversampler {
            taps,
            up: [0.0; PER_PHASE],
            down: [0.0; TAPS],
            up_at: 0,
            down_at: 0,
        }
    }

    fn run(&mut self, x: f32, mut stage: impl FnMut(f32) -> f32) -> f32 {
        self.up[self.up_at] = x;
        for phase in 0..PHASES {
            let mut sum = 0.0;
            for tap in 0..PER_PHASE {
                let at = (self.up_at + PER_PHASE - tap) % PER_PHASE;
                sum += self.taps[tap * PHASES + phase] * self.up[at];
            }
            self.down[self.down_at] = stage(sum * PHASES as f32);
            self.down_at = (self.down_at + 1) % TAPS;
        }
        self.up_at = (self.up_at + 1) % PER_PHASE;
        let mut sum = 0.0;
        for (tap, weight) in self.taps.iter().enumerate() {
            sum += weight * self.down[(self.down_at + TAPS - 1 - tap) % TAPS];
        }
        sum
    }
}

pub struct Amp {
    rate: f32,
    smoothing: f32,
    drive: f32,
    level: f32,
    tone: [f32; 3],
    tight: Biquad,
    hump: Biquad,
    oversampler: Oversampler,
    couple: [Blocker; 2],
    miller: Smooth,
    stack: [Biquad; 3],
    presence: Biquad,
    cabinet: [Biquad; 6],
}

impl Amp {
    pub fn new(sample_rate: f32) -> Amp {
        let rate = sample_rate;
        let fast = rate * PHASES as f32;
        let mut amp = Amp {
            rate,
            smoothing: 1.0 - (-1.0 / (SMOOTHING_SECONDS * rate)).exp(),
            drive: drive_decibels(Knob::Gain.initial()),
            level: level(Knob::Master.initial()),
            tone: [f32::NAN; 3],
            tight: Biquad::new(high_pass(rate, 95.0, 0.7)),
            hump: Biquad::new(peak(rate, 780.0, 0.6, 5.0)),
            oversampler: Oversampler::new(),
            couple: [Blocker::new(fast, 35.0), Blocker::new(fast, 35.0)],
            miller: Smooth::new(fast, 6500.0),
            stack: [Biquad::default(); 3],
            presence: Biquad::new(low_pass(rate, 7000.0, 0.7)),
            cabinet: [
                Biquad::new(high_pass(rate, 85.0, 0.8)),
                Biquad::new(peak(rate, 118.0, 1.2, 3.0)),
                Biquad::new(peak(rate, 450.0, 1.0, -3.5)),
                Biquad::new(peak(rate, 2400.0, 1.4, 4.0)),
                Biquad::new(low_pass(rate, 4600.0, 0.6)),
                Biquad::new(low_pass(rate, 5200.0, 1.1)),
            ],
        };
        amp.voice([
            Knob::Bass.initial(),
            Knob::Mid.initial(),
            Knob::Treble.initial(),
        ]);
        amp
    }

    pub fn sample_rate(&self) -> f32 {
        self.rate
    }

    pub fn process(&mut self, controls: &Controls, input: &[f32], output: &mut [f32]) {
        let drive = drive_decibels(controls.get(Knob::Gain));
        let target = level(controls.get(Knob::Master));
        let tone = [Knob::Bass, Knob::Mid, Knob::Treble].map(|knob| controls.get(knob));
        if tone != self.tone {
            self.voice(tone);
        }
        for (x, y) in input.iter().zip(output.iter_mut()) {
            self.drive += self.smoothing * (drive - self.drive);
            self.level += self.smoothing * (target - self.level);
            let first = 10f32.powf(self.drive * 0.6 / 20.0);
            let second = 10f32.powf(self.drive * 0.4 / 20.0);
            let makeup = 0.62 / (1.0 + self.drive * 0.012);
            let picked = self.hump.run(self.tight.run(*x));
            let (couple, miller) = (&mut self.couple, &mut self.miller);
            let driven = self.oversampler.run(picked, |sample| {
                let plate = couple[0].run(tube(sample * first, 0.18));
                couple[1].run(tube(miller.run(plate) * second, -0.12))
            });
            let mut voiced = driven * makeup;
            for band in &mut self.stack {
                voiced = band.run(voiced);
            }
            let mut pushed = (self.presence.run(voiced) * 1.3).tanh() / 1.3;
            for filter in &mut self.cabinet {
                pushed = filter.run(pushed);
            }
            *y = CEILING * (pushed * self.level / CEILING).tanh();
        }
    }

    fn voice(&mut self, tone: [f32; 3]) {
        let [bass, mid, treble] = tone.map(|value| value - 5.0);
        self.stack[0].set(shelf(self.rate, 110.0, bass * 2.4, false));
        self.stack[1].set(peak(self.rate, 700.0, 0.8, mid * 2.0));
        self.stack[2].set(shelf(self.rate, 2800.0, treble * 2.4, true));
        self.tone = tone;
    }
}

fn drive_decibels(gain: f32) -> f32 {
    4.0 + gain.clamp(0.0, Knob::MAX) * 4.6
}

fn level(master: f32) -> f32 {
    let turn = master.clamp(0.0, Knob::MAX) / Knob::MAX;
    turn * turn * 2.4
}
