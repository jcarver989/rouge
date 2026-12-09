use crate::resizable_panel::Side;
use crate::tokens::{Hold, MotionScale, Pace, Radius};
use rouge_core::view;
use rouge_core::{
    Color, Div, Glass, Inputs, Motion, MotionProp, Point, ShaderEffect, Styled, Theme, Warmup, div,
    dynamic, motion,
};
use rouge_reactive::{Signal, effect, signal, spawn, stored, untrack};

const RIPPLE_REACH: f32 = 18.0;
const RIPPLE_SHADE: f32 = 0.5;
const SHIMMER_SECONDS: f32 = 2.2;
const SHIMMER_SPAN: f32 = 240.0;
const POUR_CLOUDS: [f32; 2] = [0.9, 1.3];
const POUR_CLEARS: f32 = 0.35;
const POUR_REACH: f32 = 48.0;
pub(crate) const TIDE_OUTWARD: f32 = 24.0;
const TIDE_MATERIALIZE: [f32; 2] = [0.56, 1.12];
const TIDE_DISSOLVE: f32 = 0.35;
const TIDE_REACH: f32 = 24.0;
const TIDE_TINT: f32 = 0.018;
const CAUSTICS_REACH: f32 = 8.0;
const CAUSTICS_LIGHT: f32 = 1.0;
const CAUSTICS_LINE: f32 = 0.9;
const CAUSTICS_DRIFT: f32 = 0.45;
const CAUSTICS_LONGEST: f32 = 3600.0;
const BEAD_REFRACTION: f32 = 0.8;
const BEAD_DISPERSION: f32 = 0.1;
const BEAD_GLINT: f32 = 0.55;
const BEAD_SHADOW: f32 = 0.16;
const BEAD_TINT: f32 = 0.05;
const POUR_SHADOW: f32 = 14.0;
const POUR_OVERSHOOT: f32 = 170.0;
const POUR_FOAM: f32 = 0.45;
const POUR_TINT: f32 = 0.03;

pub(crate) struct Ripple {
    pub(crate) center: Point,
    pub(crate) glint: Color,
}

impl ShaderEffect for Ripple {
    const WGSL: &'static str = include_str!("shaders/ripple.wgsl");
    const INPUTS: Inputs = Inputs::BACKDROP;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        uniforms[1..4].copy_from_slice(&[self.center.x, self.center.y, 1.0]);
        uniforms[4..8].copy_from_slice(&self.glint.to_array());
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pour {
    fall: f32,
    still: f32,
    leaving: bool,
    side: Side,
    seed: f32,
    source: Option<(f32, f32)>,
    refraction: f32,
    foam: f32,
    glint: Color,
    water: Color,
}

impl Pour {
    pub const fn new(fall: f32, still: f32) -> Self {
        Pour {
            fall,
            still,
            leaving: false,
            side: Side::Top,
            seed: 0.0,
            source: None,
            refraction: 1.0,
            foam: POUR_FOAM,
            glint: Color::WHITE,
            water: Color::WHITE.with_alpha(0.0),
        }
    }

    pub const fn leaving(mut self) -> Self {
        self.leaving = true;
        self
    }

    pub const fn from(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub const fn seed(mut self, seed: f32) -> Self {
        self.seed = seed;
        self
    }

    pub const fn source(mut self, from: f32, to: f32) -> Self {
        self.source = Some((from, to));
        self
    }

    pub const fn refraction(mut self, refraction: f32) -> Self {
        self.refraction = refraction;
        self
    }

    pub const fn foam(mut self, foam: f32) -> Self {
        self.foam = foam;
        self
    }

    pub const fn glint(mut self, glint: Color) -> Self {
        self.glint = glint;
        self
    }

    pub const fn water(mut self, water: Color) -> Self {
        self.water = water.with_alpha(POUR_TINT);
        self
    }
}

impl ShaderEffect for Pour {
    const WGSL: &'static str = include_str!("shaders/pour.wgsl");
    const INPUTS: Inputs = Inputs::BACKDROP;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        let (from, to) = self.source.unwrap_or((0.0, f32::MAX));
        let edge = Stream::SMALL.from(self.side).side_index();
        uniforms[..4].copy_from_slice(&[
            0.0,
            self.fall,
            f32::from(u8::from(self.leaving)) + 2.0 * edge,
            self.seed,
        ]);
        uniforms[4..8].copy_from_slice(&[from, to, self.still, self.refraction]);
        uniforms[8..12].copy_from_slice(&self.glint.with_alpha(self.foam).to_array());
        uniforms[12..].copy_from_slice(&self.water.to_array());
    }

    fn margin(&self) -> f32 {
        if self.leaving {
            POUR_OVERSHOOT
        } else {
            POUR_SHADOW
        }
    }

