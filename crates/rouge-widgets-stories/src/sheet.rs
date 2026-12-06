use rouge::core::{Styled, View, div, dynamic, text, view};
use rouge::reactive::{Signal, signal};
use rouge::widgets::tokens::Space;
use rouge::widgets::{
    ButtonVariant, Detent, IconName, Slotted, UiStyles, button, list_row, muted_text, sheet,
};
use rouge_stories::{Controls, Stories};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Detents {
    Content,
    Medium,
    Large,
    MediumAndLarge,
}

impl Detents {
    fn list(self) -> Vec<Detent> {
        match self {
            Detents::Content => vec![Detent::Content],
            Detents::Medium => vec![Detent::Medium],
            Detents::Large => vec![Detent::Large],
            Detents::MediumAndLarge => vec![Detent::Medium, Detent::Large],
        }
    }
}

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Overlays/Sheet", playground)
}

fn timer_options(picked: Signal<String>, open: Signal<bool>) -> impl View {
    let option = |label: &'static str, id: &'static str| {
        view! {
            <list_row test_id=id on_click={move || {
                picked.set(label.to_owned());
                open.set(false);
            }}>
                <text body primary flex_1>{label}</text>
            </list_row>
        }
    };
    view! {
        <div flex col>
            {option("15 minutes", "fifteen")}
            {option("30 minutes", "thirty")}
            {option("End of track", "track")}
        </div>
    }
}

fn body(picked: Signal<String>, open: Signal<bool>) -> impl View {
    view! {
        <div flex col gap=Space::X4 px=Space::X4 pb=Space::X4>
            <div flex col gap=Space::X1>
                <text heading primary>"Sleep timer"</text>
                <muted_text>"Playback stops and fades out when the timer ends."</muted_text>
            </div>
            {timer_options(picked, open)}
            <button label="Done" test_id="done" variant=ButtonVariant::Primary
                 on_click={move || open.set(false)}/>
        </div>
    }
}

fn trigger(open: Signal<bool>) -> impl View {
    button("Sleep timer")
        .icon(IconName::Timer)
        .variant(ButtonVariant::Secondary)
        .test_id("open")
        .on_click(move || open.set(true))
}

fn playground(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let detents = controls.choice(
        "detents",
        [
            Detents::Content,
            Detents::Medium,
            Detents::Large,
            Detents::MediumAndLarge,
        ],
        Detents::Content,
    );
    let picked = signal(String::from("Nothing picked"));
    let sheet = dynamic(move || {
        sheet(open, move || body(picked, open))
            .detents(detents.get().list())
            .test_id("sheet")
    });
    div().child(trigger(open)).child(sheet)
}
