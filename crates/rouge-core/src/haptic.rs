use crate::{WindowCommand, input, window_handle};

pub fn impact() {
    play(WindowCommand::ImpactHaptic);
}

pub fn selection() {
    play(WindowCommand::SelectionHaptic);
}

pub fn threshold() {
    play(WindowCommand::ThresholdHaptic);
}

pub fn long_press() {
    play(WindowCommand::LongPressHaptic);
}

pub fn toggle(checked: bool) {
    play(WindowCommand::ToggleHaptic(checked));
}

fn play(command: WindowCommand) {
    if input().get_untracked().is_touch() {
        window_handle().send(command);
    }
}
