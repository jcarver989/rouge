use crate::window::window_handle;
use jiff::civil::Time;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TimeFormat {
    TwelveHour,
    #[default]
    TwentyFourHour,
}

#[derive(Clone)]
pub struct Locale {
    time: Rc<dyn Fn(Time) -> String>,
}

impl Locale {
    pub fn new(time: impl Fn(Time) -> String + 'static) -> Self {
        Self {
            time: Rc::new(time),
        }
    }

    pub fn format_time(&self, time: Time) -> String {
        (self.time)(time)
    }
}

impl From<TimeFormat> for Locale {
    fn from(format: TimeFormat) -> Self {
        let pattern = match format {
            TimeFormat::TwelveHour => "%-I:%M %p",
            TimeFormat::TwentyFourHour => "%H:%M",
        };
        Self::new(move |time| time.strftime(pattern).to_string())
    }
}

impl Default for Locale {
    fn default() -> Self {
        TimeFormat::default().into()
    }
}

pub fn locale() -> Locale {
    window_handle().locale.get()
}
