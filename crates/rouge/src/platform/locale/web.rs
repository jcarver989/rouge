use jiff::civil::Time;
use js_sys::{
    Array,
    Intl::{DateTimeFormat, DateTimeFormatOptions, DateTimeStyle},
};
use rouge_core::Locale;
use wasm_bindgen::JsValue;

pub(crate) fn system_locale() -> Locale {
    let options = DateTimeFormatOptions::new();
    options.set_time_style(DateTimeStyle::Short);
    options.set_time_zone("UTC");
    let format = DateTimeFormat::new(&Array::new(), &options).format();
    Locale::new(move |time| {
        let millis = time.duration_since(Time::MIN).as_millis_f64();
        format
            .call1(&JsValue::UNDEFINED, &millis.into())
            .ok()
            .and_then(|value| value.as_string())
            .unwrap_or_else(|| Locale::default().format_time(time))
    })
}
