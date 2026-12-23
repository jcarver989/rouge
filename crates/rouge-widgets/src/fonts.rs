use crate::style::UiStyle;
use rouge_core::{Font, PropFrom};
use std::borrow::Cow;

pub const UI_FONT: &str = "Lato, Inter";
pub const CODE_FONT: &str = "Lilex, monospace, Inter";
pub const DISPLAY_FONT: &str = "Inter Display";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontRole {
    Ui,
    Code,
    Display,
}

impl FontRole {
    pub fn name(self) -> Cow<'static, str> {
        let fonts = UiStyle::current().fonts;
        match self {
            Self::Ui => fonts.ui,
            Self::Code => fonts.code,
            Self::Display => fonts.display,
        }
    }
}

impl PropFrom<FontRole> for Cow<'static, str> {
    fn prop_from(role: FontRole) -> Self {
        role.name()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonts {
    pub ui: Cow<'static, str>,
    pub code: Cow<'static, str>,
    pub display: Cow<'static, str>,
}

impl Default for Fonts {
    fn default() -> Self {
        Self {
            ui: UI_FONT.into(),
            code: CODE_FONT.into(),
            display: DISPLAY_FONT.into(),
        }
    }
}

const SYSTEM_UI: [&[u8]; 2] = [
    include_bytes!("../assets/fonts/lato/Lato-Regular.ttf"),
    include_bytes!("../assets/fonts/inter/Inter-Regular.ttf"),
];

const FACES: [&[u8]; 12] = [
    include_bytes!("../assets/fonts/lato/Lato-Medium.ttf"),
    include_bytes!("../assets/fonts/lato/Lato-SemiBold.ttf"),
    include_bytes!("../assets/fonts/lato/Lato-Bold.ttf"),
    include_bytes!("../assets/fonts/lato/Lato-Italic.ttf"),
    include_bytes!("../assets/fonts/lato/Lato-MediumItalic.ttf"),
    include_bytes!("../assets/fonts/lato/Lato-SemiBoldItalic.ttf"),
    include_bytes!("../assets/fonts/lato/Lato-BoldItalic.ttf"),
    include_bytes!("../assets/fonts/lilex/Lilex-Regular.ttf"),
    include_bytes!("../assets/fonts/lilex/Lilex-Bold.ttf"),
    include_bytes!("../assets/fonts/lilex/Lilex-Italic.ttf"),
    include_bytes!("../assets/fonts/lilex/Lilex-BoldItalic.ttf"),
    include_bytes!("../assets/fonts/inter/InterDisplay-SemiBold.ttf"),
];

#[cfg(feature = "emoji-font")]
const EMOJI: &[u8] = include_bytes!("../assets/fonts/twemoji/Twemoji-COLRv0.ttf");

pub fn bundled_fonts() -> impl Iterator<Item = Font> {
    SYSTEM_UI
        .into_iter()
        .map(|face| Font::new(face).system_ui())
        .chain(FACES.map(Font::new))
}

#[cfg(feature = "emoji-font")]
pub fn emoji_font() -> Font {
    Font::new(EMOJI).emoji()
}

pub fn standalone_fonts() -> impl Iterator<Item = Font> {
    #[cfg(feature = "emoji-font")]
    let emoji = Some(emoji_font());
    #[cfg(not(feature = "emoji-font"))]
    let emoji = None;
    bundled_fonts().chain(emoji)
}
