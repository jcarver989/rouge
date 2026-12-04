use rouge::core::testing::TestUi;
use rouge::core::{Fill, Role, Styled, Theme, View, div, dynamic, presentation, text};
use rouge::reactive::signal;
use rouge::widgets::testing::component_test;
use rouge::widgets::{ButtonVariant, button};
use rouge_stories::{Controls, Stories};

pub(crate) const WINDOW: (f32, f32) = (1280.0, 832.0);

pub(crate) fn sample() -> Stories {
    Stories::new()
        .title("Sample")
        .story("Buttons/Counter", counter)
        .play("click count\nexpect text count \"Count 1\"")
        .story("Buttons/Plain", |_| button("Plain").test_id("plain"))
        .story("Layout/Presentation", presented)
        .story("Canvas", canvas)
}

pub(crate) fn open(stories: Stories) -> TestUi {
    let mut ui = component_test()
        .size(WINDOW.0, WINDOW.1)
        .build(move || stories.workbench());
    ui.run(1.0);
    ui
}

pub(crate) fn text_of(ui: &mut TestUi, id: &str) -> String {
    ui.run(1.0);
    ui.text_of(id).unwrap_or_default()
}

fn counter(controls: &mut Controls) -> impl View + use<> {
    let count = signal(0);
    let label = controls.text("label", "Count");
    let variants = [ButtonVariant::Primary, ButtonVariant::Secondary];
    let variant = controls.choice("variant", variants, ButtonVariant::Primary);
    let disabled = controls.bool("disabled", false);
    let pressed = controls.action("pressed");
    let counter = button(move || format!("{} {}", label.get(), count.get()))
        .disabled(disabled)
        .test_id("count")
        .on_click(move || {
            count.update(|count| *count += 1);
            pressed.call();
        });
    let chosen = dynamic(move || text(format!("{:?}", variant.get())).test_id("variant"));
    div()
        .flex()
        .col()
        .items_center()
        .child(counter)
        .child(chosen)
}

fn presented(_: &mut Controls) -> impl View + use<> {
    let presentation = presentation();
    text(move || {
        let now = presentation.get();
        format!("{:?} {:?}", now.input, now.width)
    })
    .test_id("presentation")
}

fn canvas(_: &mut Controls) -> impl View + use<> {
    let theme = Theme::current();
    text(move || format!("{:?}", theme.resolve(Fill::Role(Role::Canvas)))).test_id("canvas")
}
