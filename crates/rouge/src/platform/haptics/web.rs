use js_sys::{Function, Reflect};
use wasm_bindgen::JsCast;
use web_sys::window;

pub(crate) fn impact() {
    pulse(12);
}

pub(crate) fn selection() {
    pulse(6);
}

fn pulse(milliseconds: u32) {
    let Some(window) = window() else { return };
    if window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches())
    {
        return;
    }
    let navigator = window.navigator();
    if let Ok(vibrate) =
        Reflect::get(&navigator, &"vibrate".into()).and_then(JsCast::dyn_into::<Function>)
    {
        let _ = vibrate.call1(&navigator, &milliseconds.into());
    }
}
