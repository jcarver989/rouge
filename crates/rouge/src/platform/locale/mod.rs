use rouge_core::Ui;

cfg_select! {
    target_arch = "wasm32" => {
        mod web;
        const REFRESH_ON_FOCUS: bool = true;
        pub(crate) use web::system_locale;
    }
    any(target_os = "macos", target_os = "ios") => {
        mod apple;
        const REFRESH_ON_FOCUS: bool = true;
        pub(crate) use apple::system_locale;
    }
    target_os = "android" => {
        mod android;
        const REFRESH_ON_FOCUS: bool = true;
        pub(crate) use android::system_locale;
    }
    target_os = "linux" => {
        mod linux;
        const REFRESH_ON_FOCUS: bool = false;
        pub(crate) use linux::system_locale;
        pub(super) use linux::desktop_locale;
    }
    _ => {
        use rouge_core::Locale;
        const REFRESH_ON_FOCUS: bool = false;
        pub(crate) fn system_locale() -> Locale {
            Locale::default()
        }
    }
}

pub(crate) fn refresh_on_focus(ui: &mut Ui) {
    if REFRESH_ON_FOCUS {
        ui.set_locale(system_locale());
    }
}
