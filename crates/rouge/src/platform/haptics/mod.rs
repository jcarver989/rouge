cfg_select! {
    target_os = "android" => {
        mod android;
        pub(crate) use android::{impact, long_press, selection, threshold, toggle};
    }
    _ => {
        cfg_select! {
            target_os = "ios" => {
                mod ios;
                pub(crate) use ios::{impact, selection};
            }
            target_arch = "wasm32" => {
                mod web;
                pub(crate) use web::{impact, selection};
            }
            _ => {
                pub(crate) fn impact() {}
                pub(crate) fn selection() {}
            }
        }
        pub(crate) fn long_press() { impact(); }
        pub(crate) fn threshold() { selection(); }
        pub(crate) fn toggle(_checked: bool) { selection(); }
    }
}
