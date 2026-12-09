use crate::fixtures::{INKS, PEOPLE};
use crate::support::{message_list, window_mock};
use rouge::core::{
    AnyView, Apply, Div, Fill, Role, Scrollable, Styled, View, div, dynamic, scroll, scroll_handle,
    text, view,
};
use rouge::reactive::{Signal, effect, signal, sleep, spawn};
use rouge::widgets::tokens::{CARD_WIDTH, CONTROL_HEIGHT_LARGE, Radius, Space};
use rouge::widgets::{
    ButtonVariant, Elevation, ElevationExt, Fade, Icon, IconName, PanePlace, ResizablePanel,
    SectionHeader, SelectionState, Side, Slotted, SplitView, UiStyles, button, count_badge,
    disclosure, edge_fade, icon_button, list_row, muted_text, nav_bar, pane, pane_for, pane_nav,
    pane_place, panel_toggle, rail, resizable_panel, scroll_view, section_header, separator,
    split_view, vertical_scrollbar, window_chrome,
};
use rouge_stories::{Controls, Stories};
use std::time::Duration;

const WIDTH: f32 = 320.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Layout/Disclosure", disclosure_playground)
        .states(["expanded"])
        .story("Layout/Section header", section_header_playground)
        .states(["expanded", "detail", "icon", "badge"])
        .story("Layout/Separator", separator_playground)
        .states(["vertical"])
        .story("Layout/Rail", rail_playground)
        .states(["color"])
        .story("Layout/Resizable panel", resizable_panel_playground)
        .story("Layout/Scroll view", scroll_view_playground)
        .story("Layout/Edge fade", edge_fade_playground)
        .story("Layout/Split view", split_view_playground)
        .story("Layout/Window chrome", window_chrome_playground)
        .desktop_only()
}

const MORE_FOLDS: [(&str, &str); 2] = [
    ("Downloads", "Lossless over Wi-Fi only."),
    ("Devices", "Kitchen speaker and two more."),
];

fn disclosure_playground(controls: Controls) -> impl View {
    let expanded = controls.bool("expanded", true);
    let label = controls.text("label", "Advanced settings");
    let body = controls.bool("body", true);
    let accordion = controls.bool("accordion", false);
    let open = signal(Some(0_usize));
    dynamic(move || {
        let fold = disclosure(expanded)
            .on_toggle(move || expanded.toggle())
            .when(accordion.get(), |fold| fold.accordion(open, 0))
            .test_id("fold")
            .child(text(label).body().primary())
            .when(body.get(), |fold| {
                fold.body(|| note("Bitrate, crossfade and normalization live here."))
            });
        let more = MORE_FOLDS.iter().zip(1..).filter(|_| accordion.get()).map(
            |(&(title, detail), key)| {
                disclosure(false)
                    .accordion(open, key)
                    .test_id(format!("fold-{key}"))
                    .child(text(title).body().primary())
                    .body(move || note(detail))
            },
        );
        div().flex().col().w(WIDTH).child(fold).children(more)
    })
}

fn note(detail: &'static str) -> impl View {
    view! { <div pb=Space::X2><muted_text>{detail}</muted_text></div> }
}

fn section_header_playground(controls: Controls) -> impl View {
    let title = controls.text("title", "Soft Machinery");
    let expanded = controls.bool("expanded", true);
    let detail = controls.bool("detail", true);
    let icon = controls.bool("icon", true);
    let badge = controls.bool("badge", false);
    let action = controls.bool("action", true);
    let always = controls.bool("action always visible", true);
    let add = controls.action("add");
    dynamic(move || {
        section_header(title.get())
            .expanded(expanded)
            .on_toggle(move || expanded.toggle())
            .test_id("section")
            .when(detail.get(), |header| header.detail("11 tracks"))
            .when(icon.get(), |header| header.icon(IconName::Folder))
            .when(badge.get(), |header| header.badge(count_badge(3usize)))
            .when(action.get(), |header| {
                header.action(icon_button(IconName::Plus, "Add a track".to_owned()).on_click(add))
            })
            .when(always.get(), SectionHeader::actions_always_visible)
            .w(WIDTH)
    })
}

