use crate::platform::android::bindings::{ClockStyle, Date, TimeZone};
use crate::platform::android::java;
use jiff::civil::Time;
use rouge_core::Locale;

pub(crate) fn system_locale() -> Locale {
    let formatter = java(|env, activity| {
        let format = ClockStyle::get_time_format(env, activity)?;
        let utc = env.new_string("UTC")?;
        let zone = TimeZone::get_time_zone(env, &utc)?;
        format.set_time_zone(env, &zone)?;
        env.new_global_ref(format)
    });
    let Ok(formatter) = formatter else {
        return Locale::default();
    };
    Locale::new(move |time| {
        java(|env, _| {
            let millis = time.duration_since(Time::MIN).as_secs() * 1000;
            let date = Date::new(env, millis)?;
            formatter.format(env, &date)?.try_to_string(env)
        })
        .unwrap_or_else(|_| Locale::default().format_time(time))
    })
}
