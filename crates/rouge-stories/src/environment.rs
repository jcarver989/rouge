use rouge::core::{InputKind, Size};
use rouge::reactive::{Signal, signal};
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::str::FromStr;

const HEADLESS: Size = Size::new(800.0, 600.0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Frame {
    #[default]
    Fit,
    Phone,
    Tablet,
    Desktop,
    Sized(f32, f32),
}

impl Frame {
    pub const PRESETS: [Frame; 4] = [Frame::Fit, Frame::Phone, Frame::Tablet, Frame::Desktop];

    pub fn size(self) -> Option<Size> {
        match self {
            Frame::Fit => None,
            Frame::Phone => Some(Size::new(390.0, 844.0)),
            Frame::Tablet => Some(Size::new(820.0, 1180.0)),
            Frame::Desktop => Some(Size::new(1280.0, 800.0)),
            Frame::Sized(width, height) => Some(Size::new(width, height)),
        }
    }

    pub(crate) fn window(self) -> Size {
        self.size().unwrap_or(HEADLESS)
    }
}

impl Display for Frame {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Frame::Fit => write!(f, "Fit"),
            Frame::Phone => write!(f, "Phone"),
            Frame::Tablet => write!(f, "Tablet"),
            Frame::Desktop => write!(f, "Desktop"),
            Frame::Sized(width, height) => write!(f, "{width}x{height}"),
        }
    }
}

impl FromStr for Frame {
    type Err = String;

    fn from_str(text: &str) -> Result<Frame, String> {
        let preset = Frame::PRESETS
            .into_iter()
            .find(|preset| preset.to_string().eq_ignore_ascii_case(text));
        if let Some(preset) = preset {
            return Ok(preset);
        }
        let sized = text.split_once(['x', 'X']).and_then(|(width, height)| {
            let (width, height) = (width.parse::<f32>().ok()?, height.parse::<f32>().ok()?);
            (width > 0.0 && height > 0.0).then_some(Frame::Sized(width, height))
        });
        sized.ok_or_else(|| {
            format!(
                "{text:?} is not a frame; use fit, phone, tablet, desktop or a size like 390x844"
            )
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Settings {
    pub(crate) frame: Frame,
    pub(crate) touch: bool,
    pub(crate) dark: Option<bool>,
}

impl Settings {
    pub(crate) fn input(self) -> InputKind {
        if self.touch {
            InputKind::Touch
        } else {
            InputKind::Pointer
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Environment {
    pub(crate) frame: Signal<Frame>,
    pub(crate) touch: Signal<bool>,
    pub(crate) dark: Signal<bool>,
}

impl Environment {
    pub(crate) fn new(settings: Settings, dark: bool) -> Environment {
        Environment {
            frame: signal(settings.frame),
            touch: signal(settings.touch),
            dark: signal(settings.dark.unwrap_or(dark)),
        }
    }
}