fn separator_playground(controls: Controls) -> impl View {
    let vertical = controls.bool("vertical", false);
    dynamic(move || {
        if vertical.get() {
            view! {
                <div flex items_center gap=Space::X3 h=Space::X8>
                    <text body primary>"Left"</text>
                    {separator().vertical()}
                    <text body primary>"Right"</text>
                </div>
            }
        } else {
            view! {
                <div flex col gap=Space::X3 w=CARD_WIDTH>
                    <text body primary>"Above"</text>
                    {separator()}
                    <text body primary>"Below"</text>
                </div>
            }
        }
    })
}

fn rail_playground(controls: Controls) -> impl View {
    let ink = controls.choice("color", INKS, Role::AccentInk);
    view! {
        <div flex gap=Space::X3 w=CARD_WIDTH>
            {rail(move || Fill::Role(ink.get()))}
            <div flex col gap=Space::X1 py=Space::X1>
                <text label primary>{PEOPLE[0]}</text>
                <muted_text>"Slow records about fast cities. The rail stretches to the height of its row."</muted_text>
            </div>
        </div>
    }
}

const SOURCES: [&str; 4] = ["main.rs", "lib.rs", "tabs.rs", "pager.rs"];
const PANEL_SIZE: f32 = 240.0;

fn resizable_panel_playground(controls: Controls) -> impl View {
    let edge = controls.choice("side", Side::ALL, Side::Left);
    let extent = controls.number("size", PANEL_SIZE, 0.0..=480.0);
    let min = controls.number("min", 160.0, 0.0..=320.0);
    let max = controls.number("max", 320.0, 160.0..=480.0);
    let open = controls.bool("open", true);
    let divider = controls.choice("divider", [Role::Border, Role::AccentInk], Role::Border);
    let resized = controls.action("resize");
    let reset = controls.action("reset");
    dynamic(move || {
        let side = edge.get();
        let panel = resizable_panel(side, extent)
            .min_size(min.get())
            .max_size(max.get())
            .reset_size(PANEL_SIZE)
            .open(open)
            .divider_color(move || divider.get())
            .on_resize(move |_| resized.call())
            .on_reset(move || reset.call())
            .bg(Role::Chrome)
            .child(files(side));
        arrange(side, panel, editor(side, extent, open))
    })
}

fn arrange(side: Side, panel: ResizablePanel, main: Div) -> AnyView {
    let main = main.flex_1().min_w(0.0).min_h(0.0);
    let root = div().flex().size_full();
    match side {
        Side::Left => root.child(panel).child(main),
        Side::Right => root.child(main).child(panel),
        Side::Top => root.col().child(panel).child(main),
        Side::Bottom => root.col().child(main).child(panel),
    }
    .into_any()
}

fn editor(side: Side, extent: Signal<f32>, open: Signal<bool>) -> Div {
    let shown = move || if open.get() { "Shown" } else { "Hidden" };
    let measured = move || format!("{:.0} px", extent.get());
    view! {
        <div flex col>
            <div flex items_center gap=Space::X2 min_h=CONTROL_HEIGHT_LARGE px=Space::X2 py=Space::X1 border_b=1.0
                 border_color=Role::BorderSubtle>
                {panel_toggle(side, open, "files").test_id("toggle-files")}
                <text label primary>"Editor"</text>
            </div>
            <div flex col gap=Space::X2 p=Space::X4>
                <div flex gap=Space::X2>
                    <text small muted>"Panel"</text>
                    <text small secondary test_id="files-state">{shown}</text>
                </div>
                <div flex gap=Space::X2>
                    <text small muted>"Size"</text>
                    <text small secondary test_id="files-size">{measured}</text>
                </div>
                <text small muted>"Drag the divider to resize the panel, and double-click it to reset."</text>
            </div>
        </div>
    }
}

