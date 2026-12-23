use crate::platform::android::java;
use jni::strings::JNIStr;
use jni::{jni_sig, jni_str};

pub(crate) fn impact() {
    play(jni_str!("impactHaptic"));
}

pub(crate) fn selection() {
    play(jni_str!("selectionHaptic"));
}

pub(crate) fn threshold() {
    play(jni_str!("thresholdHaptic"));
}

pub(crate) fn long_press() {
    play(jni_str!("longPressHaptic"));
}

fn play(method: &'static JNIStr) {
    let _ = java(|env, activity| env.call_method(activity, method, jni_sig!("()V"), &[])?.v());
}

pub(crate) fn toggle(checked: bool) {
    let _ = java(|env, activity| {
        env.call_method(
            activity,
            jni_str!("toggleHaptic"),
            jni_sig!("(Z)V"),
            &[checked.into()],
        )?
        .v()
    });
}
