use crate::liquid::LiquidGlass;
use crate::resizable_panel::Side;
use crate::tokens::{Hold, MotionScale, Pace, Radius};
use rouge_core::view;
use rouge_core::{
    Color, Div, Ease, Glass, Inputs, Motion, MotionProp, Point, ShaderEffect, Styled, Theme, Tween,
    Warmup, div, dynamic, motion,
};
use rouge_reactive::{Signal, effect, signal, spawn, stored, untrack};

const RIPPLE_GLINT: f32 = 0.7;
const RIPPLE_REACH: f32 = 18.0;
const RIPPLE_SHADE: f32 = 0.5;
const SHIMMER_SECONDS: f32 = 2.2;
const SHIMMER_SPAN: f32 = 240.0;
const POUR_CLOUDS: [f32; 2] = [0.9, 1.3];
const POUR_CLEARS: f32 = 0.35;
const POUR_REACH: f32 = 48.0;
const TIDE_OUTWARD: f32 = 24.0;
const TIDE_MATERIALIZE: [f32; 2] = [0.56, 1.12];
const TIDE_DISSOLVE: f32 = 0.35;
const TIDE_REACH: f32 = 24.0;
const TIDE_TINT: f32 = 0.018;
const AURORA_REACH: f32 = 14.0;
const AURORA_LIGHT: f32 = 1.0;
const AURORA_RING: f32 = 1.0;
const AURORA_DRIFT: f32 = 0.55;
const AURORA_SETTLE: f32 = 1.6;
const BEAD_REFRACTION: f32 = 0.8;
const BEAD_DISPERSION: f32 = 0.1;
pub(crate) const BEAD_GLINT: f32 = 0.55;
const BEAD_SHADOW: f32 = 0.16;
pub(crate) const BEAD_TINT: f32 = 0.05;
const POUR_SHADOW: f32 = 14.0;
const POUR_OVERSHOOT: f32 = 170.0;
const POUR_FOAM: f32 = 0.45;
const POUR_TINT: f32 = 0.03;

pub(crate) struct Ripple {
    pub(crate) pace: Pace,
    pub(crate) center: Point,
}

impl ShaderEffect for Ripple {
    const WGSL: &'static str = concat!(
        include_str!("shaders/water.wgsl"),
        "\n",
        include_str!("shaders/ripple.wgsl")
    );
    const INPUTS: Inputs = Inputs::BACKDROP;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        uniforms[1..4].copy_from_slice(&[self.center.x, self.center.y, 1.0]);
        let mut glint = RIPPLE_GLINT;
        if self.pace == Pace::QuickRipple {
            glint *= 0.5;
            uniforms[3] = 0.12;
            uniforms[8] = Pace::QuickRipple.seconds();
        }
        uniforms[4..8].copy_from_slice(&Color::WHITE.with_alpha(glint).to_array());
        uniforms[11] = RIPPLE_SHADE;
    }

    fn backdrop_reach(&self) -> Option<f32> {
        Some(RIPPLE_REACH)
    }
}

struct Shimmer {
    glint: Color,
}

impl ShaderEffect for Shimmer {
    const WGSL: &'static str = include_str!("shaders/shimmer.wgsl");
    const INPUTS: Inputs = Inputs::CONTENT;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        uniforms[1..3].copy_from_slice(&[SHIMMER_SECONDS, SHIMMER_SPAN]);
        uniforms[4..8].copy_from_slice(&self.glint.premultiplied());
    }
}

struct Pour {
    fall: f32,
    still: f32,
    leaving: bool,
    source: Option<(f32, f32)>,
    water: Color,
}

