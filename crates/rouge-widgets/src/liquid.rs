use crate::effects::{BEAD_GLINT, BEAD_TINT};
use crate::material::{SEA_GLASS_ALPHA, SEA_GLASS_FROST, SEA_GLASS_HIGHLIGHT};
use crate::popover::FADED;
use crate::tokens::{Hold, MotionScale, Pace, Radius, UNIT};
use rouge_core::{
    AnyView, Color, Div, Inputs, Point, Prop, ShaderEffect, Styled, Theme, View, anchor, component,
    div, motion, show, view,
};
use rouge_reactive::{Signal, effect, memo, signal};

const BEAD: f32 = 14.0 * UNIT;
const SWOLLEN: f32 = BEAD + 4.0;
const SQUEEZED: f32 = BEAD - 6.0;
const LEAN_REACH: f32 = 110.0;
const LEAN: f32 = 26.0;
const LONGEST_WORK: f32 = 3600.0;

pub(crate) struct LiquidGlass {
    open: bool,
    rest: f32,
    lean: Point,
    working: bool,
    lit: bool,
    glow: Color,
    water: Color,
}

impl ShaderEffect for LiquidGlass {
    const WGSL: &'static str = include_str!("shaders/liquid.wgsl");
    const INPUTS: Inputs = Inputs::BACKDROP;
    const CLOCK: Option<usize> = Some(0);

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        let [open, working, lit] =
            [self.open, self.working, self.open && self.lit].map(|on| f32::from(u8::from(on)));
        let (tint, highlight) = match (self.open, self.lit) {
            (true, false) => (SEA_GLASS_ALPHA, SEA_GLASS_HIGHLIGHT.0),
            (true, true) => (SEA_GLASS_ALPHA, SEA_GLASS_HIGHLIGHT.1),
            (false, _) => (BEAD_TINT, BEAD_GLINT),
        };
        uniforms[1..4].copy_from_slice(&[open, self.rest, working]);
        uniforms[4..8].copy_from_slice(&[self.lean.x, self.lean.y, highlight, lit]);
        uniforms[8..12].copy_from_slice(&self.water.with_alpha(tint).to_array());
        uniforms[12..].copy_from_slice(&self.glow.to_array());
    }

    fn margin(&self) -> f32 {
        44.0
    }

    fn backdrop_blur(&self) -> f32 {
        if self.open { SEA_GLASS_FROST } else { 0.0 }
    }

    fn backdrop_reach(&self) -> Option<f32> {
        Some(48.0)
    }
}

#[component]
pub fn liquid<T: View>(
    #[prop(reactive)] open: Prop<bool>,
    #[prop(reactive, default)] working: Prop<bool>,
    #[prop(reactive, default)] lit: Prop<bool>,
    pointer: Option<Signal<Option<Point>>>,
    bead: Option<Box<dyn Fn() -> AnyView>>,
    children: impl Fn() -> T + 'static,
) -> Div {
    let still = MotionScale::current() == MotionScale::None;
    let theme = Theme::current();
    let (open, working) = (memo(move || open.get()), memo(move || working.get()));
    let rest = if bead.is_some() { BEAD } else { 0.0 };
    let (width, height) = (signal(rest), signal(rest));
    let (stage, body) = (anchor(), anchor());
    effect(move || {
        let filled = body.size().height;
        if open.get() && filled > 0.0 {
            height.set_if_changed(filled.max(rest));
        }
    });
    let lean = memo(move || {
        let near = pointer.filter(|_| !still && !open.get())?.get()?;
        let bounds = stage.bounds();
        let away = near - Point::new(bounds.center().x, bounds.max().y - rest / 2.0);
        let distance = away.x.hypot(away.y).max(f32::EPSILON);
        let pull = distance.min(LEAN) / distance * (1.0 - distance / LEAN_REACH).max(0.0);
        Some(Point::new(away.x * pull, away.y * pull))
    });
    let clock = motion(0.0);
    effect(move || {
        if working.get() && !still {
            clock.set(0.0);
            clock.animate_to(LONGEST_WORK, Hold::seconds(LONGEST_WORK));
        } else {
            clock.stop();
        }
    });
    let glass = move || LiquidGlass {
        open: open.get(),
        rest: width.get() / 2.0,
        lean: lean.get().unwrap_or(Point::ZERO),
        working: working.get(),
        lit: lit.get(),
        glow: theme.get().accent_ink,
        water: theme.get().glass,
    };
    let bead = bead.map(|bead| {
        let button = move || {
            width.set(BEAD);
            view! {
                <div absolute inset=0.0 flex items_end justify_center pass_through>
                    <div relative flex flex_none items_center justify_center size=BEAD rounded=Radius::Full
                         on_hover={move |inside| width.set(if inside { SWOLLEN } else { BEAD })}
                         on_press={move |down| width.set(if down { SQUEEZED } else { BEAD })}>
                        {bead()}
                    </div>
                </div>
            }
        };
        show(move || !open.get(), button)
            .enter(FADED, Pace::Surface)
            .exit(FADED, Pace::Quick)
    });
    view! {
        <div relative flex col w_full pass_through anchor=stage
             min_h={move || if open.get() { 0.0 } else { height.get() }}>
            {div().absolute().inset(0.0).pass_through().transition(Pace::Pop).backdrop_at(glass, clock)}
            <show when={move || open.get()} enter=(FADED, Pace::Surface) exit=(FADED, Pace::Quick)>
                <div relative flex col w_full anchor=body>{children()}</div>
            </show>
            {bead}
        </div>
    }
}
