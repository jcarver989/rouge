use crate::platform::android::java;
use chrono::Timelike;
use jni::objects::{JString, JValue};
use jni::{jni_sig, jni_str};
use rouge_core::Locale;

pub(crate) fn system_locale() -> Locale {
    let formatter = java(|env, activity| {
        let format = env
            .call_static_method(
                jni_str!("android/text/format/DateFormat"),
                jni_str!("getTimeFormat"),
                jni_sig!("(Landroid/content/Context;)Ljava/text/DateFormat;"),
                &[JValue::from(activity)],
            )?
            .l()?;
        let utc = env.new_string("UTC")?;
        let zone = env
            .call_static_method(
                jni_str!("java/util/TimeZone"),
                jni_str!("getTimeZone"),
                jni_sig!("(Ljava/lang/String;)Ljava/util/TimeZone;"),
                &[JValue::from(&utc)],
            )?
            .l()?;
        env.call_method(
            &format,
            jni_str!("setTimeZone"),
            jni_sig!("(Ljava/util/TimeZone;)V"),
            &[JValue::from(&zone)],
        )?
        .v()?;
        env.new_global_ref(format)
    });
    let Ok(formatter) = formatter else {
        return Locale::default();
    };
    Locale::new(move |time| {
        java(|env, _| {
            let millis = i64::from(time.num_seconds_from_midnight()) * 1000;
            let date = env.new_object(
                jni_str!("java/util/Date"),
                jni_sig!("(J)V"),
                &[JValue::Long(millis)],
            )?;
            let label = env
                .call_method(
                    formatter.as_obj(),
                    jni_str!("format"),
                    jni_sig!("(Ljava/util/Date;)Ljava/lang/String;"),
                    &[JValue::from(&date)],
                )?
                .l()?;
            env.cast_local::<JString>(label)?.try_to_string(env)
        })
        .unwrap_or_else(|_| Locale::default().format_time(time))
    })
}