impl ShaderEffect for Pour {
    const WGSL: &'static str = concat!(
        include_str!("shaders/water.wgsl"),
        "\n",
        include_str!("shaders/pour.wgsl")
    );
    const INPUTS: Inputs = Inputs::BACKDROP;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        let (from, to) = self.source.unwrap_or((0.0, f32::MAX));
        uniforms[1..3].copy_from_slice(&[self.fall, f32::from(u8::from(self.leaving))]);
        uniforms[4..7].copy_from_slice(&[from, to, self.still]);
        uniforms[8..12].copy_from_slice(&Color::WHITE.with_alpha(POUR_FOAM).to_array());
        uniforms[12..].copy_from_slice(&self.water.with_alpha(POUR_TINT).to_array());
    }

    fn margin(&self) -> f32 {
        if self.leaving {
            POUR_OVERSHOOT
        } else {
            POUR_SHADOW
        }
    }

    fn backdrop_reach(&self) -> Option<f32> {
        Some(POUR_REACH)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stream {
    radius: Radius,
    fall: f32,
    still: f32,
    drain: f32,
}

impl Stream {
    pub const SMALL: Stream = Stream {
        radius: Radius::Panel,
        fall: Pace::Pour.seconds(),
        still: Pace::Still.seconds(),
        drain: Pace::Drain.seconds(),
    };
    pub const LARGE: Stream = Stream {
        radius: Radius::Window,
        fall: Pace::PourLarge.seconds(),
        still: Pace::Still.seconds(),
        drain: Pace::DrainLarge.seconds(),
    };
}

struct Reveal(f32);

impl ShaderEffect for Reveal {
    const WGSL: &'static str = include_str!("shaders/pour_reveal.wgsl");
    const INPUTS: Inputs = Inputs::CONTENT;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        uniforms[1] = self.0;
    }
}

struct TideWave {
    glide: f32,
    settle: f32,
    leaving: bool,
    side: Side,
    water: Color,
}

