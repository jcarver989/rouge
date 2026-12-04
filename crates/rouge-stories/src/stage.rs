use crate::controls::{Control, Controls, Store};
use crate::stories::{Stories, Story, Wrap};
use rouge::core::{
    AnyView, Appearance, BuildCx, Div, InputKind, Palette, Presentation, Role, Styled, Theme, View,
    appearance, div, dynamic, presentation,
};
use rouge::reactive::{ReadSignal, Signal, effect, memo, run_once, signal, untrack};
use rouge::widgets::muted_text;

pub(crate) const STAGE: &str = "stage";

pub struct Solo {
    story: Story,
    wrap: Option<Wrap>,
    palettes: (Palette, Palette),
    dark: Option<bool>,
    touch: bool,
}

impl Solo {
    pub(crate) fn new(story: Story, stories: &Stories) -> Solo {
        Solo {
            story,
            wrap: stories.wrap.clone(),
            palettes: stories.palettes,
            dark: stories.settings.dark,
            touch: stories.settings.touch,
        }
    }

    pub fn dark(mut self, dark: bool) -> Self {
        self.dark = Some(dark);
        self
    }
}

impl View for Solo {
    fn build(self, cx: &mut BuildCx<'_>) {
        let system = appearance().get_untracked() == Appearance::Dark;
        let (light, dark) = self.palettes;
        Theme::current().set(if self.dark.unwrap_or(system) {
            dark
        } else {
            light
        });
        let story = self.story;
        let mounted = mount(
            move || Some(story.clone()),
            Store::new(),
            self.wrap,
            self.touch.then(touched),
            signal(Vec::new()),
        );
        centered()
            .size_full()
            .test_id(STAGE)
            .child(mounted)
            .build(cx);
    }
}

fn touched() -> ReadSignal<Presentation> {
    let window = presentation();
    let touched = |width| Presentation {
        input: InputKind::Touch,
        width,
    };
    let presented = signal(touched(window.get_untracked().width));
    effect(move || {
        presented.set_if_changed(touched(window.get().width));
    });
    presented.read_only()
}

pub(crate) fn centered() -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .bg(Role::Canvas)
}

pub(crate) fn mount(
    story: impl Fn() -> Option<Story> + 'static,
    values: Store,
    wrap: Option<Wrap>,
    presented: Option<ReadSignal<Presentation>>,
    shown: Signal<Vec<Control>>,
) -> impl View {
    let input = presented.map(|presented| memo(move || presented.get().input));
    dynamic(move || -> AnyView {
        let Some(story) = story() else {
            shown.set(Vec::new());
            return muted_text("Add a story with Stories::story.".into()).into_any();
        };
        if let (Some(presented), Some(input)) = (presented, input) {
            input.get();
            Presentation::provide(presented);
        }
        let mut controls = Controls::new(&story.slug, values.clone());
        let view = untrack(|| run_once(|| (story.build)(&mut controls)));
        shown.set(controls.finish());
        match &wrap {
            Some(wrap) => wrap(view),
            None => view,
        }
    })
}
