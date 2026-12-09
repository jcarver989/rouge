use crate::prop::PropFrom;
use rouge_reactive::{Memo, ReadSignal, Signal, expect_context, provide_context, signal};
use rouge_render::Color;
use rouge_theme::{
    ButtonVariant, ControlState, NoticeTone, Role, SelectionState, SemanticStyle, UiPalette,
};
use std::ops::Deref;

pub type Palette = UiPalette<Color>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fill {
    Color(Color),
    Role(Role),
    Over(Role, Role),
}

impl Fill {
    pub fn resolve(self, palette: &Palette) -> Color {
        match self {
            Fill::Color(color) => color,
            Fill::Role(role) => *palette.get(role),
            Fill::Over(top, base) => palette.get(top).over(*palette.get(base)),
        }
    }

    pub(crate) fn is_visible(self) -> bool {
        !matches!(self, Fill::Color(color) if color.a <= 0.0)
    }

    pub(crate) fn ink(self) -> Option<Role> {
        match self {
            Fill::Role(role @ (Role::Accent | Role::AccentHover | Role::Destructive)) => Some(role),
            _ => None,
        }
    }
}

pub(crate) fn ink_on(palette: &Palette, role: Role) -> Palette {
    let base = *palette.get(role);
    let ink = match role {
        Role::Destructive => palette.destructive_foreground,
        _ => palette.accent_foreground,
    };
    let mix = |amount: f32| ink.with_alpha(ink.a * amount).over(base);
    UiPalette::ROLES.map(|part| match part {
        Role::Canvas => base,
        Role::Surface | Role::Chrome | Role::Input | Role::Sunken => mix(SURFACE),
        Role::SurfaceHover => mix(SURFACE_HOVER),
        Role::SurfaceSelected | Role::Elevated | Role::AccentTint => mix(SURFACE_SELECTED),
        Role::TextSecondary | Role::AccentHover => mix(SECONDARY),
        Role::TextMuted => mix(MUTED),
        Role::Border => mix(BORDER),
        Role::BorderSubtle => mix(BORDER_SUBTLE),
        Role::Scrim | Role::Glass | Role::Deep => *palette.get(part),
        Role::Text
        | Role::Accent
        | Role::AccentForeground
        | Role::AccentInk
        | Role::Info
        | Role::Positive
        | Role::Warning
        | Role::Destructive
        | Role::DestructiveForeground => ink,
    })
}

const SECONDARY: f32 = 0.84;
const MUTED: f32 = 0.7;
const BORDER: f32 = 0.36;
const BORDER_SUBTLE: f32 = 0.2;
const SURFACE: f32 = 0.12;
const SURFACE_HOVER: f32 = 0.18;
const SURFACE_SELECTED: f32 = 0.24;

impl Default for Fill {
    fn default() -> Self {
        Fill::Color(Color::TRANSPARENT)
    }
}

impl PropFrom<Color> for Fill {
    fn prop_from(color: Color) -> Self {
        Fill::Color(color)
    }
}

impl PropFrom<u32> for Fill {
    fn prop_from(hex: u32) -> Self {
        Fill::Color(Color::rgb(hex))
    }
}

impl PropFrom<Role> for Fill {
    fn prop_from(role: Role) -> Self {
        Fill::Role(role)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme(Signal<Palette>, ReadSignal<Palette>);

impl Theme {
    pub fn new<T: Into<Color>>(palette: UiPalette<T>) -> Theme {
        let palette = signal(palette.map(Into::into));
        Theme(palette, palette.read_only())
    }

    pub fn provide<T: Into<Color>>(palette: UiPalette<T>) -> Theme {
        let theme = Theme::new(palette);
        provide_context(theme);
        theme
    }

    #[track_caller]
    pub fn current() -> Theme {
        expect_context()
    }

    pub fn set<T: Into<Color>>(&self, palette: UiPalette<T>) {
        self.0.set_if_changed(palette.map(Into::into));
    }

    #[track_caller]
    pub fn color(self, role: Role) -> Memo<Color> {
        self.0.select(move |palette| *palette.get(role))
    }

    pub fn resolve(&self, fill: Fill) -> Color {
        self.0.with(|palette| fill.resolve(palette))
    }

    pub fn control_style(variant: ButtonVariant, state: ControlState) -> SemanticStyle<Fill> {
        UiPalette::ROLES
            .control_style(variant, state)
            .map(Fill::Role)
    }

    pub fn selection_style(state: SelectionState) -> SemanticStyle<Fill> {
        UiPalette::ROLES.selection_style(state).map(Fill::Role)
    }

    pub fn notice_style(tone: NoticeTone) -> SemanticStyle<Fill> {
        UiPalette::ROLES.notice_style(tone).map(Fill::Role)
    }
}

impl Deref for Theme {
    type Target = ReadSignal<Palette>;

    fn deref(&self) -> &ReadSignal<Palette> {
        &self.1
    }
}
