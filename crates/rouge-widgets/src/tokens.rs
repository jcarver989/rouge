use crate::style::UiStyle;
use rouge_core::{Corners, Ease, LayoutTransition, Length, PropFrom, Spring, Timing, Tween};
use rouge_reactive::{Signal, provide_context, signal, use_context};

pub const UNIT: f32 = 4.0;
pub const HAIRLINE: f32 = 1.0;

pub const BASE_SIZE: f32 = 4.0 * UNIT;

pub const ROW_HEIGHT: f32 = 8.0 * UNIT;
pub const GROUP_HEIGHT: f32 = 8.0 * UNIT;
pub const BAR_HEIGHT: f32 = 10.0 * UNIT;
pub const ICON_BUTTON_SIZE: f32 = 6.0 * UNIT;
pub const ICON_SIZE: f32 = 4.0 * UNIT;
pub const ICON_SIZE_SMALL: f32 = 3.0 * UNIT;
pub const ICON_SIZE_LARGE: f32 = 5.0 * UNIT;
pub const CHECKBOX_SIZE: f32 = 4.0 * UNIT;
pub const CHECKBOX_SIZE_LARGE: f32 = 6.0 * UNIT;
pub const TREE_INDENT: f32 = Space::X3.px();
pub const ROW_INSET: f32 = Space::X2.px();
pub const SCROLLBAR_WIDTH: f32 = 3.0 * UNIT;
pub const SCROLLBAR_MIN_THUMB_HEIGHT: f32 = 8.0 * UNIT;

pub const GRID_COLUMNS: u16 = 12;
pub const GRID_GUTTER: Space = Space::X12;
pub const GRID_MARGIN: Space = Space::X6;

pub const DISABLED_OPACITY: f32 = 0.4;
pub const TINT_ALPHA: f32 = 0.16;
pub const PRESS_SCALE: f32 = 0.965;
pub const GRAB_SCALE: f32 = 1.5;
pub const POP_SCALE: f32 = 0.94;

pub const FLOATING_INSET: f32 = Radii::DEFAULT.floating_inset();

pub const CONTROL_PADDING_X_SMALL: f32 = Space::X2.px();
pub const CONTROL_PADDING_X_MEDIUM: f32 = Space::X3.px();
pub const CONTROL_PADDING_X_LARGE: f32 = Space::X4.px();
pub const CONTROL_HEIGHT_LARGE: f32 = 11.0 * UNIT;

pub const MODAL_WIDTH_COMPACT: f32 = 440.0;
pub const MODAL_WIDTH: f32 = 560.0;
pub const MODAL_WIDTH_WIDE: f32 = 680.0;
pub const PICKER_WIDTH: f32 = 440.0;
pub const PICKER_SPOTLIGHT_WIDTH: f32 = MODAL_WIDTH_WIDE;
pub const PICKER_LIST_HEIGHT: f32 = 360.0;
pub const PICKER_PREVIEW_LIST_WIDTH: f32 = POPOVER_WIDTH;
pub const PICKER_PREVIEW_WIDTH: f32 = POPOVER_WIDTH + PICKER_WIDTH;
pub const PICKER_PREVIEW_HEIGHT: f32 = PICKER_PREVIEW_WIDTH / 2.0;
pub const POPOVER_WIDTH: f32 = 520.0;
pub const MENU_WIDTH: f32 = 224.0;
pub const MODAL_TOP_OFFSET: f32 = Space::X24.px();