fn files(side: Side) -> Div {
    let rows = SOURCES.map(|name| {
        view! {
            <list_row leading={Icon::new(IconName::FileText, Role::TextMuted)}>
                <text label primary truncate>{name}</text>
            </list_row>
        }
    });
    let body = match side {
        Side::Left | Side::Right => div().flex().col(),
        Side::Top | Side::Bottom => div().flex().flex_wrap(),
    };
    view! {
        <div flex col size_full overflow_hidden>
            <div px=Space::X4 pt=Space::X3 pb=Space::X1><text caption muted>"Files"</text></div>
            {body.p(Space::X2).children(rows)}
        </div>
    }
}

const LIST_WIDTH: f32 = 360.0;
const LIST_HEIGHT: f32 = 400.0;
const REFRESH: Duration = Duration::from_millis(1200);

fn scroll_view_playground(controls: Controls) -> impl View {
    let rows = controls.number("rows", 40.0, 1.0..=200.0);
    let wide = controls.bool("wide content", false);
    let refresh = controls.bool("pull to refresh", true);
    let refreshed = controls.action("refresh");
    let refreshing = refreshing();
    effect(move || {
        if refreshing.get() {
            refreshed.call();
        }
    });
    let body = dynamic(move || {
        let min_width = if wide.get() { 2.0 * LIST_WIDTH } else { 0.0 };
        let list = scroll()
            .child(message_list(rows.get().round() as usize, "Today").min_w(min_width))
            .test_id("list");
        scroll_view(list)
            .size_full()
            .when(refresh.get(), |view| view.refresh(refreshing))
    });
    window_mock(
        LIST_WIDTH,
        LIST_HEIGHT,
        Radius::Control,
        Role::BorderSubtle,
        body,
    )
}

fn refreshing() -> Signal<bool> {
    let refreshing = signal(false);
    effect(move || {
        if refreshing.get() {
            spawn(async move {
                sleep(REFRESH).await;
                refreshing.set(false);
            });
        }
    });
    refreshing
}

fn edge_fade_playground(controls: Controls) -> impl View {
    let clear = controls.number("clear", 8.0, 0.0..=32.0);
    let reach = controls.number("reach", 48.0, 0.0..=96.0);
    let state = scroll_handle();
    let body = dynamic(move || {
        let fade = Fade::new(clear.get(), reach.get());
        view! {
            <edge_fade top=fade bottom=fade size_full>
                <scroll flex_1 min_h=0.0 scroll_handle=state>{message_list(24, "Today")}</scroll>
                {vertical_scrollbar(state)}
            </edge_fade>
        }
    });
    window_mock(
        LIST_WIDTH,
        LIST_HEIGHT,
        Radius::Control,
        Role::BorderSubtle,
        body,
    )
}

const CHANNELS: [&str; 4] = ["general", "design", "releases", "random"];

fn split_view_playground(controls: Controls) -> impl View {
    let width = controls.number("sidebar width", 272.0, 200.0..=360.0);
    let docked = controls.bool("sidebar open", true);
    let thread = controls.bool("thread open", false);
    let min_primary = controls.number("min primary", 360.0, 240.0..=480.0);
    let stack_below = controls.number("stack below", 600.0, 320.0..=900.0);
    dynamic(move || {
        chat(width, docked, thread)
            .min_primary(min_primary.get())
            .stack_below(stack_below.get())
    })
}

