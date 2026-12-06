use crate::fixtures::Length;
use rouge::core::{Styled, View, dynamic};
use rouge::widgets::{ControlSize, IconName, chip};
use rouge_stories::{Controls, Stories};

const SIZES: [ControlSize; 2] = [ControlSize::Small, ControlSize::Medium];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Collections/Chip", playground)
        .states(["label", "size", "selected", "disabled"])
}

fn playground(controls: Controls) -> impl View {
    let label = controls.choice("label", Length::ALL, Length::Short);
    let icon = controls.bool("icon", true);
    let glyph = controls.bool("glyph", false);
    let count = controls.number("count", 12.0, 0.0..=99.0);
    let size = controls.choice("size", SIZES, ControlSize::Medium);
    let selected = controls.bool("selected", false);
    let disabled = controls.bool("disabled", false);
    let click = controls.action("click");
    dynamic(move || {
        let chip = chip(label.get().of("Unread"))
            .control_size(size.get())
            .count(move || count.get() as usize)
            .selected(selected)
            .disabled(disabled)
            .on_click(move || {
                selected.update(|on| *on = !*on);
                click.call();
            })
            .test_id("chip");
        let chip = if icon.get() {
            chip.icon(IconName::Circle)
        } else {
            chip
        };
        if glyph.get() {
            chip.glyph("🌿")
        } else {
            chip
        }
    })
}