pub const UNREAD_DOT_SIZE: f32 = 2.0 * UNIT;
pub const COUNT_HEIGHT: f32 = 4.0 * UNIT;
pub const BADGE_HEIGHT: f32 = 5.0 * UNIT;
pub const THUMBNAIL_SIZE: f32 = Space::X24.px();
pub const THUMBNAIL_SIZE_SMALL: f32 = Space::X16.px();
pub const CARD_WIDTH: f32 = 70.0 * UNIT;
pub const COLUMN_WIDTH: f32 = 58.0 * UNIT;
pub const PREVIEW_WIDTH: f32 = 120.0 * UNIT;
pub const COMPLETION_WIDTH: f32 = 75.0 * UNIT;
pub const RAIL_WIDTH: f32 = 2.0 * HAIRLINE;
pub const COMPOSER_MIN_HEIGHT: f32 = 20.0 * UNIT;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Space {
    X1 = 1,
    X2 = 2,
    X3 = 3,
    X4 = 4,
    X6 = 6,
    X8 = 8,
    X12 = 12,
    X16 = 16,
    X24 = 24,
}

impl Space {
    pub const ALL: [Space; 9] = [
        Space::X1,
        Space::X2,
        Space::X3,
        Space::X4,
        Space::X6,
        Space::X8,
        Space::X12,
        Space::X16,
        Space::X24,
    ];

    pub const fn units(self) -> f32 {
        self as u8 as f32
    }

    pub const fn px(self) -> f32 {
        self.units() * UNIT
    }
}

impl From<Space> for Length {
    fn from(space: Space) -> Self {
        Length::Px(space.px())
    }
}

impl PropFrom<Space> for Length {
    fn prop_from(space: Space) -> Self {
        space.into()
    }
}

/// Corner radius scale. Nested shapes stay concentric when inner radius = outer radius - padding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Radius {
    /// Rows, selections, segments and chips that sit inside a control or panel.
    Inner,
    /// Buttons, inputs, segmented controls and tooltips.
    Control,
    Panel,
    Window,
    /// Circles and pills for dots, tracks, thumbs and round icon buttons. Never use it on something holding text.
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Radii {
    pub inner: f32,
    pub control: f32,
    pub panel: f32,
    pub window: f32,
}

impl Radii {
    pub const DEFAULT: Self = Self {
        inner: 2.0 * UNIT,
        control: 3.0 * UNIT,
        panel: 4.0 * UNIT,
        window: 5.0 * UNIT,
    };

    pub const SHARP: Self = Self {
        inner: 0.0,
        control: 0.0,
        panel: 0.0,
        window: 0.0,
    };

    pub const fn px(self, radius: Radius) -> f32 {
        match radius {
            Radius::Inner => self.inner,
            Radius::Control => self.control,
            Radius::Panel => self.panel,
            Radius::Window => self.window,
            // Renderers clamp a radius to half the shorter side; finite so scaling it on the GPU can't overflow.
            Radius::Full => 1.0e6,
        }
    }

    pub const fn floating_inset(self) -> f32 {
        let inset = self.panel - self.control;
        if inset > 0.0 {
            (inset / UNIT) as u32 as f32 * UNIT
        } else {
            0.0
        }
    }

    /// A step of [`UNIT`] down for controls shorter than [`ROW_HEIGHT`] and up for taller ones.
    pub const fn control_at(self, height: f32) -> f32 {
        if height < ROW_HEIGHT {
            (self.control - UNIT).max(0.0)
        } else if height > ROW_HEIGHT && self.control > 0.0 {
            self.control + UNIT
        } else {
            self.control
        }
    }
}

impl Default for Radii {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Radius {
    pub const ALL: [Radius; 5] = [
        Radius::Inner,
        Radius::Control,
        Radius::Panel,
        Radius::Window,
        Radius::Full,
    ];

