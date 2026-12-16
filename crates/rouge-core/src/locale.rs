use crate::window::window_handle;
use chrono::NaiveTime;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TimeFormat {
    TwelveHour,
    #[default]
    TwentyFourHour,
}

#[derive(Clone)]
pub struct Locale {
    time: Rc<dyn Fn(NaiveTime) -> String>,
}

impl Locale {
    pub fn new(time: impl Fn(NaiveTime) -> String + 'static) -> Self {
        Self {
            time: Rc::new(time),
        }
    }

    pub fn format_time(&self, time: NaiveTime) -> String {
        (self.time)(time)
    }
}

impl From<TimeFormat> for Locale {
    fn from(format: TimeFormat) -> Self {
        let pattern = match format {
            TimeFormat::TwelveHour => "%-I:%M %p",
            TimeFormat::TwentyFourHour => "%H:%M",
        };
        Self::new(move |time| time.format(pattern).to_string())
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