fn chat(width: Signal<f32>, docked: Signal<bool>, thread: Signal<bool>) -> SplitView {
    let (channel, presented) = (signal(0usize), signal(false));
    let shown = signal(None::<&'static str>);
    effect(move || {
        shown.set_if_changed(thread.get().then(|| CHANNELS[channel.get_untracked()]));
    });
    effect(move || {
        thread.set_if_changed(shown.with(Option::is_some));
    });
    let sidebar = move || {
        let rows = CHANNELS.iter().enumerate().map(|(index, name)| {
            let selection = move || {
                if channel.get() == index {
                    SelectionState::Selected
                } else {
                    SelectionState::None
                }
            };
            view! {
                <list_row selection=selection test_id={format!("channel-{index}")}
                     on_click={move || { channel.set(index); presented.set(false); }}>
                    <text body primary truncate>{format!("# {name}")}</text>
                </list_row>
            }
        });
        view! {
            <div size_full flex col bg=Role::Chrome>
                <nav_bar title="Channels" test_id="channels-bar"/>
                <div flex col flex_1 p=Space::X2>{..rows}</div>
                {place("channels-place")}
            </div>
        }
    };
    let feed = move || {
        let title = move || format!("# {}", CHANNELS[channel.get()]);
        let open = icon_button(IconName::MessageSquareText, "Open thread".to_owned())
            .test_id("open-thread")
            .on_click(move || thread.set(true));
        view! {
            <div size_full flex col>
                <nav_bar title=title trailing=open test_id="feed-bar"/>
                <div flex col flex_1 gap=Space::X3 p=Space::X6 compact:p=Space::X4>
                    <text body primary>"The panes sit beside the page while they fit, slide over it as drawers when they do not, and take turns as pages on a phone."</text>
                    <div flex>
                        <button label="Open thread" variant=ButtonVariant::Secondary on_click={move || thread.set(true)}/>
                    </div>
                </div>
            </div>
        }
    };
    let replies = move |channel: &'static str| {
        let close = icon_button(IconName::X, "Close thread".to_owned())
            .test_id("close-thread")
            .on_click(move || thread.set(false));
        view! {
            <div size_full flex col bg=Role::Chrome>
                <nav_bar title="Thread" trailing=close test_id="thread-bar"/>
                <div flex col flex_1 gap=Space::X2 p=Space::X4>
                    <text body primary>{format!("Two replies in # {channel}")}</text>
                    <text small secondary>"Ada and Bea answered."</text>
                </div>
                {place("thread-place")}
            </div>
        }
    };
    split_view(feed)
        .leading(
            pane(width, sidebar)
                .min_size(200.0)
                .max_size(360.0)
                .open(docked)
                .presented(presented)
                .test_id("channels"),
        )
        .trailing(
            pane_for(signal(320.0), shown, replies)
                .min_size(280.0)
                .test_id("thread"),
        )
        .test_id("split")
}

fn place(id: &'static str) -> impl View {
    let place = pane_place();
    let shown = move || match place.map(|place| place.get()) {
        Some(PanePlace::Beside) => "Beside",
        Some(PanePlace::Drawer) => "Drawer",
        Some(PanePlace::Page) => "Page",
        None => "Primary",
    };
    view! {
        <div flex items_center gap=Space::X2 px=Space::X4 py=Space::X3 border_t=1.0 border_color=Role::BorderSubtle>
            <text caption muted>"Placed as"</text>
            <text caption_strong secondary flex_1 test_id=id>{shown}</text>
            {pane_nav(Some(format!("{id}-nav")))}
        </div>
    }
}

const WINDOW_WIDTH: f32 = 640.0;
const WINDOW_HEIGHT: f32 = 360.0;
const NOTES: [&str; 3] = ["Groceries", "Release checklist", "Ideas"];

fn window_chrome_playground(controls: Controls) -> impl View {
    let title = controls.text("title", "Notes");
    let rows = NOTES.map(|note| {
        view! {
            <list_row><text label primary truncate>{note}</text></list_row>
        }
    });
    let content = view! {
        <div flex size_full bg=Role::Canvas>
            <div flex col w=180.0 p=Space::X2 bg=Role::Chrome border_r=1.0 border_color=Role::BorderSubtle>
                {..rows}
            </div>
            <div flex col flex_1 gap=Space::X2 p=Space::X6>
                <text heading primary test_id="note-title">"Groceries"</text>
                <text body secondary>"Milk, eggs and coffee."</text>
            </div>
        </div>
    };
    window_mock(
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        Radius::Panel,
        Role::Border,
        window_chrome(title, content),
    )
    .rounded(Radius::Panel)
    .elevation(Elevation::Floating)
}
