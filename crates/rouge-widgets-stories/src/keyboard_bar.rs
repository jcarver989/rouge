use rouge::core::{Styled, View, div, dynamic, text, view};
use rouge::reactive::{Signal, signal};
use rouge::widgets::tokens::Space;
use rouge::widgets::{IconName, UiStyles, icon_button, keyboard_bar, muted_text, text_input};
use rouge_stories::{Controls, Stories};

const FIELDS: [&str; 3] = ["Name", "Email", "Note"];
const FORM_WIDTH: f32 = 280.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Overlays/Keyboard bar", playground)
}

fn form(at: Signal<Option<usize>>) -> impl View {
    let fields = FIELDS.iter().enumerate().map(|(index, label)| {
        view! {
            <text_input value={signal(String::new())} placeholder={*label} access_label={*label}
                 test_id={format!("field-{index}")}/>
        }
    });
    let step = move || match at.get() {
        Some(index) => format!("{}, {} of {}", FIELDS[index], index + 1, FIELDS.len()),
        None => "Done".to_owned(),
    };
    view! {
        <div flex col gap=Space::X3 w=FORM_WIDTH>
            {..fields}
            <text small secondary test_id="step">{step}</text>
            <muted_text>"The bar rides on the on-screen keyboard and steps between fields."</muted_text>
        </div>
    }
}

fn playground(controls: Controls) -> impl View {
    let stepping = controls.bool("previous and next", true);
    let done_label = controls.text("done label", "Done");
    let trailing = controls.bool("trailing", true);
    let done = controls.action("done");
    let at = signal(Some(0_usize));
    let last = FIELDS.len() - 1;
    let bar = dynamic(move || {
        let bar = keyboard_bar()
            .done_label(done_label.get())
            .test_id("keys")
            .on_done(move || {
                at.set(None);
                done.call();
            });
        let bar = if stepping.get() {
            bar.on_previous(move || at.update(|at| *at = Some(at.unwrap_or(0).saturating_sub(1))))
                .on_next(move || at.update(|at| *at = Some((at.unwrap_or(0) + 1).min(last))))
        } else {
            bar
        };
        if trailing.get() {
            bar.trailing(|| icon_button(IconName::Paperclip, "Attach a file".to_owned()))
        } else {
            bar
        }
    });
    div().child(form(at)).child(bar)
}
