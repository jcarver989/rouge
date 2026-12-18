use jiff::civil::Time;
use objc2_foundation::{NSDate, NSDateFormatter, NSDateFormatterStyle, NSTimeZone};
use rouge_core::Locale;

pub(crate) fn system_locale() -> Locale {
    let formatter = NSDateFormatter::new();
    formatter.setTimeStyle(NSDateFormatterStyle::ShortStyle);
    formatter.setTimeZone(Some(&NSTimeZone::timeZoneForSecondsFromGMT(0)));
    Locale::new(move |time| {
        let date =
            NSDate::dateWithTimeIntervalSince1970(time.duration_since(Time::MIN).as_secs_f64());
        formatter.stringFromDate(&date).to_string()
    })
}