impl ShaderEffect for TideWave {
    const WGSL: &'static str = concat!(
        include_str!("shaders/water.wgsl"),
        "\n",
        include_str!("shaders/tide.wgsl")
    );
    const INPUTS: Inputs = Inputs::BACKDROP;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        let edge = match self.side {
            Side::Top => 0.0,
            Side::Right => 1.0,
            Side::Bottom => 2.0,
            Side::Left => 3.0,
        };
        let leaving = f32::from(u8::from(self.leaving));
        uniforms[1..4].copy_from_slice(&[self.glide, self.settle, leaving + 2.0 * edge]);
        uniforms[8..12].copy_from_slice(&Color::WHITE.to_array());
        uniforms[12..].copy_from_slice(&self.water.to_array());
    }

    fn backdrop_reach(&self) -> Option<f32> {
        Some(TIDE_REACH)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Tide {
    side: Side,
    clock: Motion,
    active: Signal<Option<bool>>,
}

impl Tide {
    pub(crate) fn new(side: Side) -> Tide {
        Tide {
            side,
            clock: motion(0.0),
            active: signal(None),
        }
    }

    pub(crate) const fn pace(open: bool) -> Pace {
        if open { Pace::Tide } else { Pace::Ebb }
    }

    pub(crate) fn run(self, open: bool) {
        let seconds = if open {
            Pace::Tide.seconds() + Pace::Slack.seconds()
        } else {
            Pace::Ebb.seconds()
        };
        self.active.set(Some(open));
        self.clock.set(0.0);
        timed(self.clock, seconds, move || self.active.set(None));
    }

    pub(crate) fn stop(self) {
        self.active.set_if_changed(None);
        self.clock.set(0.0);
    }

    pub(crate) fn opacity(self) -> impl Fn() -> MotionProp {
        let Tide { clock, active, .. } = self;
        move || match active.get() {
            Some(true) => {
                let open = Pace::Tide.seconds();
                MotionProp::Mapped(clock.map(TIDE_MATERIALIZE.map(|at| at * open), [0.0, 1.0]))
            }
            Some(false) => {
                let close = Pace::Ebb.seconds();
                MotionProp::Mapped(clock.map([0.0, TIDE_DISSOLVE * close], [1.0, 0.0]))
            }
            None => MotionProp::Value(1.0),
        }
    }

    pub(crate) fn water(self) -> Div {
        let theme = Theme::current();
        let Tide {
            side,
            clock,
            active,
        } = self;
        let sheet = view! { <div absolute pass_through bg=Color::TRANSPARENT/> }
            .backdrop_at(
                move || {
                    let leaving = active.get() == Some(false);
                    let (glide, settle) = if leaving {
                        (Pace::Ebb.seconds(), 0.0)
                    } else {
                        (Pace::Tide.seconds(), Pace::Slack.seconds())
                    };
                    TideWave {
                        glide,
                        settle,
                        leaving,
                        side,
                        water: theme.get().accent_ink.with_alpha(TIDE_TINT),
                    }
                },
                clock,
            )
            .when(move || active.get().is_none(), Styled::invisible);
        match side {
            Side::Left => sheet.top(0.0).bottom(0.0).left(0.0).right(-TIDE_OUTWARD),
            Side::Right => sheet.top(0.0).bottom(0.0).left(-TIDE_OUTWARD).right(0.0),
            Side::Top => sheet.left(0.0).right(0.0).top(0.0).bottom(-TIDE_OUTWARD),
            Side::Bottom => sheet.left(0.0).right(0.0).top(-TIDE_OUTWARD).bottom(0.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aurora {
    reach: f32,
    light: f32,
    ring: f32,
    border: f32,
    drift: f32,
    since: f32,
    leaving: bool,
    primary: Color,
    secondary: Color,
}

impl Aurora {
    pub const fn new() -> Self {
        Aurora {
            reach: AURORA_REACH,
            light: AURORA_LIGHT,
            ring: AURORA_RING,
            border: 0.0,
            drift: AURORA_DRIFT,
            since: 0.0,
            leaving: false,
            primary: Color::WHITE,
            secondary: Color::WHITE,
        }
    }

    pub const fn reach(mut self, reach: f32) -> Self {
        self.reach = reach;
        self
    }

    pub const fn light(mut self, light: f32) -> Self {
        self.light = light;
        self
    }

    pub const fn ring(mut self, ring: f32) -> Self {
        self.ring = ring;
        self
    }

    pub const fn border(mut self, border: f32) -> Self {
        self.border = border;
        self
    }

    pub const fn drift(mut self, drift: f32) -> Self {
        self.drift = drift;
        self
    }
}

impl Default for Aurora {
    fn default() -> Self {
        Aurora::new()
    }
}

impl ShaderEffect for Aurora {
    const WGSL: &'static str = include_str!("shaders/aurora.wgsl");
    const INPUTS: Inputs = Inputs::BACKDROP;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        uniforms[..4].copy_from_slice(&[0.0, self.reach, self.light, self.ring]);
        let [r, g, b, _] = self.primary.to_array();
        uniforms[4..8].copy_from_slice(&[r, g, b, self.border]);
        uniforms[8..12].copy_from_slice(&[
            self.since,
            f32::from(u8::from(self.leaving)),
            self.drift,
            Pace::Tide.seconds(),
        ]);
        let [r, g, b, _] = self.secondary.to_array();
        uniforms[12..16].copy_from_slice(&[Pace::Ebb.seconds(), r, g, b]);
    }

    fn margin(&self) -> f32 {
        self.reach + self.ring + self.border + 2.0
    }
}

pub fn afloat(
    root: Div,
    radius: Radius,
    aurora: impl Fn() -> Aurora + 'static,
    floating: impl Fn() -> bool + 'static,
) -> Div {
    let theme = Theme::current();
    let still = MotionScale::current() == MotionScale::None;
    let clock = motion(0.0);
    let (wet, leaving, since) = (signal(false), signal(false), signal(0.0));
    let aurora = stored(aurora);
    effect(move || {
        if floating() {
            let drifts = aurora.with(|aurora| aurora().drift) > 0.0;
            let rise = Pace::Tide.seconds();
            let adrift = wet.get_untracked() && !leaving.get_untracked();
            if !adrift {
                leaving.set(false);
                since.set(0.0);
                wet.set(true);
                clock.set(if still { rise } else { 0.0 });
            }
            if still {
                return;
            }
            if drifts {
                let stirred = untrack(|| clock.get()) + AURORA_SETTLE / 3.0;
                clock.animate_to(stirred, Tween::new(AURORA_SETTLE).ease(Ease::Out));
            } else if !adrift {
                clock.animate_to(rise, Hold::seconds(rise));
            }
        } else if wet.get_untracked() {
            if still {
                wet.set(false);
                return;
            }
            let ebb = Pace::Ebb.seconds();
            since.set(untrack(|| clock.get()));
            leaving.set(true);
            clock.set(0.0);
            timed(clock, ebb, move || wet.set(false));
        }
    });
    let glow = dynamic(move || {
        wet.get().then(|| {
            let light = move || {
                let palette = theme.get();
                Aurora {
                    since: since.get(),
                    leaving: leaving.get(),
                    primary: palette.accent_ink,
                    secondary: palette.info,
                    ..aurora.with(|aurora| aurora())
                }
            };
            overlay(radius).backdrop_at(light, clock)
        })
    });
    root.relative().child(glow)
}

pub fn bundled_effects(warmup: Warmup) -> Warmup {
    warmup
        .effect::<Ripple>()
        .effect::<Shimmer>()
        .effect::<Pour>()
        .effect::<Reveal>()
        .effect::<TideWave>()
        .effect::<Aurora>()
        .effect::<LiquidGlass>()
}

pub fn poured(
    stream: Stream,
    surface: Div,
    source: impl Fn() -> Option<(f32, f32)> + 'static,
    body: Div,
) -> Div {
    let surface = surface.absolute().inset(0.0).pass_through();
    let panel = view! { <div relative flex col/> };
    if MotionScale::current() == MotionScale::None {
        return panel.child(surface).child(body);
    }
    let theme = Theme::current();
    let clock = motion(0.0);
    let still = signal(false);
    timed(clock, stream.fall + stream.still, move || still.set(true));
    let water = dynamic(move || {
        (!still.get()).then(|| {
            let source = source();
            let sheet = move || Pour {
                fall: stream.fall,
                still: stream.still,
                leaving: false,
                source,
                water: theme.get().accent_ink,
            };
            overlay(stream.radius).backdrop_at(sheet, clock)
        })
    });
    let cloud = clock.map(POUR_CLOUDS.map(|at| at * stream.fall), [0.0, 1.0]);
    panel
        .child(surface.opacity(cloud))
        .child(water)
        .child(body.effect_at(Reveal(stream.fall), clock))
}

pub fn drained(stream: Stream, surface: Div, gone: impl Fn() + 'static) -> Div {
    let panel = view! { <div relative pass_through/> };
    if MotionScale::current() == MotionScale::None {
        gone();
        return panel;
    }
    let theme = Theme::current();
    let clock = motion(0.0);
    let fallen = clock.animate_to(stream.drain, Hold::seconds(stream.drain));
    spawn(async move {
        fallen.await;
        gone();
    });
    let cleared = clock.map([0.0, POUR_CLEARS * stream.drain], [1.0, 0.0]);
    let surface = surface.absolute().inset(0.0).pass_through();
    let sheet = move || Pour {
        fall: stream.drain,
        still: 0.0,
        leaving: true,
        source: None,
        water: theme.get().accent_ink,
    };
    panel
        .child(surface.opacity(cleared))
        .child(overlay(stream.radius).backdrop_at(sheet, clock))
}

fn timed(clock: Motion, seconds: f32, done: impl FnOnce() + 'static) {
    let run = clock.animate_to(seconds, Hold::seconds(seconds));
    spawn(async move {
        if run.await {
            done();
        }
    });
}

pub(crate) fn bead(radius: f32) -> Glass {
    Glass::new()
        .blur(0.0)
        .refraction(BEAD_REFRACTION)
        .dispersion(BEAD_DISPERSION)
        .edge_width(radius)
        .highlight(BEAD_GLINT)
        .shadow(BEAD_SHADOW)
        .tint(Color::WHITE.with_alpha(BEAD_TINT))
}

pub fn shimmering(block: Div) -> Div {
    if MotionScale::current() == MotionScale::None {
        return block;
    }
    let theme = Theme::current();
    block.effect(move || Shimmer {
        glint: theme.get().surface_selected,
    })
}

fn overlay(radius: Radius) -> Div {
    view! { <div absolute inset=0.0 pass_through rounded=radius bg=Color::TRANSPARENT/> }
}
