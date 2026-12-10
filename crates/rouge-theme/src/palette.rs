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
    accent_ink: AccentInk,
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

impl ButtonVariant {
    pub const ALL: [ButtonVariant; 4] = [
        ButtonVariant::Primary,
        ButtonVariant::Secondary,
        ButtonVariant::Destructive,
        ButtonVariant::Ghost,
    ];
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
    Ancestor,
    Disabled,
}

impl SelectionState {
    pub const ALL: [SelectionState; 5] = [
        SelectionState::None,
        SelectionState::Selected,
        SelectionState::Focused,
        SelectionState::Ancestor,
        SelectionState::Disabled,
    ];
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

impl NoticeTone {
    pub const ALL: [NoticeTone; 5] = [
        NoticeTone::Neutral,
        NoticeTone::Info,
        NoticeTone::Positive,
        NoticeTone::Warning,
        NoticeTone::Error,
    ];
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ModalSize {
    Compact,
    #[default]
    Medium,
    Wide,
}

impl ModalSize {
    pub const ALL: [ModalSize; 3] = [ModalSize::Compact, ModalSize::Medium, ModalSize::Wide];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticStyle<T = Rgba, U = T> {
    pub foreground: T,
    pub background: Option<U>,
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
            (ButtonVariant::Primary, _, _) | (ButtonVariant::Ghost, _, true) => {
                (self.accent_foreground, Some(self.accent))
            }
            (ButtonVariant::Destructive, InteractionState::Hovered, _) => {
                (self.destructive, Some(self.surface_hover))
            }
            (ButtonVariant::Destructive, _, _) => (self.destructive, None),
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
                foreground: self.accent_foreground,
                background: Some(self.accent),
                emphasized: false,
            },
            SelectionState::Focused => SemanticStyle {
                foreground: self.accent_foreground,
                background: Some(self.accent),
                emphasized: true,
            },
            SelectionState::Ancestor => SemanticStyle {
                foreground: self.accent_ink,
                background: Some(self.accent_tint),
                emphasized: false,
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
    canvas: Rgba::rgb(0xffffff),
    surface: Rgba::rgb(0xffffff),
    surface_hover: Rgba::new(26, 26, 26, 15),
    surface_selected: Rgba::new(26, 26, 26, 26),
    chrome: Rgba::rgb(0xf4f4f2),
    elevated: Rgba::rgb(0xffffff),
    input: Rgba::rgb(0xffffff),
    sunken: Rgba::rgb(0xececea),
    text: Rgba::rgb(0x1a1a1a),
    text_secondary: Rgba::rgb(0x454545),
    text_muted: Rgba::rgb(0x666666),
    border: Rgba::rgb(0xd2d2ce),
    border_subtle: Rgba::rgb(0xe6e6e3),
    accent: Rgba::rgb(0x1f6f4a),
    accent_hover: Rgba::rgb(0x185a3c),
    accent_tint: Rgba::new(31, 111, 74, 31),
    accent_foreground: Rgba::rgb(0xffffff),
    accent_ink: Rgba::rgb(0x1f6f4a),
    info: Rgba::rgb(0x1d6fa8),
    positive: Rgba::rgb(0x3a7d1e),
    warning: Rgba::rgb(0x9a5b00),
    destructive: Rgba::rgb(0xb93a2e),
    destructive_foreground: Rgba::rgb(0xffffff),
    scrim: Rgba::new(26, 62, 49, 77),
    glass: Rgba::rgb(0xf7f8f7),
    deep: Rgba::rgb(0x1a3e31),
};

const NISENE_DARK: UiPalette = UiPalette {
    canvas: Rgba::rgb(0x131313),
    surface: Rgba::rgb(0x131313),
    surface_hover: Rgba::new(237, 237, 237, 18),
    surface_selected: Rgba::new(237, 237, 237, 31),
    chrome: Rgba::rgb(0x0c0c0c),
    elevated: Rgba::rgb(0x1d1d1d),
    input: Rgba::rgb(0x181818),
    sunken: Rgba::rgb(0x090909),
    text: Rgba::rgb(0xededed),
    text_secondary: Rgba::rgb(0xbdbdbd),
    text_muted: Rgba::rgb(0x909090),
    border: Rgba::rgb(0x363636),
    border_subtle: Rgba::rgb(0x252525),
    accent: Rgba::rgb(0x297d53),
    accent_hover: Rgba::rgb(0x2b8558),
    accent_tint: Rgba::new(140, 201, 160, 31),
    accent_foreground: Rgba::rgb(0xffffff),
    accent_ink: Rgba::rgb(0x8cc9a0),
    info: Rgba::rgb(0x6cb4e8),
    positive: Rgba::rgb(0x7cc65a),
    warning: Rgba::rgb(0xe5a84b),
    destructive: Rgba::rgb(0xf0766a),
    destructive_foreground: Rgba::rgb(0x1c0806),
    scrim: Rgba::new(0, 3, 2, 117),
    glass: Rgba::rgb(0x1e1e1e),
    deep: Rgba::rgb(0x000302),
};

const RIO_LIGHT: UiPalette = UiPalette {
    canvas: Rgba::rgb(0xfafbfc),
    surface: Rgba::rgb(0xfafbfc),
    surface_hover: Rgba::new(16, 36, 52, 15),
    surface_selected: Rgba::new(16, 36, 52, 26),
    chrome: Rgba::rgb(0xecf0f3),
    elevated: Rgba::rgb(0xffffff),
    input: Rgba::rgb(0xffffff),
    sunken: Rgba::rgb(0xe6ebef),
    text: Rgba::rgb(0x141d25),
    text_secondary: Rgba::rgb(0x3a4854),
    text_muted: Rgba::rgb(0x5a6975),
    border: Rgba::rgb(0xc5d0d8),
    border_subtle: Rgba::rgb(0xdee5ea),
    accent: Rgba::rgb(0x0e6191),
    accent_hover: Rgba::rgb(0x0a5179),
    accent_tint: Rgba::new(14, 97, 145, 31),
    accent_foreground: Rgba::rgb(0xffffff),
    accent_ink: Rgba::rgb(0x0e6191),
    info: Rgba::rgb(0x4a56c4),
    positive: Rgba::rgb(0x2f7d46),
    warning: Rgba::rgb(0x9a5b00),
    destructive: Rgba::rgb(0xb93a2e),
    scrim: Rgba::new(12, 38, 58, 77),
    glass: Rgba::rgb(0xf5f9fb),
    deep: Rgba::rgb(0x0c263a),
    ..NISENE_LIGHT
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
    accent_ink: Rgba::rgb(0x5fb6e3),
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
