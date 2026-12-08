use crate::resizable_panel::Side;
use crate::tokens::{Hold, MotionScale, Radius};
use rouge_core::view;
use rouge_core::{
    Color, Div, Glass, Inputs, Motion, Point, ShaderEffect, Styled, Theme, Warmup, div, dynamic,
    motion,
};
use rouge_reactive::{signal, spawn};

pub(crate) const RIPPLE_SECONDS: f32 = 1.0;
const RIPPLE_REACH: f32 = 18.0;
const RIPPLE_SHADE: f32 = 0.5;
const SHIMMER_SECONDS: f32 = 2.2;
const SHIMMER_SPAN: f32 = 240.0;
const POUR_FALL: f32 = 0.15;
const POUR_FALL_LARGE: f32 = 0.24;
const POUR_STILL: f32 = 0.18;
const POUR_DRAIN: f32 = 0.204;
const POUR_DRAIN_LARGE: f32 = 0.306;
const POUR_CLOUDS: [f32; 2] = [0.9, 1.3];
const POUR_CLEARS: f32 = 0.35;
const POUR_REACH: f32 = 48.0;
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
        fall: POUR_FALL,
        still: POUR_STILL,
        drain: POUR_DRAIN,
    };
    pub const LARGE: Stream = Stream {
        side: Side::Top,
        radius: Some(Radius::Window),
        fall: POUR_FALL_LARGE,
        still: POUR_STILL,
        drain: POUR_DRAIN_LARGE,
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

pub fn bundled_effects(warmup: Warmup) -> Warmup {
    warmup
        .effect::<Ripple>()
        .effect::<Shimmer>()
        .effect::<Pour>()
        .effect::<Reveal>()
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
