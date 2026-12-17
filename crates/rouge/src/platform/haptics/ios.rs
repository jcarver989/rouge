use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::{
    UIImpactFeedbackGenerator, UIImpactFeedbackStyle, UISelectionFeedbackGenerator,
};

#[allow(deprecated)]
pub(crate) fn impact() {
    if let Some(main) = MainThreadMarker::new() {
        UIImpactFeedbackGenerator::initWithStyle(
            UIImpactFeedbackGenerator::alloc(main),
            UIImpactFeedbackStyle::Light,
        )
        .impactOccurred();
    }
}

pub(crate) fn selection() {
    if let Some(main) = MainThreadMarker::new() {
        UISelectionFeedbackGenerator::new(main).selectionChanged();
    }
}
