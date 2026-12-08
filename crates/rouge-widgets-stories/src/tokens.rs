use crate::support::page;
use rouge::core::{
    Div, Path, Role, Spring, Styled, Theme, Timing, View, canvas, div, dynamic, text, view,
};
use rouge::reactive::{Signal, signal};
use rouge::widgets::tokens::{
    BADGE_HEIGHT, BAR_HEIGHT, BASE_SIZE, CARD_WIDTH, CHECKBOX_SIZE, CHECKBOX_SIZE_LARGE,
    COMPLETION_WIDTH, COMPOSER_MIN_HEIGHT, CONTROL_HEIGHT_LARGE, CONTROL_PADDING_X_LARGE,
    CONTROL_PADDING_X_MEDIUM, CONTROL_PADDING_X_SMALL, COUNT_HEIGHT, DISABLED_OPACITY,
    FLOATING_INSET, GRAB_SCALE, GROUP_HEIGHT, HAIRLINE, Hold, ICON_BUTTON_SIZE, ICON_SIZE,
    ICON_SIZE_LARGE, ICON_SIZE_SMALL, MENU_WIDTH, MODAL_TOP_OFFSET, MODAL_WIDTH,
    MODAL_WIDTH_COMPACT, MODAL_WIDTH_WIDE, MotionScale, PICKER_LIST_HEIGHT, PICKER_PREVIEW_HEIGHT,
    PICKER_PREVIEW_LIST_WIDTH, PICKER_PREVIEW_WIDTH, PICKER_WIDTH, POP_SCALE, POPOVER_WIDTH,
    PRESS_SCALE, PREVIEW_WIDTH, Pace, RAIL_WIDTH, ROW_HEIGHT, Radius, SCROLLBAR_MIN_THUMB_HEIGHT,
    SCROLLBAR_WIDTH, Space, THUMBNAIL_SIZE, THUMBNAIL_SIZE_SMALL, TINT_ALPHA, TREE_INDENT, UNIT,
    UNREAD_DOT_SIZE,
};
use rouge::widgets::{
    ButtonVariant, FontRole, Radii, SelectionState, Slotted, UiStyle, UiStyles, button, list_row,
};
use rouge_stories::{Controls, Stories};

