use crate::prop::PropFrom;
use rouge_reactive::{Memo, ReadSignal, Signal, expect_context, provide_context, signal};
use rouge_render::Color;
use rouge_theme::{
    ButtonVariant, ControlState, NoticeTone, Rgba, Role, SelectionState, SemanticStyle, UiPalette,
    identity,
};
use std::ops::Deref;

pub type Palette = UiPalette<Color>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ground {
    Canvas,
    Surface,
    SurfaceHover,
    SurfaceSelected,
    Chrome,
    Elevated,
    Input,
    Sunken,
    Accent,
    AccentHover,
    AccentTint,
    Info,
    Positive,
    Warning,
    Destructive,
    Scrim,
    Glass,
    Deep,
}

impl Ground {
    const ALL: [Ground; 18] = [
        Ground::Canvas,
        Ground::Surface,
        Ground::SurfaceHover,
        Ground::SurfaceSelected,
        Ground::Chrome,
        Ground::Elevated,
        Ground::Input,
        Ground::Sunken,
        Ground::Accent,
        Ground::AccentHover,
        Ground::AccentTint,
        Ground::Info,
        Ground::Positive,
        Ground::Warning,
        Ground::Destructive,
        Ground::Scrim,
        Ground::Glass,
        Ground::Deep,
    ];

