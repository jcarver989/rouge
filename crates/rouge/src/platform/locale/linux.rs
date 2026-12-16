use chrono::Timelike;
use icu_datetime::{
    DateTimeFormatter, DateTimeFormatterPreferences, fieldsets::T, input::Time,
    options::TimePrecision, preferences::HourCycle,
};
use icu_locale_core::Locale as IcuLocale;
use rouge_core::{Locale, TimeFormat};
use std::env::var;

pub(crate) fn system_locale() -> Locale {
    desktop_locale(None)
}

pub(in crate::platform) fn desktop_locale(time_format: Option<TimeFormat>) -> Locale {
    formatter(time_format).unwrap_or_else(|| time_format.unwrap_or_default().into())
}

fn formatter(time_format: Option<TimeFormat>) -> Option<Locale> {
    let name = ["LC_ALL", "LC_TIME", "LANG"]
        .into_iter()
        .filter_map(|key| var(key).ok())
        .find(|value| !value.is_empty())?;
    let tag = name.split(['.', '@']).next()?.replace('_', "-");
    let locale = tag.parse::<IcuLocale>().ok()?;
    let mut prefs = DateTimeFormatterPreferences::from(locale);
    if let Some(format) = time_format {
        prefs.hour_cycle = Some(match format {
            TimeFormat::TwelveHour => HourCycle::H12,
            TimeFormat::TwentyFourHour => HourCycle::H23,
        });
    }
    let fields = T::short().with_time_precision(TimePrecision::Minute);
    let formatter = DateTimeFormatter::try_new(prefs, fields).ok()?;
    Some(Locale::new(move |time| {
        let time =
            Time::try_new(time.hour() as u8, time.minute() as u8, 0, 0).expect("valid wall time");
        formatter.format(&time).to_string()
    }))
}
