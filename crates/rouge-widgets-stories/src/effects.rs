use crate::support::page;
use rouge::core::{Role, Styled, View, div, dynamic, pct, text, view};
use rouge::markdown::RichText;
use rouge::widgets::tokens::{CARD_WIDTH, MotionScale, Radius, Space};
use rouge::widgets::{
    ButtonVariant, ComposerDraft, ComposerMessage, UiStyles, button, composer, skeleton,
};
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Foundations/Effects/Bundled", bundled)
}

fn bundled(controls: Controls) -> impl View {
    let reduced = controls.bool("reduced motion", false);
    let press = controls.action("press");
    let send = controls.action("send");
    let effects = dynamic(move || {
        if reduced.get() {
            MotionScale::None.provide();
        }
        let ripple = button("Press me")
            .variant(ButtonVariant::Primary)
            .ripple()
            .test_id("ripple")
            .on_click(press);
        let shimmer = view! {
            <div flex col gap=Space::X2 w=CARD_WIDTH max_w={pct(100.0)} test_id="skeleton">
                <skeleton w=Space::X24/>
                <skeleton/>
                <skeleton w={CARD_WIDTH * 0.6}/>
            </div>
        };
        let draft = ComposerDraft::from_markdown(RichText::new(), "Ship it")
            .unwrap_or_else(|_| ComposerDraft::new(RichText::new()));
        let sheen = composer(draft)
            .placeholder("Message")
            .on_send(move |_: ComposerMessage| send.call())
            .test_id("sheen")
            .w(CARD_WIDTH);
        view! {
            <div flex col gap=Space::X6>
                {effect("Ripple", "Ink that spreads from the press, on a button with ripple()", ripple)}
                {effect("Shimmer", "The glint that sweeps across a skeleton", shimmer)}
                {effect("Sheen", "The light on the composer's send button", sheen)}
            </div>
        }
    });
    page(view! {
        <div flex col gap=Space::X6>
            <text small secondary>
                "bundled_effects() adds these three shaders to the warmup, so the first frame that draws one does not stall. With reduced motion the ripple and the shimmer are off."
            </text>
            {effects}
        </div>
    })
}

fn effect(name: &'static str, detail: &'static str, demo: impl View) -> impl View {
    view! {
        <div flex col gap=Space::X3>
            <div flex col>
                <text title primary>{name}</text>
                <text small muted>{detail}</text>
            </div>
            <div flex items_center p=Space::X4 rounded=Radius::Floating bg=Role::Surface border=1.0
                 border_color=Role::BorderSubtle>
                {demo}
            </div>
        </div>
    }
}