    pub const fn px(self) -> f32 {
        Radii::DEFAULT.px(self)
    }
}

impl From<Radius> for Corners {
    fn from(radius: Radius) -> Self {
        Corners::all(UiStyle::current().radii.px(radius))
    }
}

impl PropFrom<Radius> for Corners {
    fn prop_from(radius: Radius) -> Self {
        radius.into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    Quick,
    QuickMove,
    QuickLayout,
    QuickRipple,
    Press,
    Move,
    Enter,
    Exit,
    Layout,
    Gesture,
    Slide,
    Pop,
    Stretch,
    Ripple,
    Pour,
    PourLarge,
    Still,
    Drain,
    DrainLarge,
    Tide,
    Slack,
    Ebb,
    Surface,
}

impl Pace {
    pub const ALL: [Pace; 23] = [
        Pace::Quick,
        Pace::QuickMove,
        Pace::QuickLayout,
        Pace::QuickRipple,
        Pace::Press,
        Pace::Move,
        Pace::Enter,
        Pace::Exit,
        Pace::Layout,
        Pace::Gesture,
        Pace::Slide,
        Pace::Pop,
        Pace::Stretch,
        Pace::Ripple,
        Pace::Pour,
        Pace::PourLarge,
        Pace::Still,
        Pace::Drain,
        Pace::DrainLarge,
        Pace::Tide,
        Pace::Slack,
        Pace::Ebb,
        Pace::Surface,
    ];

    pub const fn timing(self) -> Timing {
        match self {
            Pace::Quick => tween(0.1, Ease::Out),
            Pace::QuickMove => tween(0.14, Ease::Out),
            Pace::QuickLayout => tween(0.18, Ease::Out),
            Pace::QuickRipple => tween(0.25, Ease::Linear),
            Pace::Press | Pace::Move | Pace::Enter => spring(600.0, 40.0),
            Pace::Exit => spring(900.0, 60.0),
            Pace::Layout => spring(260.0, 32.0),
            Pace::Gesture => spring(320.0, 30.0),
            Pace::Slide => spring(320.0, 36.0),
            Pace::Pop => spring(520.0, 22.0),
            Pace::Stretch => tween(0.34, Ease::InOut),
            Pace::Ripple => tween(1.0, Ease::Linear),
            Pace::Pour | Pace::Still => tween(0.1, Ease::Linear),
            Pace::PourLarge => tween(0.16, Ease::Linear),
            Pace::Drain | Pace::Slack => tween(0.12, Ease::Linear),
            Pace::DrainLarge => tween(0.18, Ease::Linear),
            Pace::Tide => tween(0.24, Ease::cubic_bezier(0.18, 1.0, 0.32, 1.0)),
            Pace::Ebb => tween(0.2, Ease::cubic_bezier(0.4, 0.0, 0.2, 1.0)),
            Pace::Surface => tween(0.26, Ease::cubic_bezier(0.7, 0.0, 0.6, 1.0)),
        }
    }

    pub(crate) const fn seconds(self) -> f32 {
        match self.timing() {
            Timing::Tween(tween) => tween.seconds(),
            Timing::Spring(_) => panic!("a spring has no fixed length"),
        }
    }
}

const fn spring(stiffness: f32, damping: f32) -> Timing {
    Timing::Spring(Spring::new(stiffness, damping))
}

const fn tween(seconds: f32, ease: Ease) -> Timing {
    Timing::Tween(Tween::new(seconds).ease(ease))
}

impl From<Pace> for Timing {
    fn from(pace: Pace) -> Self {
        match MotionScale::current() {
            MotionScale::Full => pace.timing(),
            MotionScale::None => Tween::new(0.0).into(),
        }
    }
}

pub fn tension() -> LayoutTransition {
    LayoutTransition::new(Pace::Move)
        .size()
        .trailing(Pace::Stretch)
}

impl PropFrom<Pace> for LayoutTransition {
    fn prop_from(pace: Pace) -> Self {
        Timing::from(pace).into()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MotionScale {
    #[default]
    Full,
    None,
}

impl MotionScale {
    pub fn provide(self) -> Signal<MotionScale> {
        let scale = signal(self);
        provide_context(scale);
        scale
    }

    pub fn current() -> MotionScale {
        use_context::<Signal<MotionScale>>().map_or_default(|scale| scale.get_untracked())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hold(f32);

impl Hold {
    pub const fn seconds(seconds: f32) -> Self {
        Hold(seconds)
    }
}

impl From<Hold> for Timing {
    fn from(hold: Hold) -> Self {
        Tween::new(hold.0).ease(Ease::Linear).into()
    }
}