    const fn spec(self) -> (Role, Kind) {
        match self {
            Ground::Canvas => (Role::Canvas, Kind::Level(0.0)),
            Ground::Surface => (Role::Surface, Kind::Level(SURFACE)),
            Ground::SurfaceHover => (Role::SurfaceHover, Kind::Level(SURFACE_HOVER)),
            Ground::SurfaceSelected => (Role::SurfaceSelected, Kind::Level(SURFACE_SELECTED)),
            Ground::Chrome => (Role::Chrome, Kind::Level(SURFACE)),
            Ground::Elevated => (Role::Elevated, Kind::Level(SURFACE_SELECTED)),
            Ground::Input => (Role::Input, Kind::Level(SURFACE)),
            Ground::Sunken => (Role::Sunken, Kind::Level(SURFACE)),
            Ground::Accent => (Role::Accent, Kind::Hue(Ground::Accent)),
            Ground::AccentHover => (Role::AccentHover, Kind::Hue(Ground::Accent)),
            Ground::AccentTint => (Role::AccentTint, Kind::Level(SURFACE_SELECTED)),
            Ground::Info => (Role::Info, Kind::Hue(Ground::Info)),
            Ground::Positive => (Role::Positive, Kind::Hue(Ground::Positive)),
            Ground::Warning => (Role::Warning, Kind::Hue(Ground::Warning)),
            Ground::Destructive => (Role::Destructive, Kind::Hue(Ground::Destructive)),
            Ground::Scrim => (Role::Scrim, Kind::Fixed),
            Ground::Glass => (Role::Glass, Kind::Fixed),
            Ground::Deep => (Role::Deep, Kind::Fixed),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Ink {
    Color(Color),
    Hue(Color),
    #[default]
    Text,
    Secondary,
    Muted,
    Border,
    BorderSubtle,
    Accent,
    Info,
    Violet,
    Positive,
    Warning,
    Destructive,
}

impl Ink {
    pub(crate) fn is_visible(self) -> bool {
        !matches!(self, Ink::Color(color) | Ink::Hue(color) if color.a <= 0.0)
    }

    pub(crate) fn follows_ground(self) -> bool {
        !matches!(self, Ink::Color(_))
    }

    const fn of(role: Role) -> Ink {
        match role {
            Role::TextSecondary => Ink::Secondary,
            Role::TextMuted => Ink::Muted,
            Role::Border => Ink::Border,
            Role::BorderSubtle => Ink::BorderSubtle,
            Role::Accent | Role::AccentHover | Role::AccentInk => Ink::Accent,
            Role::Info => Ink::Info,
            Role::Positive => Ink::Positive,
            Role::Warning => Ink::Warning,
            Role::Destructive => Ink::Destructive,
            _ => Ink::Text,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fill {
    Inherit,
    Ground(Ground),
    Ink(Ink),
    Over(Ground, Ground),
}

impl Fill {
    pub(crate) fn is_visible(self) -> bool {
        !matches!(self, Fill::Ink(ink) if !ink.is_visible())
    }

    pub(crate) fn follows_ground(self) -> bool {
        !matches!(self, Fill::Ink(Ink::Color(_)))
    }

    fn of(role: Role) -> Fill {
        Ground::ALL
            .into_iter()
            .find(|ground| ground.spec().0 == role)
            .map_or(Fill::Ink(Ink::of(role)), Fill::Ground)
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Level(f32),
    Hue(Ground),
    Fixed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Backdrop {
    theme: Palette,
    color: Color,
    ink: Color,
    hue: Option<Ground>,
    plain: bool,
}

impl Backdrop {
    pub(crate) fn new(theme: &Palette) -> Backdrop {
        Backdrop {
            theme: *theme,
            color: theme.canvas,
            ink: theme.text,
            hue: None,
            plain: true,
        }
    }

    pub(crate) fn fill(&self, fill: Fill) -> Color {
        match fill {
            Fill::Inherit => self.color,
            Fill::Ground(ground) => self.ground(ground),
            Fill::Ink(ink) => self.ink(ink),
            Fill::Over(top, base) => self.ground(top).over(self.ground(base)),
        }
    }

    pub(crate) fn ink(&self, ink: Ink) -> Color {
        let theme = &self.theme;
        let hue = |color: Color| {
            if self.plain || contrast(color, self.color) >= DISTINCT {
                color
            } else {
                self.ink
            }
        };
        let tone = |own: Color, amount: f32| if self.plain { own } else { self.mix(amount) };
        match ink {
            Ink::Color(color) => color,
            Ink::Hue(color) => hue(color),
            Ink::Text => self.ink,
            Ink::Secondary => tone(theme.text_secondary, SECONDARY),
            Ink::Muted => tone(theme.text_muted, MUTED),
            Ink::Border => tone(theme.border, BORDER),
            Ink::BorderSubtle => tone(theme.border_subtle, BORDER_SUBTLE),
            Ink::Accent => hue(theme.accent_ink),
            Ink::Info => hue(theme.info),
            Ink::Violet => hue(identity(6, Rgba::from(theme.canvas).is_dark()).into()),
            Ink::Positive => hue(theme.positive),
            Ink::Warning => hue(theme.warning),
            Ink::Destructive => hue(theme.destructive),
        }
    }

    pub(crate) fn on(&self, fill: Fill) -> Backdrop {
        let paint = self.fill(fill);
        if paint.a <= 0.0 {
            return *self;
        }
        let color = paint.over(self.color);
        let kind = match fill {
            Fill::Inherit => return *self,
            Fill::Ground(ground) | Fill::Over(_, ground) => ground.spec().1,
            Fill::Ink(_) => Kind::Fixed,
        };
        let (ink, hue) = match kind {
            Kind::Level(_) => return Backdrop { color, ..*self },
            Kind::Hue(hue) if self.hue == Some(hue) => (*self.theme.get(hue.spec().0), None),
            Kind::Hue(Ground::Accent) => (self.theme.accent_foreground, Some(Ground::Accent)),
            Kind::Hue(Ground::Destructive) => {
                (self.theme.destructive_foreground, Some(Ground::Destructive))
            }
            Kind::Hue(hue) => (self.pole(color), Some(hue)),
            Kind::Fixed if contrast(self.ink, color) >= READABLE => {
                return Backdrop { color, ..*self };
            }
            Kind::Fixed => (self.pole(color), None),
        };
        Backdrop {
            color,
            ink,
            hue,
            plain: hue.is_none() && ink == self.theme.text,
            ..*self
        }
    }

    fn ground(&self, ground: Ground) -> Color {
        let (role, kind) = ground.spec();
        match kind {
            Kind::Hue(hue) if self.hue == Some(hue) && ground == hue => self.ink,
            Kind::Hue(hue) if self.hue == Some(hue) => self.mix(SECONDARY),
            Kind::Level(amount) if !self.plain => self.mix(amount),
            Kind::Level(_) | Kind::Hue(_) | Kind::Fixed => *self.theme.get(role),
        }
    }

    fn pole(&self, color: Color) -> Color {
        let (text, canvas) = (self.theme.text, self.theme.canvas);
        if contrast(text, color) >= contrast(canvas, color) {
            text
        } else {
            canvas
        }
    }

    fn mix(&self, amount: f32) -> Color {
        self.ink.with_alpha(self.ink.a * amount).over(self.color)
    }
}

fn contrast(ink: Color, backdrop: Color) -> f32 {
    Rgba::from(ink.over(backdrop)).contrast(Rgba::from(backdrop))
}

const READABLE: f32 = 4.5;
const DISTINCT: f32 = 3.0;
const SECONDARY: f32 = 0.84;
const MUTED: f32 = 0.7;
const BORDER: f32 = 0.36;
const BORDER_SUBTLE: f32 = 0.2;
const SURFACE: f32 = 0.12;
const SURFACE_HOVER: f32 = 0.18;
const SURFACE_SELECTED: f32 = 0.24;

impl Default for Fill {
    fn default() -> Self {
        Fill::Ink(Ink::Color(Color::TRANSPARENT))
    }
}

impl PropFrom<Color> for Fill {
    fn prop_from(color: Color) -> Self {
        Fill::Ink(Ink::Color(color))
    }
}

impl PropFrom<u32> for Fill {
    fn prop_from(hex: u32) -> Self {
        Fill::Ink(Ink::Color(Color::rgb(hex)))
    }
}

impl PropFrom<Ground> for Fill {
    fn prop_from(ground: Ground) -> Self {
        Fill::Ground(ground)
    }
}

impl PropFrom<Ink> for Fill {
    fn prop_from(ink: Ink) -> Self {
        Fill::Ink(ink)
    }
}

impl From<Color> for Ink {
    fn from(color: Color) -> Self {
        Ink::Color(color)
    }
}

impl PropFrom<Color> for Ink {
    fn prop_from(color: Color) -> Self {
        Ink::Color(color)
    }
}

impl PropFrom<u32> for Ink {
    fn prop_from(hex: u32) -> Self {
        Ink::Color(Color::rgb(hex))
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
        self.0.with(|palette| Backdrop::new(palette).fill(fill))
    }

    pub fn control_style(variant: ButtonVariant, state: ControlState) -> SemanticStyle<Ink, Fill> {
        semantic(UiPalette::ROLES.control_style(variant, state))
    }

    pub fn selection_style(state: SelectionState) -> SemanticStyle<Ink, Fill> {
        semantic(UiPalette::ROLES.selection_style(state))
    }

    pub fn notice_style(tone: NoticeTone) -> SemanticStyle<Ink, Fill> {
        semantic(UiPalette::ROLES.notice_style(tone))
    }
}

fn semantic(style: SemanticStyle<Role>) -> SemanticStyle<Ink, Fill> {
    SemanticStyle {
        foreground: Ink::of(style.foreground),
        background: style.background.map(Fill::of),
        emphasized: style.emphasized,
    }
}

impl Deref for Theme {
    type Target = ReadSignal<Palette>;

    fn deref(&self) -> &ReadSignal<Palette> {
        &self.1
    }
}