const SWATCH: f32 = Space::X16.px();
const TILE: f32 = 112.0;
const CURVE: (f32, f32) = (112.0, 32.0);
const LANE: f32 = 176.0;
const PUCK: f32 = Space::X4.px();
const HOLD_SECONDS: f32 = 0.3;
const RADII: [Radius; 5] = [
    Radius::Inner,
    Radius::Control,
    Radius::Panel,
    Radius::Window,
    Radius::Full,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Corners {
    Default,
    Sharp,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Curve {
    Pace(Pace),
    Hold,
}

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Spacing/Scale", spacing)
        .story("Foundations/Spacing/Sizes", sizes)
        .story("Foundations/Radius/Scale", radius)
        .story("Foundations/Motion/Pace", motion)
        .story("Foundations/Motion/Scale", scalars)
        .story("Foundations/Color/Opacity", opacity)
}

fn spacing(_: Controls) -> impl View {
    let rows = Space::ALL.map(|space| {
        view! {
            <div flex items_center gap=Space::X4 h=Space::X8>
                <div w=Space::X24 flex_none>
                    <text small primary font=FontRole::Code>{format!("Space::{space:?}")}</text>
                </div>
                <div w=Space::X12 flex_none><text small muted font=FontRole::Code>{format!("{} px", space.px())}</text></div>
                <div h=Space::X4 w=space bg=Role::Accent rounded=Radius::Inner/>
            </div>
        }
    });
    page(view! {
        <div flex col gap=Space::X6>
            <text small secondary>
                {format!("One unit is {UNIT} px and every distance is a step of the unit. A hairline is {HAIRLINE} px.")}
            </text>
            <div flex col>{..rows}</div>
            {gaps()}
        </div>
    })
}

fn gaps() -> impl View {
    let samples = [Space::X1, Space::X2, Space::X4, Space::X6].map(|space| {
        let block = || view! { <div size=Space::X6 rounded=Radius::Inner bg=Role::SurfaceSelected/> };
        view! {
            <div flex col gap=Space::X2 items_start>
                <div flex gap=space p=space rounded=Radius::Control border=1.0 border_color=Role::Border
                     bg=Role::Surface>
                    {block()}
                    {block()}
                </div>
                <text caption muted font=FontRole::Code>{format!("gap, p = {}", space.px())}</text>
            </div>
        }
    });
    view! {
        <div flex col gap=Space::X3>
            <text title primary>"In use"</text>
            <div flex flex_wrap gap=Space::X6>{..samples}</div>
        </div>
    }
}

fn sizes(_: Controls) -> impl View {
    let heights = [
        ("ICON_BUTTON_SIZE", ICON_BUTTON_SIZE, "Icon buttons, small controls"),
        ("ROW_HEIGHT", ROW_HEIGHT, "Rows and controls with a pointer"),
        ("GROUP_HEIGHT", GROUP_HEIGHT, "Group headers, table rows"),
        ("BAR_HEIGHT", BAR_HEIGHT, "Bars"),
        ("CONTROL_HEIGHT_LARGE", CONTROL_HEIGHT_LARGE, "Controls on touch"),
    ]
    .map(|(name, height, used)| {
        view! {
            <div flex col justify_center h=height px=Space::X3 rounded=Radius::Control bg=Role::Surface
                 border=1.0 border_color=Role::Border>
                <div flex items_baseline justify_between gap=Space::X3>
                    <text small primary font=FontRole::Code truncate>{format!("{name} {height}")}</text>
                    <text small muted truncate>{used}</text>
                </div>
            </div>
        }
    });
    let marks = [
        ("UNREAD_DOT_SIZE", UNREAD_DOT_SIZE, Radius::Full),
        ("ICON_SIZE_SMALL", ICON_SIZE_SMALL, Radius::Inner),
        ("ICON_SIZE", ICON_SIZE, Radius::Inner),
        ("CHECKBOX_SIZE", CHECKBOX_SIZE, Radius::Inner),
        ("COUNT_HEIGHT", COUNT_HEIGHT, Radius::Full),
        ("BASE_SIZE", BASE_SIZE, Radius::Inner),
        ("ICON_SIZE_LARGE", ICON_SIZE_LARGE, Radius::Inner),
        ("BADGE_HEIGHT", BADGE_HEIGHT, Radius::Full),
        ("CHECKBOX_SIZE_LARGE", CHECKBOX_SIZE_LARGE, Radius::Control),
        ("SCROLLBAR_WIDTH", SCROLLBAR_WIDTH, Radius::Full),
    ]
    .map(|(name, size, radius)| {
        view! {
            <div flex items_center gap=Space::X3 h=GROUP_HEIGHT border_t=1.0 border_color=Role::BorderSubtle>
                <div flex items_center justify_center size=CHECKBOX_SIZE_LARGE flex_none>
                    <div size=size rounded=radius bg=Role::Accent/>
                </div>
                <div flex_1 min_w=0.0><text small primary font=FontRole::Code truncate>{name}</text></div>
                <text small muted font=FontRole::Code no_wrap>{format!("{size}")}</text>
            </div>
        }
    });
    let measures = [
        ("HAIRLINE", HAIRLINE),
        ("RAIL_WIDTH", RAIL_WIDTH),
        ("TREE_INDENT", TREE_INDENT),
        ("FLOATING_INSET", FLOATING_INSET),
        ("CONTROL_PADDING_X_SMALL", CONTROL_PADDING_X_SMALL),
        ("CONTROL_PADDING_X_MEDIUM", CONTROL_PADDING_X_MEDIUM),
        ("CONTROL_PADDING_X_LARGE", CONTROL_PADDING_X_LARGE),
        ("SCROLLBAR_MIN_THUMB_HEIGHT", SCROLLBAR_MIN_THUMB_HEIGHT),
        ("THUMBNAIL_SIZE_SMALL", THUMBNAIL_SIZE_SMALL),
        ("THUMBNAIL_SIZE", THUMBNAIL_SIZE),
        ("MODAL_TOP_OFFSET", MODAL_TOP_OFFSET),
        ("COMPOSER_MIN_HEIGHT", COMPOSER_MIN_HEIGHT),
        ("MENU_WIDTH", MENU_WIDTH),
        ("CARD_WIDTH", CARD_WIDTH),
        ("COMPLETION_WIDTH", COMPLETION_WIDTH),
        ("PICKER_LIST_HEIGHT", PICKER_LIST_HEIGHT),
        ("MODAL_WIDTH_COMPACT", MODAL_WIDTH_COMPACT),
        ("PICKER_WIDTH", PICKER_WIDTH),
        ("POPOVER_WIDTH", POPOVER_WIDTH),
        ("PICKER_PREVIEW_LIST_WIDTH", PICKER_PREVIEW_LIST_WIDTH),
        ("MODAL_WIDTH", MODAL_WIDTH),
        ("MODAL_WIDTH_WIDE", MODAL_WIDTH_WIDE),
        ("PICKER_PREVIEW_HEIGHT", PICKER_PREVIEW_HEIGHT),
        ("PREVIEW_WIDTH", PREVIEW_WIDTH),
        ("PICKER_PREVIEW_WIDTH", PICKER_PREVIEW_WIDTH),
    ]
    .map(|(name, value)| measure(name, format!("{value}")));
    page(view! {
        <div flex col gap=Space::X8>
            <div flex col gap=Space::X3>
                <text title primary>"Heights"</text>
                <div flex col gap=Space::X2>{..heights}</div>
            </div>
            <div flex col gap=Space::X3>
                <text title primary>"Marks"</text>
                <div flex col>{..marks}</div>
            </div>
            <div flex col gap=Space::X3>
                <text title primary>"Measures"</text>
                <div flex col>{..measures}</div>
            </div>
        </div>
    })
}

fn measure(name: &'static str, value: String) -> impl View {
    view! {
        <div flex items_center justify_between gap=Space::X3 h=ROW_HEIGHT border_t=1.0
             border_color=Role::BorderSubtle>
            <text small primary font=FontRole::Code truncate>{name}</text>
            <text small muted font=FontRole::Code no_wrap>{value}</text>
        </div>
    }
}

fn radius(controls: Controls) -> impl View {
    let corners = controls.choice(
        "radii",
        [Corners::Default, Corners::Sharp],
        Corners::Default,
    );
    dynamic(move || {
        let radii = match corners.get() {
            Corners::Default => Radii::DEFAULT,
            Corners::Sharp => Radii::SHARP,
        };
        UiStyle {
            radii,
            ..UiStyle::current()
        }
        .provide();
        let shapes = RADII.map(|radius| {
            let px = radii.px(radius);
            let shown = if radius == Radius::Full {
                "Full".to_owned()
            } else {
                format!("{radius:?} {px}")
            };
            view! {
                <div flex col items_center gap=Space::X2>
                    <div size=SWATCH rounded=radius bg=Role::SurfaceSelected border=1.0 border_color=Role::Border/>
                    <text caption muted font=FontRole::Code no_wrap>{shown}</text>
                </div>
            }
        });
        let rows = [
            ("Inbox", SelectionState::Selected),
            ("Drafts", SelectionState::None),
            ("Archive", SelectionState::None),
        ]
        .map(|(label, selection)| {
            view! { <list_row selection=selection><text body primary>{label}</text></list_row> }
        });
        let inset = radii.floating_inset();
        view! {
            <div flex col items_center gap=Space::X8 p=Space::X4>
                <div flex flex_wrap justify_center gap=Space::X6>{..shapes}</div>
                <div flex col items_center gap=Space::X3>
                    <div flex col w=MENU_WIDTH p=inset rounded=Radius::Panel bg=Role::Elevated
                         border=1.0 border_color=Role::Border test_id="concentric">
                        {..rows}
                    </div>
                    <text caption muted font=FontRole::Code>
                        {format!("panel {} · inset {inset} · control {}", radii.panel, radii.control)}
                    </text>
                </div>
                <div flex flex_wrap justify_center gap=Space::X3>
                    {button("Secondary").variant(ButtonVariant::Secondary)}
                    {button("Primary").variant(ButtonVariant::Primary)}
                </div>
            </div>
        }
    })
}

fn motion(controls: Controls) -> impl View {
    let reduced = controls.bool("reduced motion", false);
    let far = signal(false);
    let rows = dynamic(move || {
        if reduced.get() {
            MotionScale::None.provide();
        }
        let rows: Vec<_> = Pace::ALL
            .map(Curve::Pace)
            .into_iter()
            .chain([Curve::Hold])
            .map(|curve| pace_row(curve, far))
            .collect();
        view! { <div flex col>{..rows}</div> }
    });
    let at = move || {
        if far.get() {
            "Target: the end"
        } else {
            "Target: the start"
        }
    };
    page(view! {
        <div flex col gap=Space::X4>
            <text small secondary>
                "A pace that moves something is a spring, so a move can be interrupted and keeps its velocity. A water pace has a fixed length, because its shader runs on a clock. Hold is a linear wait. With reduced motion every pace is instant."
            </text>
            <div flex items_center gap=Space::X4>
                <button label="Play" test_id="play" variant=ButtonVariant::Primary on_click={move || far.toggle()}/>
                <text small muted test_id="motion-at">{at}</text>
            </div>
            {rows}
        </div>
    })
}

fn pace_row(curve: Curve, far: Signal<bool>) -> impl View {
    let theme = Theme::current();
    let (name, detail, samples, timing): (String, String, Vec<f32>, Timing) = match curve {
        Curve::Pace(pace) => {
            let (detail, samples) = match pace.timing() {
                Timing::Spring(spring) => {
                    let (samples, settles) = response(spring);
                    let detail = format!(
                        "{} / {} · {:.0} ms",
                        spring.stiffness,
                        spring.damping,
                        settles * 1000.0
                    );
                    (detail, samples)
                }
                Timing::Tween(tween) => {
                    let samples = (0..=SAMPLES)
                        .map(|step| tween.easing().apply(step as f32 / SAMPLES as f32))
                        .collect();
                    let detail =
                        format!("{:?} · {:.0} ms", tween.easing(), tween.seconds() * 1000.0);
                    (detail, samples)
                }
            };
            (format!("Pace::{pace:?}"), detail, samples, pace.into())
        }
        Curve::Hold => (
            format!("Hold::seconds({HOLD_SECONDS})"),
            "linear".to_owned(),
            (0..=SAMPLES)
                .map(|step| step as f32 / SAMPLES as f32)
                .collect(),
            Hold::seconds(HOLD_SECONDS).into(),
        ),
    };
    let curve = canvas(move |painter| {
        let size = painter.size();
        let level = |value: f32| size.height - 4.0 - value * (size.height - 12.0);
        let palette = theme.get();
        let target = Path::builder()
            .move_to(0.0, level(1.0))
            .line_to(size.width, level(1.0))
            .build();
        painter.stroke(&target, 1.0, palette.border_subtle);
        let step = size.width / (samples.len() - 1) as f32;
        let path = samples
            .iter()
            .enumerate()
            .fold(
                Path::builder().move_to(0.0, level(0.0)),
                |path, (index, value)| path.line_to(index as f32 * step, level(*value)),
            )
            .build();
        painter.stroke_round(&path, 1.5, palette.accent);
    })
    .w(CURVE.0)
    .h(CURVE.1)
    .flex_none();
    let lane = view! {
        <div w=LANE h=PUCK flex_none rounded=Radius::Full bg=Role::SurfaceHover>
            <div size=PUCK rounded=Radius::Full bg=Role::Accent transition=timing
                 translate_x={move || if far.get() { LANE - PUCK } else { 0.0 }}/>
        </div>
    };
    view! {
        <div flex col gap=Space::X2 py=Space::X3 border_t=1.0 border_color=Role::BorderSubtle>
            <div flex items_center justify_between gap=Space::X3>
                <text small primary font=FontRole::Code no_wrap>{name}</text>
                <text small muted font=FontRole::Code no_wrap>{detail}</text>
            </div>
            <div flex items_center gap=Space::X4>
                {curve}
                {lane}
            </div>
        </div>
    }
}

const SAMPLES: usize = 60;

fn response(spring: Spring) -> (Vec<f32>, f32) {
    const STEP: f32 = 0.00025;
    const STEPS: usize = 2400;
    let every = STEPS / SAMPLES;
    let (mut value, mut velocity, mut settles) = (0.0_f32, 0.0_f32, 0.0_f32);
    let mut samples = Vec::with_capacity(SAMPLES + 1);
    for index in 0..=STEPS {
        if index % every == 0 {
            samples.push(value);
        }
        velocity +=
            (spring.stiffness * (1.0 - value) - spring.damping * velocity) / spring.mass * STEP;
        value += velocity * STEP;
        if (value - 1.0).abs() > 0.002 {
            settles = index as f32 * STEP;
        }
    }
    (samples, settles)
}

fn scalars(_: Controls) -> impl View {
    let pressed = signal(false);
    let scaled = |name: &'static str, scale: f32, detail: &'static str| {
        view! {
            <div flex col items_center gap=Space::X3 w=TILE>
                <div flex items_center justify_center size=Space::X16>
                    <div size=Space::X12 rounded=Radius::Control bg=Role::Accent
                         scale={move || if pressed.get() { scale } else { 1.0 }} transition=Pace::Press/>
                </div>
                <div flex col items_center>
                    <text small primary font=FontRole::Code>{name}</text>
                    <text small muted font=FontRole::Code>{format!("{scale}")}</text>
                    <text caption muted>{detail}</text>
                </div>
            </div>
        }
    };
    let state = move || if pressed.get() { "Scaled" } else { "At rest" };
    view! {
        <div flex col items_center gap=Space::X6 p=Space::X4>
            <div flex justify_center gap=Space::X2>
                {scaled("PRESS_SCALE", PRESS_SCALE, "A pressed control")}
                {scaled("POP_SCALE", POP_SCALE, "A panel opening")}
                {scaled("GRAB_SCALE", GRAB_SCALE, "A grabbed thumb")}
            </div>
            <div flex items_center gap=Space::X4>
                <button label="Scale" test_id="scale" variant=ButtonVariant::Secondary on_click={move || pressed.toggle()}/>
                <text small muted test_id="scale-state">{state}</text>
            </div>
        </div>
    }
}

fn opacity(_: Controls) -> impl View {
    let theme = Theme::current();
    let tint = move || theme.get().accent.with_alpha(TINT_ALPHA);
    let row = |name: &'static str, value: f32, swatch: Div, detail: &'static str| {
        view! {
            <div flex items_center gap=Space::X4 py=Space::X2 border_t=1.0 border_color=Role::BorderSubtle>
                {swatch.size(BAR_HEIGHT).flex_none().rounded(Radius::Control)}
                <div flex col flex_1 min_w=0.0>
                    <text small primary font=FontRole::Code truncate>{name}</text>
                    <text caption muted>{detail}</text>
                </div>
                <text small muted font=FontRole::Code no_wrap>{format!("{value}")}</text>
            </div>
        }
    };
    view! {
        <div flex col w={MENU_WIDTH + Space::X24.px()} p=Space::X4>
            {row("Opaque", 1.0, div().bg(Role::Accent), "The accent")}
            {row(
                "DISABLED_OPACITY",
                DISABLED_OPACITY,
                div().bg(Role::Accent).opacity(DISABLED_OPACITY),
                "A disabled control",
            )}
            {row("TINT_ALPHA", TINT_ALPHA, div().bg(tint), "The accent as a tint")}
        </div>
    }
}
