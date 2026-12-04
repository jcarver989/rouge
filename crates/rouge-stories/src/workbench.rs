use crate::controls::{Control, Store};
use crate::environment::{Environment, Frame};
use crate::stage::{STAGE, centered, mount};
use crate::stories::{Stories, Story, slug};
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use rouge::core::{
    AnyView, Appearance, BuildCx, Div, InputKind, Presentation, Role, Size, Styled, Theme, View,
    WidthClass, appearance, div, dynamic, pct, presentation, px, route, scroll, text,
    window_handle,
};
use rouge::persist::{persisted, provide_storage};
use rouge::reactive::{ReadSignal, Signal, effect, memo, signal};
use rouge::widgets::tokens::{BAR_HEIGHT, Space};
use rouge::widgets::{
    ButtonVariant, CODE_FONT, SegmentedControl, SelectionState, UiStyles, button, muted_text,
    scroll_view, search_field, segment, segmented_control, tabs, tree_row,
};
use std::rc::Rc;

const SIDEBAR: f32 = 264.0;
const PANEL: f32 = 240.0;
const LABEL: f32 = 160.0;

pub struct Workbench(Stories);

impl Workbench {
    pub(crate) fn new(stories: Stories) -> Workbench {
        Workbench(stories)
    }
}

impl View for Workbench {
    fn build(self, cx: &mut BuildCx<'_>) {
        let stories = self.0;
        if let Some(storage) = stories.storage.clone() {
            provide_storage(storage);
        }
        let system = appearance().get_untracked() == Appearance::Dark;
        let environment = Environment::new(stories.settings, system);
        if stories.settings.frame == Frame::default() {
            persisted("frame", environment.frame);
        }
        if !stories.settings.touch {
            persisted("touch", environment.touch);
        }
        if stories.settings.dark.is_none() {
            persisted("dark", environment.dark);
        }
        let (theme, (light, dark)) = (Theme::current(), stories.palettes);
        effect(move || theme.set(if environment.dark.get() { dark } else { light }));
        let list: Rc<[Story]> = stories.list.into();
        let selected = selection(&list);
        let (store, shown) = (Store::new(), signal(Vec::new()));
        let events = store.events;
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
        let presented = presented(environment);
        let mounted = move || {
            let presented = Some(presented.0);
            mount(
                current.clone(),
                store.clone(),
                stories.wrap.clone(),
                presented,
                shown,
            )
        };
        let main = div()
            .flex_1()
            .min_w(0.0)
            .flex()
            .col()
            .child(toolbar(title, environment))
            .child(stage(environment, presented.1, mounted))
            .child(panel(shown, events));
        div()
            .size_full()
            .flex()
            .bg(Role::Canvas)
            .child(sidebar(stories.title, list, selected))
            .child(main)
            .build(cx);
    }
}

fn selection(list: &[Story]) -> Signal<String> {
    let (route, window) = (route(), window_handle());
    let linked = |path: String| path.trim_start_matches('/').to_owned();
    let first = list.first().map_or_default(|story| story.slug.clone());
    let start = linked(route.get_untracked());
    let selected = if start.is_empty() {
        persisted("story", signal(first))
    } else {
        signal(start)
    };
    effect(move || {
        let path = linked(route.get());
        if !path.is_empty() {
            selected.set_if_changed(path);
        }
    });
    effect(move || window.navigate(format!("/{}", selected.get())));
    selected
}

fn presented(environment: Environment) -> (ReadSignal<Presentation>, Signal<Size>) {
    let (window, measured) = (presentation(), signal(Size::ZERO));
    let presented = signal(window.get_untracked());
    effect(move || {
        let size = environment
            .frame
            .get()
            .size()
            .unwrap_or_else(|| measured.get());
        let width = if size.width > 0.0 {
            WidthClass::of(size)
        } else {
            window.get().width
        };
        let input = if environment.touch.get() {
            InputKind::Touch
        } else {
            InputKind::Pointer
        };
        presented.set_if_changed(Presentation { input, width });
    });
    (presented.read_only(), measured)
}

