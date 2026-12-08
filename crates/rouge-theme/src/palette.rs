use crate::{Appearance, Rgba};
use serde::{Deserialize, Serialize};

macro_rules! roles {
    ($($role:ident: $name:ident),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        pub struct UiPalette<T = Rgba> {
            $(pub $role: T,)*
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum Role {
            $($name,)*
        }

        impl<T> UiPalette<T> {
            pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> UiPalette<U> {
                UiPalette { $($role: f(self.$role),)* }
            }

            #[must_use]
            pub const fn get(&self, role: Role) -> &T {
                match role {
                    $(Role::$name => &self.$role,)*
                }
            }
        }

        impl UiPalette<Role> {
            pub const ROLES: Self = UiPalette { $($role: Role::$name,)* };
        }
    };
}

roles!(
    canvas: Canvas,
    surface: Surface,
    surface_hover: SurfaceHover,
    surface_selected: SurfaceSelected,
    chrome: Chrome,
    elevated: Elevated,
    input: Input,
    sunken: Sunken,
    text: Text,
    text_secondary: TextSecondary,
    text_muted: TextMuted,
    border: Border,
    border_subtle: BorderSubtle,
    accent: Accent,
    accent_hover: AccentHover,
    accent_tint: AccentTint,
    accent_foreground: AccentForeground,
    info: Info,
    positive: Positive,
    warning: Warning,
    destructive: Destructive,
    destructive_foreground: DestructiveForeground,
    scrim: Scrim,
    glass: Glass,
    deep: Deep,
);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Destructive,
    #[default]
    Ghost,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum InteractionState {
    #[default]
    Rest,
    Hovered,
    Disabled,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ControlState {
    pub interaction: InteractionState,
    pub selected: bool,
}

impl ControlState {
    #[must_use]
    pub const fn new(interaction: InteractionState) -> Self {
        Self {
            interaction,
            selected: false,
        }
    }

    #[must_use]
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectionState {
    #[default]
    None,
    Selected,
    Focused,
    Disabled,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NoticeTone {
    Neutral,
    #[default]
    Info,
    Positive,
    Warning,
    Error,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ModalSize {
    Compact,
    #[default]
    Medium,
    Wide,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticStyle<T = Rgba> {
    pub foreground: T,
    pub background: Option<T>,
    pub emphasized: bool,
}

impl<T> SemanticStyle<T> {
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> SemanticStyle<U> {
        SemanticStyle {
            foreground: f(self.foreground),
            background: self.background.map(f),
            emphasized: self.emphasized,
        }
    }
}

impl<T: Copy> UiPalette<T> {
    #[must_use]
    pub fn control_style(self, variant: ButtonVariant, state: ControlState) -> SemanticStyle<T> {
        let (foreground, background) = match (variant, state.interaction, state.selected) {
            (ButtonVariant::Primary, InteractionState::Hovered, _) => {
                (self.accent_foreground, Some(self.accent_hover))
            }
            (ButtonVariant::Primary, _, _) => (self.accent_foreground, Some(self.accent)),
            (ButtonVariant::Destructive, InteractionState::Hovered, _) => {
                (self.destructive, Some(self.surface_hover))
            }
            (ButtonVariant::Destructive, _, _) => (self.destructive, None),
            (ButtonVariant::Ghost, _, true) => (self.accent, Some(self.accent_tint)),
            (ButtonVariant::Secondary | ButtonVariant::Ghost, InteractionState::Hovered, _) => {
                (self.text, Some(self.surface_hover))
            }
            (ButtonVariant::Secondary, _, _) => (self.text, Some(self.elevated)),
            (ButtonVariant::Ghost, _, false) => (self.text_secondary, None),
        };
        SemanticStyle {
            foreground,
            background,
            emphasized: state.selected,
        }
    }
    #[must_use]
    pub fn selection_style(self, state: SelectionState) -> SemanticStyle<T> {
        match state {
            SelectionState::None => SemanticStyle {
                foreground: self.text,
                background: Some(self.surface),
                emphasized: false,
            },
            SelectionState::Selected => SemanticStyle {
                foreground: self.text,
                background: Some(self.surface_selected),
                emphasized: false,
            },
            SelectionState::Focused => SemanticStyle {
                foreground: self.accent_foreground,
                background: Some(self.accent),
                emphasized: true,
            },
            SelectionState::Disabled => SemanticStyle {
                foreground: self.text_muted,
                background: Some(self.surface),
                emphasized: false,
            },
        }
    }
    #[must_use]
    pub fn notice_style(self, tone: NoticeTone) -> SemanticStyle<T> {
        let foreground = match tone {
            NoticeTone::Neutral => self.text_secondary,
            NoticeTone::Info => self.info,
            NoticeTone::Positive => self.positive,
            NoticeTone::Warning => self.warning,
            NoticeTone::Error => self.destructive,
        };
        SemanticStyle {
            foreground,
            background: None,
            emphasized: matches!(tone, NoticeTone::Warning | NoticeTone::Error),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scheme {
    #[default]
    Nisene,
    Rio,
}

impl Scheme {
    pub const ALL: [Scheme; 2] = [Scheme::Nisene, Scheme::Rio];

    #[must_use]
    pub const fn palette(self, appearance: Appearance) -> UiPalette {
        match (self, appearance) {
            (Scheme::Nisene, Appearance::Light) => NISENE_LIGHT,
            (Scheme::Nisene, Appearance::Dark) => NISENE_DARK,
            (Scheme::Rio, Appearance::Light) => RIO_LIGHT,
            (Scheme::Rio, Appearance::Dark) => RIO_DARK,
        }
    }
}

impl UiPalette {
    #[must_use]
    pub const fn for_dark(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }

    #[must_use]
    pub const fn light() -> Self {
        Scheme::Nisene.palette(Appearance::Light)
    }

    #[must_use]
    pub const fn dark() -> Self {
        Scheme::Nisene.palette(Appearance::Dark)
    }
}

const NISENE_LIGHT: UiPalette = UiPalette {
    canvas: Rgba::rgb(0xf4f8f5),
    surface: Rgba::rgb(0xf4f8f5),
    surface_hover: Rgba::new(26, 66, 52, 15),
    surface_selected: Rgba::new(26, 66, 52, 26),
    chrome: Rgba::rgb(0xeaf2ed),
    elevated: Rgba::rgb(0xfcfefd),
    input: Rgba::rgb(0xffffff),
    sunken: Rgba::rgb(0xe6efe9),
    text: Rgba::rgb(0x18241f),
    text_secondary: Rgba::rgb(0x3f4f48),
    text_muted: Rgba::rgb(0x5b6b64),
    border: Rgba::rgb(0xc3d3ca),
    border_subtle: Rgba::rgb(0xd9e6de),
    accent: Rgba::rgb(0x2a7960),
    accent_hover: Rgba::rgb(0x21664f),
    accent_tint: Rgba::new(42, 121, 96, 31),
    accent_foreground: Rgba::rgb(0xffffff),
    info: Rgba::rgb(0x1d6fa8),
    positive: Rgba::rgb(0x3a7d1e),
    warning: Rgba::rgb(0x9a5b00),
    destructive: Rgba::rgb(0xb93a2e),
    destructive_foreground: Rgba::rgb(0xffffff),
    scrim: Rgba::new(26, 62, 49, 77),
    glass: Rgba::rgb(0xf4fbf7),
    deep: Rgba::rgb(0x1a3e31),
};

const NISENE_DARK: UiPalette = UiPalette {
    canvas: Rgba::rgb(0x141514),
    surface: Rgba::rgb(0x141514),
    surface_hover: Rgba::new(236, 240, 237, 18),
    surface_selected: Rgba::new(236, 240, 237, 31),
    chrome: Rgba::rgb(0x0e0f0e),
    elevated: Rgba::rgb(0x1e201f),
    input: Rgba::rgb(0x191b1a),
    sunken: Rgba::rgb(0x0a0b0a),
    text: Rgba::rgb(0xeceeec),
    text_secondary: Rgba::rgb(0xbec3bf),
    text_muted: Rgba::rgb(0x8f9591),
    border: Rgba::rgb(0x3b3f3c),
    border_subtle: Rgba::rgb(0x282b29),
    accent: Rgba::rgb(0x62c29a),
    accent_hover: Rgba::rgb(0x78cfaa),
    accent_tint: Rgba::new(98, 194, 154, 31),
    accent_foreground: Rgba::rgb(0x06140d),
    info: Rgba::rgb(0x6cb4e8),
    positive: Rgba::rgb(0x7cc65a),
    warning: Rgba::rgb(0xe5a84b),
    destructive: Rgba::rgb(0xf0766a),
    destructive_foreground: Rgba::rgb(0x1c0806),
    scrim: Rgba::new(0, 3, 2, 117),
    glass: Rgba::rgb(0x1f2220),
    deep: Rgba::rgb(0x000302),
};

const RIO_LIGHT: UiPalette = UiPalette {
    canvas: Rgba::rgb(0xf2f5f7),
    surface: Rgba::rgb(0xf2f5f7),
    surface_hover: Rgba::new(16, 36, 52, 15),
    surface_selected: Rgba::new(16, 36, 52, 26),
    chrome: Rgba::rgb(0xe5ebef),
    elevated: Rgba::rgb(0xfcfdfe),
    input: Rgba::rgb(0xffffff),
    sunken: Rgba::rgb(0xe7ecf0),
    text: Rgba::rgb(0x141d25),
    text_secondary: Rgba::rgb(0x3a4854),
    text_muted: Rgba::rgb(0x5a6975),
    border: Rgba::rgb(0xc5d0d8),
    border_subtle: Rgba::rgb(0xdae2e8),
    accent: Rgba::rgb(0x0e6191),
    accent_hover: Rgba::rgb(0x0a5179),
    accent_tint: Rgba::new(14, 97, 145, 31),
    accent_foreground: Rgba::rgb(0xffffff),
    info: Rgba::rgb(0x4a56c4),
    positive: Rgba::rgb(0x2f7d46),
    warning: Rgba::rgb(0x9a5b00),
    destructive: Rgba::rgb(0xb93a2e),
    destructive_foreground: Rgba::rgb(0xffffff),
    scrim: Rgba::new(12, 38, 58, 77),
    glass: Rgba::rgb(0xf2f8fb),
    deep: Rgba::rgb(0x0c263a),
};

const RIO_DARK: UiPalette = UiPalette {
    canvas: Rgba::rgb(0x0e1419),
    surface: Rgba::rgb(0x0e1419),
    surface_hover: Rgba::new(220, 236, 248, 18),
    surface_selected: Rgba::new(220, 236, 248, 31),
    chrome: Rgba::rgb(0x090e12),
    elevated: Rgba::rgb(0x172029),
    input: Rgba::rgb(0x131b22),
    sunken: Rgba::rgb(0x080c10),
    text: Rgba::rgb(0xe6edf3),
    text_secondary: Rgba::rgb(0xb5c2cd),
    text_muted: Rgba::rgb(0x8897a3),
    border: Rgba::rgb(0x33414c),
    border_subtle: Rgba::rgb(0x222d37),
    accent: Rgba::rgb(0x5fb6e3),
    accent_hover: Rgba::rgb(0x7ac5eb),
    accent_tint: Rgba::new(95, 182, 227, 31),
    accent_foreground: Rgba::rgb(0x04131c),
    info: Rgba::rgb(0x8fa8f0),
    positive: Rgba::rgb(0x6fc98a),
    warning: Rgba::rgb(0xe5a84b),
    destructive: Rgba::rgb(0xf0766a),
    destructive_foreground: Rgba::rgb(0x1c0806),
    scrim: Rgba::new(0, 4, 8, 117),
    glass: Rgba::rgb(0x17212a),
    deep: Rgba::rgb(0x000408),
};

impl Default for UiPalette {
    fn default() -> Self {
        Self::light()
    }
}
