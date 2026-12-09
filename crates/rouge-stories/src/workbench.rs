use crate::controls::{Control, Store, segments};
use crate::frame::Frame;
use crate::states::grid;
use crate::stories::{NamedTheme, Stories, Story, Wrap, slug};
use rouge::core::{
    AnyView, Appearance, BuildCx, Div, Ground, Ink, InputKind, Size, Styled, Theme, View,
    appearance, div, dynamic, input, is_compact, pct, px, route, scroll, text, view, window_handle,
};
use rouge::persist::{persisted, provide_storage};
use rouge::reactive::{ReadSignal, Signal, batch, effect, memo, run_once, signal, untrack};
use rouge::widgets::tokens::{BAR_HEIGHT, Space};
use rouge::widgets::{
    ButtonVariant, CODE_FONT, IconName, InterfaceSize, Pane, SelectionState, Side, UiStyles,
    button, fuzzy_filter, muted_text, pane, pane_nav, panel_toggle, popover, resizable_panel,
    scroll_view, search_field, select, split_view, tabs, tree_row,
};
use std::collections::HashMap;
use std::rc::Rc;

const SIDEBAR: f32 = 264.0;
const SIDEBAR_MIN: f32 = 160.0;
const SIDEBAR_MAX: f32 = 640.0;
const PANEL: f32 = 240.0;
const PANEL_MIN: f32 = 96.0;
const PANEL_MAX: f32 = 960.0;
const LABEL: f32 = 160.0;
const TOOLBAR_WIDE: f32 = 760.0;
const INTERFACE_SIZES: [f32; 5] = [14.0, 16.0, 18.0, 20.0, 24.0];

pub struct Workbench {
    stories: Stories,
    chrome: bool,
    store: Option<Store>,
}