fn sidebar(title: String, list: Rc<[Story]>, selected: Signal<String>) -> Div {
    let (query, closed) = (signal(String::new()), signal(Vec::<String>::new()));
    let rows = dynamic(move || {
        let (wanted, shut) = (query.get(), closed.get());
        let mut rows: Vec<AnyView> = Vec::new();
        for (group, stories) in grouped(&matching(&list, &wanted)) {
            let open = !wanted.is_empty() || !shut.contains(&group);
            let depth = usize::from(!group.is_empty());
            if !group.is_empty() {
                rows.push(heading(group, open, closed));
            }
            if open {
                rows.extend(stories.into_iter().map(|story| row(story, depth, selected)));
            }
        }
        if rows.is_empty() {
            rows.push(
                muted_text("No story matches.".into())
                    .p(Space::X3)
                    .into_any(),
            );
        }
        div().flex().col().children(rows)
    });
    div()
        .w(SIDEBAR)
        .flex_none()
        .flex()
        .col()
        .bg(Role::Chrome)
        .border_r(1.0)
        .border_color(Role::BorderSubtle)
        .test_id("sidebar")
        .child(
            div()
                .flex()
                .col()
                .gap(Space::X3)
                .p(Space::X3)
                .child(text(title).title().primary().no_wrap())
                .child(
                    search_field(query)
                        .placeholder("Find a story")
                        .test_id("search"),
                ),
        )
        .child(scroll_view(scroll().child(rows)).flex_1().min_h(0.0))
}

fn heading(group: String, open: bool, closed: Signal<Vec<String>>) -> AnyView {
    let (id, label) = (format!("group-{}", slug(&group)), group.clone());
    let toggle = move || {
        closed.update(
            |closed| match closed.iter().position(|name| *name == group) {
                Some(at) => drop(closed.remove(at)),
                None => closed.push(group.clone()),
            },
        );
    };
    tree_row(label)
        .expanded(open)
        .test_id(id)
        .on_click(toggle.clone())
        .on_toggle(toggle)
        .into_any()
}

fn row(story: Story, depth: usize, selected: Signal<String>) -> AnyView {
    let label = story.path().1.to_owned();
    let (slug, picked) = (story.slug.clone(), story.slug);
    tree_row(label)
        .depth(depth)
        .test_id(format!("story-{slug}"))
        .selection(move || {
            if selected.with(|now| *now == slug) {
                SelectionState::Selected
            } else {
                SelectionState::None
            }
        })
        .on_click(move || selected.set(picked.clone()))
        .into_any()
}

fn matching(list: &[Story], query: &str) -> Vec<Story> {
    if query.trim().is_empty() {
        return list.to_vec();
    }
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
    let mut scored: Vec<(u32, &Story)> = list
        .iter()
        .filter_map(|story| {
            let mut buffer = Vec::new();
            let name = Utf32Str::new(&story.name, &mut buffer);
            Some((pattern.score(name, &mut matcher)?, story))
        })
        .collect();
    scored.sort_by_key(|(score, _)| u32::MAX - score);
    scored.into_iter().map(|(_, story)| story.clone()).collect()
}

fn grouped(stories: &[Story]) -> Vec<(String, Vec<Story>)> {
    let mut groups: Vec<(String, Vec<Story>)> = Vec::new();
    for story in stories {
        let group = story.path().0;
        match groups.iter_mut().find(|(name, _)| name == group) {
            Some((_, members)) => members.push(story.clone()),
            None => groups.push((group.to_owned(), vec![story.clone()])),
        }
    }
    groups
}