    fn backdrop_reach(&self) -> Option<f32> {
        Some(POUR_REACH * self.refraction.abs())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stream {
    side: Side,
    radius: Option<Radius>,
    fall: f32,
    still: f32,
    drain: f32,
}

impl Stream {
    pub const SMALL: Stream = Stream {
        side: Side::Top,
        radius: Some(Radius::Panel),
        fall: Pace::Pour.seconds(),
        still: Pace::Still.seconds(),
        drain: Pace::Drain.seconds(),
    };
    pub const LARGE: Stream = Stream {
        side: Side::Top,
        radius: Some(Radius::Window),
        fall: Pace::PourLarge.seconds(),
        still: Pace::Still.seconds(),
        drain: Pace::DrainLarge.seconds(),
    };

    pub const fn from(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub const fn square(mut self) -> Self {
        self.radius = None;
        self
    }

    pub const fn seconds(self) -> f32 {
        self.fall + self.still
    }

    pub const fn drain_seconds(self) -> f32 {
        self.drain
    }

    pub(crate) fn sheet(self, clock: Motion, leaving: bool) -> Div {
        let theme = Theme::current();
        let layer = view! { <div absolute inset=0.0 pass_through bg=Color::TRANSPARENT/> };
        let layer = match self.radius {
            Some(radius) => layer.rounded(radius),
            None => layer,
        };
        layer.backdrop_at(
            move || {
                if leaving {
                    self.leaving(theme)
                } else {
                    self.water(theme)
                }
            },
            clock,
        )
    }

    pub(crate) fn reveal(self, body: Div, clock: Motion) -> Div {
        body.effect_at(Reveal(self), clock)
    }

    fn water(self, theme: Theme) -> Pour {
        Pour::new(self.fall, self.still)
            .from(self.side)
            .water(theme.get().accent)
    }

    fn leaving(self, theme: Theme) -> Pour {
        Pour::new(self.drain, 0.0)
            .from(self.side)
            .water(theme.get().accent)
            .leaving()
    }

    fn side_index(self) -> f32 {
        match self.side {
            Side::Top => 0.0,
            Side::Right => 1.0,
            Side::Bottom => 2.0,
            Side::Left => 3.0,
        }
    }
}

struct Reveal(Stream);

impl ShaderEffect for Reveal {
    const WGSL: &'static str = include_str!("shaders/pour_reveal.wgsl");
    const INPUTS: Inputs = Inputs::CONTENT;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        uniforms[1..3].copy_from_slice(&[self.0.fall, self.0.side_index()]);
    }
}

struct TideWave {
    glide: f32,
    settle: f32,
    leaving: bool,
    side: Side,
    seed: f32,
    strength: f32,
    glint: Color,
    water: Color,
}

impl ShaderEffect for TideWave {
    const WGSL: &'static str = include_str!("shaders/tide.wgsl");
    const INPUTS: Inputs = Inputs::BACKDROP;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        let edge = Stream::SMALL.from(self.side).side_index();
        uniforms[..4].copy_from_slice(&[
            0.0,
            self.glide,
            self.settle,
            f32::from(u8::from(self.leaving)) + 2.0 * edge,
        ]);
        uniforms[4..8].copy_from_slice(&[self.seed, self.strength, 0.0, 0.0]);
        uniforms[8..12].copy_from_slice(&self.glint.to_array());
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

    pub(crate) fn run(self, open: bool, still: impl FnOnce() + 'static) {
        let seconds = if open {
            Pace::Tide.seconds() + Pace::Slack.seconds()
        } else {
            Pace::Ebb.seconds()
        };
        self.active.set(Some(open));
        self.clock.set(0.0);
        let done = self.clock.animate_to(seconds, Hold::seconds(seconds));
        spawn(async move {
            if done.await {
                self.active.set(None);
                still();
            }
        });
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
        let sheet = self.backdrop().absolute();
        match self.side {
            Side::Left => sheet.top(0.0).bottom(0.0).left(0.0).right(-TIDE_OUTWARD),
            Side::Right => sheet.top(0.0).bottom(0.0).left(-TIDE_OUTWARD).right(0.0),
            Side::Top => sheet.left(0.0).right(0.0).top(0.0).bottom(-TIDE_OUTWARD),
            Side::Bottom => sheet.left(0.0).right(0.0).top(-TIDE_OUTWARD).bottom(0.0),
        }
    }

    pub(crate) fn sheet(self) -> Div {
        self.backdrop().size_full()
    }

    fn backdrop(self) -> Div {
        let theme = Theme::current();
        let Tide {
            side,
            clock,
            active,
        } = self;
        view! { <div pass_through bg=Color::TRANSPARENT/> }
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
                        seed: 0.0,
                        strength: 1.0,
                        glint: Color::WHITE,
                        water: theme.get().accent.with_alpha(TIDE_TINT),
                    }
                },
                clock,
            )
            .when(move || active.get().is_none(), Styled::invisible)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caustics {
    reach: f32,
    light: f32,
    line: f32,
    drift: f32,
    since: f32,
    leaving: bool,
    water: Color,
    secondary: Color,
}

impl Caustics {
    pub const fn new() -> Self {
        Caustics {
            reach: CAUSTICS_REACH,
            light: CAUSTICS_LIGHT,
            line: CAUSTICS_LINE,
            drift: CAUSTICS_DRIFT,
            since: 0.0,
            leaving: false,
            water: Color::WHITE,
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

    pub const fn line(mut self, line: f32) -> Self {
        self.line = line;
        self
    }

    pub const fn drift(mut self, drift: f32) -> Self {
        self.drift = drift;
        self
    }
}

impl Default for Caustics {
    fn default() -> Self {
        Caustics::new()
    }
}

impl ShaderEffect for Caustics {
    const WGSL: &'static str = include_str!("shaders/caustics.wgsl");
    const INPUTS: Inputs = Inputs::BACKDROP;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        uniforms[..4].copy_from_slice(&[0.0, self.reach, self.light, self.line]);
        uniforms[4..8].copy_from_slice(&self.water.to_array());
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
        self.reach
    }
}

pub fn afloat(
    root: Div,
    radius: Radius,
    caustics: impl Fn() -> Caustics + 'static,
    floating: impl Fn() -> bool + 'static,
) -> Div {
    let theme = Theme::current();
    let still = MotionScale::current() == MotionScale::None;
    let clock = motion(0.0);
    let (wet, leaving, since) = (signal(false), signal(false), signal(0.0));
    let caustics = stored(caustics);
    effect(move || {
        if floating() {
            let drifts = caustics.with(|caustics| caustics().drift) > 0.0;
            let rise = Pace::Tide.seconds();
            leaving.set(false);
            since.set(0.0);
            wet.set_if_changed(true);
            if still {
                clock.set(rise);
            } else {
                let length = if drifts { CAUSTICS_LONGEST } else { rise };
                clock.set(0.0);
                clock.animate_to(length, Hold::seconds(length));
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
            let ebbed = clock.animate_to(ebb, Hold::seconds(ebb));
            spawn(async move {
                if ebbed.await {
                    wet.set(false);
                }
            });
        }
    });
    let water = dynamic(move || {
        wet.get().then(|| {
            let light = move || {
                let palette = theme.get();
                Caustics {
                    since: since.get(),
                    leaving: leaving.get(),
                    water: palette.accent,
                    secondary: palette.info,
                    ..caustics.with(|caustics| caustics())
                }
            };
            overlay(radius).backdrop_at(light, clock)
        })
    });
    root.relative().child(water)
}

pub fn bundled_effects(warmup: Warmup) -> Warmup {
    warmup
        .effect::<Ripple>()
        .effect::<Shimmer>()
        .effect::<Pour>()
        .effect::<Reveal>()
        .effect::<TideWave>()
        .effect::<Caustics>()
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
    let fallen = clock.animate_to(stream.seconds(), Hold::seconds(stream.seconds()));
    spawn(async move {
        if fallen.await {
            still.set(true);
        }
    });
    let water = dynamic(move || {
        (!still.get()).then(|| {
            let source = source();
            let sheet = move || match source {
                Some((from, to)) => stream.water(theme).source(from, to),
                None => stream.water(theme),
            };
            overlay(stream.radius.unwrap_or(Radius::Panel)).backdrop_at(sheet, clock)
        })
    });
    let cloud = clock.map(POUR_CLOUDS.map(|at| at * stream.fall), [0.0, 1.0]);
    panel
        .child(surface.opacity(cloud))
        .child(water)
        .child(stream.reveal(body, clock))
}

pub fn drained(stream: Stream, surface: Div, gone: impl Fn() + 'static) -> Div {
    let panel = view! { <div relative pass_through/> };
    if MotionScale::current() == MotionScale::None {
        gone();
        return panel;
    }
    let clock = motion(0.0);
    let fallen = clock.animate_to(stream.drain, Hold::seconds(stream.drain));
    spawn(async move {
        fallen.await;
        gone();
    });
    let cleared = clock.map([0.0, POUR_CLEARS * stream.drain], [1.0, 0.0]);
    let surface = surface.absolute().inset(0.0).pass_through();
    panel
        .child(surface.opacity(cleared))
        .child(stream.sheet(clock, true))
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

pub(crate) fn shimmering(block: Div) -> Div {
    if MotionScale::current() == MotionScale::None {
        return block;
    }
    let theme = Theme::current();
    block.effect(move || Shimmer {
        glint: theme.get().surface_selected,
    })
}

pub(crate) fn overlay(radius: Radius) -> Div {
    view! { <div absolute inset=0.0 pass_through rounded=radius bg=Color::TRANSPARENT/> }
}