impl Workbench {
    pub(crate) fn new(stories: Stories, chrome: bool) -> Workbench {
        Workbench {
            stories,
            chrome,
            store: None,
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn with_store(stories: Stories, store: Store) -> Workbench {
        Workbench {
            stories,
            chrome: false,
            store: Some(store),
        }
    }
}

#[derive(Clone, Copy)]
struct Environment {
    frame: Signal<Frame>,
    touch: Signal<bool>,
    dark: Signal<bool>,
    theme: Signal<String>,
    size: Signal<f32>,
    states: Signal<bool>,
    follows_window: bool,
}

#[derive(Clone, Copy)]
struct Layout {
    sidebar: Signal<bool>,
    sidebar_width: Signal<f32>,
    panel: Signal<bool>,
    panel_height: Signal<f32>,
}

impl Layout {
    fn persisted() -> Layout {
        Layout {
            sidebar: persisted("sidebar", signal(true)),
            sidebar_width: persisted("sidebar-width", signal(SIDEBAR)),
            panel: persisted("panel", signal(true)),
            panel_height: persisted("panel-height", signal(PANEL)),
        }
    }
}

impl View for Workbench {
    fn build(self, cx: &mut BuildCx<'_>) {
        let (stories, chrome) = (self.stories, self.chrome);
        let system = appearance().get_untracked() == Appearance::Dark;
        let environment = Environment {
            frame: signal(if chrome { stories.frame } else { Frame::Fit }),
            touch: signal(stories.touch || (chrome && input().get_untracked().is_touch())),
            dark: signal(stories.dark.unwrap_or(system)),
            theme: signal(stories.chosen_theme()),
            size: signal(stories.chosen_size()),
            states: signal(stories.show_states),
            follows_window: !chrome,
        };
        if let Some(storage) = stories.storage.clone().filter(|_| chrome) {
            provide_storage(storage);
        }
        if chrome && stories.frame == Frame::Fit {
            persisted("frame", environment.frame);
        }
        if chrome && !stories.touch {
            persisted("touch", environment.touch);
        }
        if chrome && stories.dark.is_none() {
            persisted("dark", environment.dark);
        }
        if chrome && stories.theme.is_none() {
            persisted("theme", environment.theme);
        }
        if chrome && stories.interface_size.is_none() {
            persisted("interface-size", environment.size);
        }
        if chrome && !stories.show_states {
            persisted("states", environment.states);
        }
        let themes: Rc<[NamedTheme]> = stories.palettes().into();
        apply_theme(environment, themes.clone());
        let interface = InterfaceSize::install(environment.size.get_untracked());
        effect(move || interface.set(environment.size.get()));
        let list: Rc<[Story]> = stories.list.into();
        let selected = if chrome {
            selection(&list)
        } else {
            signal(String::new())
        };
        let current = {
            let list = list.clone();
            move || {
                let found = selected.with(|slug| list.iter().find(|story| story.slug == *slug));
                found.or(list.first()).cloned()
            }
        };
        let title = {
            let current = current.clone();
            move || current().map_or_default(|story| story.name)
        };
        let has_states = {
            let current = current.clone();
            move || current().is_some_and(|story| !story.states.is_empty())
        };
        let overrides: Rc<[(String, String)]> = stories.values.clone().into();
        let store = self.store.unwrap_or_else(|| Store::new(stories.values));
        let wrap = stories.wrap;
        let states = environment.states;
        let stage = stage(environment, move |presented| {
            let (shown, overrides) = (current.clone(), overrides.clone());
            mount(shown, store, overrides, states, wrap.clone(), presented)
        });
        if !chrome {
            return stage.size_full().build(cx);
        }
        let layout = Layout::persisted();
        let main = move || {
            view! {
                <div size_full flex col>
                    {toolbar(title, has_states, environment, themes, layout)}
                    {stage}
                    {panel(store, layout)}
                </div>
            }
        };
        view! {
            <split_view children=main leading={sidebar(stories.title, list, selected, layout)}
                        bg=Ground::Canvas test_id="wb-workbench"/>
        }
        .build(cx);
    }
}

fn apply_theme(environment: Environment, themes: Rc<[NamedTheme]>) {
    let theme = Theme::current();
    effect(move || {
        let wanted = slug(&environment.theme.get());
        let found = themes.iter().find(|theme| slug(&theme.name) == wanted);
        let chosen = found.unwrap_or(&themes[0]);
        theme.set(if environment.dark.get() {
            chosen.dark
        } else {
            chosen.light
        });
    });
}

fn selection(list: &[Story]) -> Signal<String> {
    let (route, window) = (route(), window_handle());
    let linked = |path: String| path.trim_start_matches('/').to_owned();
    let first = list.first().map_or_default(|story| story.slug.clone());
    let known: Rc<[String]> = list.iter().map(|story| story.slug.clone()).collect();
    let story = move |path: String| known.contains(&path).then_some(path);
    let start = story(linked(route.get_untracked()));
    let selected = match start {
        Some(start) => signal(start),
        None => persisted("story", signal(first)),
    };
    effect(move || {
        if let Some(path) = story(linked(route.get())) {
            selected.set_if_changed(path);
        }
    });
    effect(move || window.navigate(format!("/{}", selected.get())));
    selected
}

fn presented(environment: Environment) -> ReadSignal<InputKind> {
    let (window, follows) = (input(), environment.follows_window);
    memo(move || {
        if environment.touch.get() || (follows && window.get().is_touch()) {
            InputKind::Touch
        } else {
            InputKind::Pointer
        }
    })
}

fn mount(
    story: impl Fn() -> Option<Story> + 'static,
    values: Store,
    overrides: Rc<[(String, String)]>,
    states: Signal<bool>,
    wrap: Option<Wrap>,
    input: ReadSignal<InputKind>,
) -> impl View {
    dynamic(move || -> AnyView {
        let Some(story) = story() else {
            values.shown.set(Vec::new());
            return muted_text("Add a story with Stories::story.".into()).into_any();
        };
        input.get();
        InputKind::provide(input);
        let view = if states.get() && !story.states.is_empty() {
            values.shown.set(Vec::new());
            batch(|| grid(&story, &overrides, values.events))
        } else {
            batch(|| {
                let controls = values.controls(&story.slug);
                untrack(|| run_once(|| (story.build)(controls)))
            })
        };
        match &wrap {
            Some(wrap) => wrap(view),
            None => view,
        }
    })
}

fn stage<T: View>(
    environment: Environment,
    mounted: impl Fn(ReadSignal<InputKind>) -> T + 'static,
) -> Div {
    let (frame, presented) = (environment.frame, presented(environment));
    let fit = memo(move || frame.get().size().is_none());
    let side = move |side: fn(Size) -> f32| move || px(frame.get().size().map_or(0.0, side));
    let area = dynamic(move || -> AnyView {
        let stage = view! {
            <div flex items_center justify_center bg=Ground::Canvas test_id="wb-stage" frame overflow_hidden>
                {mounted(presented)}
            </div>
        };
        if fit.get() {
            return stage.size_full().into_any();
        }
        let framed = view! {
            <scroll_view size_full>
                <scroll>
                    <div flex justify_center min_w=pct(100.0) p=Space::X6>
                        {stage.flex_none().w(side(|size| size.width)).h(side(|size| size.height))
                            .border(1.0).border_color(Ink::Border)}
                    </div>
                </scroll>
            </scroll_view>
        };
        framed.into_any()
    });
    view! { <div flex_1 min_h=0.0 min_w=0.0 bg=Ground::Chrome>{area}</div> }
}

fn sidebar(title: String, list: Rc<[Story]>, selected: Signal<String>, layout: Layout) -> Pane {
    let (query, closed, presented) = (
        signal(String::new()),
        signal(Vec::<String>::new()),
        signal(false),
    );
    let pick = move |slug: String| {
        selected.set(slug);
        presented.set(false);
    };
    let rows = dynamic(move || {
        let (wanted, shut) = (query.get(), closed.get());
        let mut found = Vec::new();
        fuzzy_filter(&wanted, list.iter().map(|story| &story.name), &mut found);
        found.sort_unstable();
        let groups = |index: usize| {
            let name = &list[index].name;
            name.match_indices('/').map(move |(end, _)| &name[..end])
        };
        let mut first = HashMap::new();
        let mut placed: Vec<Vec<usize>> = found
            .into_iter()
            .map(|index| {
                let firsts = groups(index).map(|group| *first.entry(group).or_insert(index));
                firsts.chain([index]).collect()
            })
            .collect();
        placed.sort_unstable();
        let mut rows: Vec<AnyView> = Vec::new();
        for place in placed {
            let (index, mut open) = (place[place.len() - 1], true);
            for (depth, group) in groups(index).enumerate() {
                let folded = wanted.is_empty() && shut.iter().any(|name| name == group);
                if open && place[depth] == index {
                    let label = group.rsplit('/').next().unwrap_or(group);
                    rows.push(heading(label.into(), group.into(), depth, !folded, closed));
                }
                open &= !folded;
            }
            if open {
                rows.push(row(&list[index], place.len() - 1, selected, pick));
            }
        }
        if rows.is_empty() {
            let none = muted_text("No story matches.".into()).p(Space::X3);
            rows.push(none.into_any());
        }
        view! { <div flex col>{..rows}</div> }
    });
    let content = move || {
        view! {
            <div size_full flex col bg=Ground::Chrome>
                <div flex col gap=Space::X3 p=Space::X3>
                    <div flex items_center justify_between gap=Space::X2 min_w=0.0>
                        <text title primary truncate>{title}</text>
                        {pane_nav(Some("wb-hide-sidebar".into()))}
                    </div>
                    <search_field value=query placeholder="Find a story" test_id="wb-search"/>
                </div>
                <scroll_view flex_1 min_h=0.0><scroll>{rows}</scroll></scroll_view>
            </div>
        }
    };
    view! {
        <pane width=layout.sidebar_width children=content min_size=SIDEBAR_MIN max_size=SIDEBAR_MAX
              open=layout.sidebar presented=presented home test_id="wb-sidebar"/>
    }
}

fn heading(
    label: String,
    group: String,
    depth: usize,
    open: bool,
    closed: Signal<Vec<String>>,
) -> AnyView {
    let id = format!("wb-group-{}", slug(&group));
    let toggle = move || {
        closed.update(
            |closed| match closed.iter().position(|name| *name == group) {
                Some(at) => drop(closed.remove(at)),
                None => closed.push(group.clone()),
            },
        );
    };
    let row = view! {
        <tree_row label=label depth=depth expanded=open test_id=id on_click={toggle.clone()}
                  on_toggle=toggle/>
    };
    row.into_any()
}

fn row(
    story: &Story,
    depth: usize,
    selected: Signal<String>,
    pick: impl Fn(String) + Copy + 'static,
) -> AnyView {
    let (slug, picked, id) = (
        story.slug.clone(),
        story.slug.clone(),
        format!("wb-story-{}", story.slug),
    );
    let selection = move || {
        if selected.with(|now| *now == slug) {
            SelectionState::Selected
        } else {
            SelectionState::None
        }
    };
    let row = view! {
        <tree_row label={story.path().1} depth=depth test_id=id selection=selection
                  on_click={move || pick(picked.clone())}/>
    };
    row.into_any()
}

fn toolbar(
    title: impl Fn() -> String + 'static,
    has_states: impl Fn() -> bool + 'static,
    environment: Environment,
    themes: Rc<[NamedTheme]>,
    layout: Layout,
) -> Div {
    let display = dynamic(move || -> AnyView {
        if is_compact().get() {
            display_menu(environment, themes.clone()).into_any()
        } else {
            let settings = display_settings(environment, &themes);
            view! { <div flex items_center gap=Space::X3>{..settings}</div> }.into_any()
        }
    });
    let views = [
        (false, "Playground".to_owned()),
        (true, "States".to_owned()),
    ];
    let switch = dynamic(move || -> AnyView {
        if has_states() {
            segments("wb-view", environment.states, views.clone()).into_any()
        } else {
            div().into_any()
        }
    });
    view! {
        <div flex flex_none items_center justify_between gap=Space::X3 px=Space::X4 min_h=BAR_HEIGHT
             bg=Ground::Chrome border_b=1.0 border_color=Ink::BorderSubtle compact_below=TOOLBAR_WIDE
             test_id="wb-toolbar">
            <div flex items_center gap=Space::X2 min_w=0.0>
                {pane_nav(Some("wb-show-sidebar".into()))}
                <text body_strong primary truncate test_id="wb-title">{title}</text>
                {switch}
            </div>
            <div flex flex_none items_center gap=Space::X3>
                {display}
                {panel_toggle(Side::Bottom, layout.panel, "panel").test_id("wb-toggle-panel")}
            </div>
        </div>
    }
}

fn display_settings(environment: Environment, themes: &[NamedTheme]) -> Vec<AnyView> {
    let frames = Frame::PRESETS.map(|frame| (frame, format!("{frame:?}")));
    let inputs = [(false, "Pointer".to_owned()), (true, "Touch".to_owned())];
    let appearances = [(false, "Light".to_owned()), (true, "Dark".to_owned())];
    let mut settings = vec![
        segments("wb-frame", environment.frame, frames).into_any(),
        segments("wb-input", environment.touch, inputs).into_any(),
        segments("wb-appearance", environment.dark, appearances).into_any(),
    ];
    if themes.len() > 1 {
        let names = themes
            .iter()
            .map(|theme| (theme.name.clone(), theme.name.clone()));
        let menu = select(environment.theme, names).access_label("Theme");
        settings.push(div().test_id("wb-theme").child(menu).into_any());
    }
    let sizes = INTERFACE_SIZES.map(|size| (size, format!("{size} px")));
    let menu = select(environment.size, sizes).access_label("Interface size");
    settings.push(div().test_id("wb-interface-size").child(menu).into_any());
    settings
}

fn display_menu(environment: Environment, themes: Rc<[NamedTheme]>) -> impl View {
    let open = signal(false);
    let trigger = button("Display")
        .icon(IconName::Settings)
        .variant(ButtonVariant::Ghost)
        .test_id("wb-display");
    popover(open, trigger, move || {
        let settings = display_settings(environment, &themes);
        view! { <div flex col items_start gap=Space::X3 p=Space::X3>{..settings}</div> }
    })
}

fn panel(store: Store, layout: Layout) -> impl View {
    view! {
        <resizable_panel edge=Side::Bottom size=layout.panel_height open=layout.panel
                         min_size=PANEL_MIN max_size=PANEL_MAX reset_size=PANEL
                         divider_color=Ink::BorderSubtle bg=Ground::Chrome test_id="wb-panel">
            <tabs selected={signal(0)} tab=("Controls", move || controls(store.shown))
                  tab=("Events", move || log(store.events)) test_id="wb-panel-tabs" size_full/>
        </resizable_panel>
    }
}

fn controls(shown: Signal<Vec<Control>>) -> impl View {
    let rows = dynamic(move || {
        let controls = shown.get();
        if controls.is_empty() {
            return muted_text("This story has no controls.".into()).into_any();
        }
        let rows = controls.into_iter().map(|control| {
            view! {
                <div flex items_center gap=Space::X3>
                    <text small secondary font=CODE_FONT w=LABEL flex_none>{control.name}</text>
                    {(control.editor)()}
                </div>
            }
        });
        view! { <div flex col gap=Space::X3>{..rows}</div> }.into_any()
    });
    view! { <scroll_view size_full><scroll><div p=Space::X4>{rows}</div></scroll></scroll_view> }
}

fn log(events: Signal<Vec<String>>) -> impl View {
    let rows = dynamic(move || {
        let events = events.get();
        if events.is_empty() {
            return muted_text("Actions a story reports with Controls::action appear here.".into())
                .into_any();
        }
        let rows = events.into_iter().enumerate().map(|(index, event)| {
            view! { <text small primary font=CODE_FONT>{format!("{} {event}", index + 1)}</text> }
        });
        view! { <div flex col gap=Space::X1 test_id="wb-events">{..rows}</div> }.into_any()
    });
    view! {
        <scroll_view size_full>
            <scroll>
                <div flex items_start justify_between gap=Space::X4 p=Space::X4>
                    {rows}
                    <button label="Clear" variant=ButtonVariant::Ghost test_id="wb-clear-events"
                            on_click={move || events.set(Vec::new())}/>
                </div>
            </scroll>
        </scroll_view>
    }
}