fn toolbar(title: impl Fn() -> String + 'static, environment: Environment) -> Div {
    let frames = Frame::PRESETS.map(|frame| (frame, frame.to_string()));
    let inputs = [(false, "Pointer".to_owned()), (true, "Touch".to_owned())];
    let appearances = [(false, "Light".to_owned()), (true, "Dark".to_owned())];
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(Space::X3)
        .px(Space::X4)
        .h(BAR_HEIGHT)
        .bg(Role::Chrome)
        .border_b(1.0)
        .border_color(Role::BorderSubtle)
        .child(
            text(title)
                .body_strong()
                .primary()
                .no_wrap()
                .test_id("title"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(Space::X3)
                .child(choices("frame", environment.frame, frames))
                .child(choices("input", environment.touch, inputs))
                .child(choices("appearance", environment.dark, appearances)),
        )
}

fn choices<T: Copy + PartialEq + 'static>(
    id: &str,
    value: Signal<T>,
    options: impl IntoIterator<Item = (T, String)>,
) -> SegmentedControl {
    let segments = options.into_iter().map(|(option, label)| {
        segment(label.clone())
            .test_id(format!("{id}-{}", label.to_lowercase()))
            .selected(move || value.get() == option)
            .on_click(move || value.set(option))
    });
    segmented_control().test_id(id).children(segments)
}

fn stage<T: View>(
    environment: Environment,
    measured: Signal<Size>,
    mounted: impl Fn() -> T + 'static,
) -> Div {
    let fit = memo(move || environment.frame.get().size().is_none());
    let side = move |side: fn(Size) -> f32| {
        move || {
            environment
                .frame
                .get()
                .size()
                .map_or(pct(100.0), |size| px(side(size)))
        }
    };
    let area = dynamic(move || -> AnyView {
        let frame = centered()
            .test_id(STAGE)
            .track_size(measured)
            .overflow_hidden()
            .child(mounted());
        if fit.get() {
            return frame.size_full().into_any();
        }
        let framed = frame
            .flex_none()
            .w(side(|size| size.width))
            .h(side(|size| size.height))
            .border(1.0)
            .border_color(Role::Border);
        let page = div()
            .flex()
            .justify_center()
            .min_w(pct(100.0))
            .p(Space::X6)
            .child(framed);
        scroll_view(scroll().child(page)).size_full().into_any()
    });
    div()
        .flex_1()
        .min_h(0.0)
        .min_w(0.0)
        .bg(Role::Chrome)
        .child(area)
}

fn panel(shown: Signal<Vec<Control>>, events: Signal<Vec<String>>) -> impl View {
    tabs(signal(0))
        .tab("Controls", move || controls(shown))
        .tab("Events", move || log(events))
        .test_id("panel")
        .h(PANEL)
        .flex_none()
        .border_t(1.0)
        .border_color(Role::BorderSubtle)
        .bg(Role::Chrome)
}

fn controls(shown: Signal<Vec<Control>>) -> impl View {
    let rows = dynamic(move || {
        let controls = shown.get();
        if controls.is_empty() {
            return muted_text("This story has no controls.".into()).into_any();
        }
        let rows = controls.into_iter().map(|control| {
            div()
                .flex()
                .items_center()
                .gap(Space::X3)
                .child(
                    text(control.name)
                        .small()
                        .secondary()
                        .font(CODE_FONT)
                        .w(LABEL)
                        .flex_none(),
                )
                .child((control.editor)())
        });
        div().flex().col().gap(Space::X3).children(rows).into_any()
    });
    scroll_view(scroll().child(div().p(Space::X4).child(rows))).size_full()
}

fn log(events: Signal<Vec<String>>) -> impl View {
    let rows = dynamic(move || {
        let events = events.get();
        if events.is_empty() {
            return muted_text("Actions a story reports with Controls::action appear here.".into())
                .into_any();
        }
        let rows = events.into_iter().enumerate().map(|(index, event)| {
            text(format!("{} {event}", index + 1))
                .small()
                .primary()
                .font(CODE_FONT)
        });
        div()
            .flex()
            .col()
            .gap(Space::X1)
            .test_id("events")
            .children(rows)
            .into_any()
    });
    let clear = button("Clear")
        .variant(ButtonVariant::Ghost)
        .test_id("clear-events")
        .on_click(move || events.set(Vec::new()));
    let page = div()
        .flex()
        .items_start()
        .justify_between()
        .gap(Space::X4)
        .p(Space::X4)
        .child(rows)
        .child(clear);
    scroll_view(scroll().child(page)).size_full()
}
