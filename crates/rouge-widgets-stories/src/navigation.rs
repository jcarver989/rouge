use crate::fixtures::TRACKS;
use crate::support::{message_list, window_mock, with_status};
use rouge::core::{
    Apply, Chord, Ground, Ink, Key, Menu, MenuItem, Modifiers, Scrollable, Styled, View,
    container_size, div, dynamic, pct, scroll, scroll_handle, text, view, window_handle,
};
use rouge::reactive::{Callback, Signal, memo, signal};
use rouge::widgets::tokens::{COLUMN_WIDTH, ROW_HEIGHT, Radius, Space};
use rouge::widgets::{
    ButtonVariant, IconName, Material, MaterialExt, NavBar, NavParams, NoticeTone, PickerItem,
    PickerMarker, Slotted, Tabs, UiStyles, breadcrumb, button, column_browser, icon_button,
    icon_tile, list_group, list_row, menu_bar, nav_bar, nav_stack, page_dots, pager, tabs,
    text_input,
};
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Navigation/Breadcrumb", breadcrumb_playground)
        .states(["links", "icons"])
        .story("Navigation/Column browser", column_browser_playground)
        .states(["columns"])
        .story("Navigation/Menu bar", menu_bar_playground)
        .desktop_only()
        .story("Navigation/Nav bar", nav_bar_playground)
        .story("Navigation/Nav stack", nav_stack_playground)
        .story("Navigation/Pager", pager_playground)
        .states(["peek"])
        .story("Navigation/Page dots", page_dots_playground)
        .states(["count"])
        .story("Navigation/Tabs", tabs_playground)
        .states(["bar", "icons", "dot"])
}

const TRAIL: [&str; 4] = ["Home", "Projects", "Rouge", "Docs"];
const TRAIL_WIDTH: f32 = 360.0;

fn breadcrumb_playground(controls: Controls) -> impl View {
    let depth = controls.choice("links", [0_usize, 1, 2, 3, 4], 2);
    let icons = controls.bool("icons", false);
    let fold = controls.choice("max links", [0_usize, 1, 2, 3], 0);
    let current = controls.text("current", "Guides");
    let width = controls.number("width", TRAIL_WIDTH, 120.0..=TRAIL_WIDTH);
    let visit = controls.action("visit");
    let path = dynamic(move || {
        let (shown, icons) = (current.get(), icons.get());
        TRAIL[..depth.get()]
            .iter()
            .enumerate()
            .fold(breadcrumb(), |crumbs, (index, label)| {
                let icon = if index == 0 {
                    IconName::Globe
                } else {
                    IconName::Folder
                };
                crumbs
                    .link(*label, visit)
                    .when(icons, |crumbs| crumbs.icon(icon))
            })
            .when(!shown.is_empty(), |crumbs| {
                crumbs
                    .current(shown)
                    .when(icons, |crumbs| crumbs.icon(IconName::FileText))
            })
            .when(fold.get() > 0, |crumbs| crumbs.max_links(fold.get()))
            .test_id("path")
            .min_w(0.0)
    });
    view! {
        <div flex w=width max_w=TRAIL_WIDTH overflow_hidden>{path}</div>
    }
}

const BROWSER_HEIGHT: f32 = 10.0 * ROW_HEIGHT;

fn column_browser_playground(controls: Controls) -> impl View {
    let columns = controls.choice("columns", [1_usize, 2, 3], 3);
    let chosen = controls.action("select");
    let path = signal(vec![
        "playlists".to_owned(),
        "late-night".to_owned(),
        "glasswork".to_owned(),
    ]);
    let room = container_size();
    let fit = memo(move || {
        let room = (room.get().width / COLUMN_WIDTH).floor().max(1.0) as usize;
        columns.get().min(room)
    });
    let browser = column_browser(path, library)
        .max_columns(fit)
        .empty("Nothing in here")
        .on_select(move |next| {
            path.set(next);
            chosen.call();
        })
        .test_id("browser")
        .h_full();
    let body = view! {
        <div flex size_full bg=Ground::Canvas>
            <div flex flex_none bg=Ground::Chrome when=(move || fit.get() == 1, Styled::flex_1)>
                {browser}
            </div>
        </div>
    };
    let frame = window_mock(
        3.0 * COLUMN_WIDTH,
        BROWSER_HEIGHT,
        Radius::Panel,
        Ink::BorderSubtle,
        body,
    );
    with_status(frame, "path", move || {
        let path = path.get();
        if path.is_empty() {
            "Nothing open".to_owned()
        } else {
            path.join(" / ")
        }
    })
    .w_full()
}

fn library(parent: Option<&str>) -> Vec<PickerItem> {
    let shelf = |id: &str, label: &str, icon| PickerItem::new(id, label).icon(icon).branch(true);
    let track = |i: usize| {
        PickerItem::new(TRACKS[i].title, TRACKS[i].title)
            .icon(IconName::AudioLines)
            .detail(TRACKS[i].length)
            .group("Tracks")
    };
    match parent {
        None => vec![
            shelf("playlists", "Playlists", IconName::List).badge("2", NoticeTone::Error),
            shelf("albums", "Albums", IconName::Folder),
            PickerItem::new("downloads", "Downloads").icon(IconName::Download),
        ],
        Some("playlists") => vec![
            shelf("late-night", "Late night", IconName::Headphones)
                .badge("2", NoticeTone::Error)
                .strong(),
            shelf("focus", "Focus", IconName::Headphones),
            PickerItem::new("offline", "Offline")
                .icon(IconName::Headphones)
                .disabled(true),
        ],
        Some("late-night") => vec![
            shelf("glasswork", TRACKS[0].title, IconName::AudioLines)
                .detail(TRACKS[0].length)
                .group("Tracks"),
            track(2),
            PickerItem::new("clipping", "Fix the clipping")
                .marker(PickerMarker::Halo(Ink::Warning))
                .detail("22m")
                .group("Mixes")
                .strong(),
            PickerItem::new("master", "Master Glasswork")
                .marker(PickerMarker::Busy)
                .group("Mixes"),
            PickerItem::new("rough", "Rough cut")
                .marker(PickerMarker::Pending)
                .group("Mixes")
                .quiet(),
        ],
        Some("glasswork") => vec![
            shelf("takes", "Takes", IconName::Folder),
            PickerItem::new("liner-notes", "Liner notes").icon(IconName::FileText),
        ],
        Some("focus") => vec![track(1), track(3)],
        Some("albums") => (4..7).map(track).collect(),
        _ => Vec::new(),
    }
}

const WINDOW_WIDTH: f32 = 640.0;
const WINDOW_HEIGHT: f32 = 320.0;
const RECENT: [&str; 3] = ["notes.md", "roadmap.md", "budget.csv"];

fn menu_bar_playground(controls: Controls) -> impl View {
    let chosen = controls.action("choose");
    let last = signal("Nothing chosen yet".to_owned());
    let draft = signal("Select this text, then use the Edit menu.".to_owned());
    let content = view! {
        <div flex col size_full rounded=Radius::Panel bg=Ground::Canvas>
            {menu_bar(menus(last, chosen)).border_b(1.0).border_color(Ink::BorderSubtle)}
            <div flex col gap=Space::X3 p=Space::X6>
                <text body secondary test_id="last">{move || last.get()}</text>
                <text_input value=draft access_label="Draft"/>
            </div>
        </div>
    };
    window_mock(
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        Radius::Panel,
        Ink::Border,
        content,
    )
}

fn menus(last: Signal<String>, chosen: Callback) -> Vec<Menu> {
    let pick = move |title: &str| {
        let title = title.to_owned();
        move || {
            last.set(title.clone());
            chosen.call();
        }
    };
    let command = |key: &str| Chord::new(Key::character(key), Modifiers::COMMAND);
    let recent = RECENT
        .iter()
        .map(|name| MenuItem::callback(*name, pick(&format!("Open {name}"))))
        .collect();
    vec![
        Menu::new(
            "File",
            vec![
                MenuItem::callback("New", pick("New")).shortcut(command("n")),
                MenuItem::callback("Open…", pick("Open…")).shortcut(command("o")),
                MenuItem::Submenu(Menu::new("Recent", recent)),
                MenuItem::Separator,
                MenuItem::callback("Delete", pick("Delete")).destructive(),
            ],
        ),
        Menu::edit(),
        Menu::new(
            "View",
            vec![
                MenuItem::label("Appearance"),
                MenuItem::callback("Show sidebar", pick("Show sidebar")),
                MenuItem::callback("Zoom in", pick("Zoom in")).shortcut(command("=")),
            ],
        ),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Leading {
    None,
    Menu,
    Cancel,
}

const ACTIONS: [(IconName, &str); 2] = [
    (IconName::Search, "Search"),
    (IconName::SquarePen, "Compose"),
];

fn nav_bar_playground(controls: Controls) -> impl View {
    let title = controls.text("title", "Inbox");
    let large = controls.bool("large", false);
    let leading = controls.choice(
        "leading",
        [Leading::None, Leading::Menu, Leading::Cancel],
        Leading::Menu,
    );
    let actions = controls.choice("actions", [0_usize, 1, 2], 2);
    let pressed = controls.action("press");
    let state = scroll_handle();
    let bar = dynamic(move || {
        let bar = nav_bar(title)
            .scroll(state)
            .test_id("bar")
            .when(large.get(), NavBar::large);
        let bar = match leading.get() {
            Leading::None => bar,
            Leading::Menu => {
                bar.leading(icon_button(IconName::PanelLeft, "Menu".to_owned()).on_click(pressed))
            }
            Leading::Cancel => bar.leading(
                button("Cancel")
                    .variant(ButtonVariant::Ghost)
                    .on_click(pressed),
            ),
        };
        ACTIONS
            .into_iter()
            .take(actions.get())
            .fold(bar, |bar, (icon, name)| {
                bar.trailing(icon_button(icon, name.to_owned()).on_click(pressed))
            })
    });
    view! {
        <div flex col size_full>
            {bar}
            <scroll flex_1 min_h=0.0 scroll_handle=state test_id="messages">
                {message_list(24, "Yesterday")}
            </scroll>
        </div>
    }
}

const BOXES: [(IconName, &str); 3] = [
    (IconName::MessageCircle, "Inbox"),
    (IconName::Flag, "Flagged"),
    (IconName::Archive, "Archive"),
];
const SUBJECTS: [&str; 4] = [
    "Release notes for 0.4",
    "Design review on Friday",
    "Icons for the new tab bar",
    "Lunch?",
];

fn nav_stack_playground(_: Controls) -> impl View {
    nav_stack()
        .page("/", |_| boxes())
        .page("/box/:name", |params: NavParams| {
            mailbox(params.get("name").unwrap_or_default().to_owned())
        })
        .page("/box/:name/:id", |params: NavParams| {
            let index = params
                .get("id")
                .and_then(|id| id.parse::<usize>().ok())
                .unwrap_or_default();
            message(index)
        })
        .test_id("mail")
        .size_full()
}

fn boxes() -> impl View {
    let window = window_handle();
    let state = scroll_handle();
    let rows = BOXES.map(|(icon, name)| {
        view! {
            <list_row chevron leading={icon_tile(icon)} test_id={format!("box-{name}")}
                 on_click={move || window.navigate(format!("/box/{name}"))}>
                <text label primary>{name}</text>
            </list_row>
        }
    });
    view! {
        <div flex col size_full>
            <nav_bar title="Mail" large scroll=state test_id="boxes-bar"/>
            <scroll flex_1 min_h=0.0 scroll_handle=state>
                <div flex col p=Space::X3><list_group>{..rows}</list_group></div>
            </scroll>
        </div>
    }
}

fn mailbox(name: String) -> impl View {
    let window = window_handle();
    let rows: Vec<_> = SUBJECTS
        .iter()
        .enumerate()
        .map(|(index, subject)| {
            let path = format!("/box/{name}/{index}");
            view! {
                <list_row chevron detail="Today" test_id={format!("message-{index}")}
                     on_click={move || window.navigate(path.clone())}>
                    <text label primary truncate>{*subject}</text>
                </list_row>
            }
        })
        .collect();
    view! {
        <div flex col size_full>
            <nav_bar title=name test_id="mailbox-bar"/>
            <div flex col p=Space::X3><list_group>{..rows}</list_group></div>
        </div>
    }
}

fn message(index: usize) -> impl View {
    let subject = SUBJECTS.get(index).copied().unwrap_or_default();
    view! {
        <div flex col size_full>
            <nav_bar title="Message" test_id="message-bar"/>
            <div flex col gap=Space::X2 p=Space::X4>
                <text heading primary test_id="subject">{subject}</text>
                <text body secondary>"Swipe from the leading edge, press Escape or use the back button to return."</text>
            </div>
        </div>
    }
}

type Card = (IconName, &'static str, &'static str);

const CARDS: [Card; 5] = [
    (
        IconName::MessageCircle,
        "3 reviews waiting",
        "Two are yours",
    ),
    (IconName::Plane, "Release on Friday", "Version 0.4"),
    (IconName::Bell, "12 unread", "Since this morning"),
    (IconName::Trophy, "Goal reached", "200 issues closed"),
    (IconName::Coffee, "Take a break", "You have been busy"),
];
const PEEKS: [Space; 4] = [Space::X2, Space::X4, Space::X6, Space::X8];
const PAGER_WIDTH: f32 = 390.0;
const CARD_HEIGHT: f32 = 160.0;

fn pager_playground(controls: Controls) -> impl View {
    let peek = controls.choice("peek", PEEKS, Space::X4);
    let count = controls.choice("pages", [2_usize, 3, 5], 3);
    let label = controls.text("label", "Highlights");
    let page = signal(0);
    let body = dynamic(move || {
        let count = count.get();
        page.set_if_changed(page.get_untracked().min(count - 1));
        let pager = pager(page)
            .peek(peek.get())
            .children(CARDS[..count].iter().map(|card| highlight(*card)))
            .access_label(label)
            .test_id("cards");
        view! {
            <div flex col gap=Space::X3 w_full>
                {pager}
                {page_dots(page, count)}
            </div>
        }
    });
    view! {
        <scroll size_full>
            <div flex col items_center justify_center min_h=pct(100.0) py=Space::X4>
                <div flex col w_full max_w=PAGER_WIDTH>{body}</div>
            </div>
        </scroll>
    }
}

fn highlight((icon, title, detail): Card) -> impl View {
    view! {
        <div flex col justify_between h=CARD_HEIGHT p=Space::X4 rounded=Radius::Control material=Material::Foam
             border=1.0 border_color=Ink::BorderSubtle>
            {icon_tile(icon)}
            <div flex col gap=Space::X1>
                <text heading primary>{title}</text>
                <text small secondary>{detail}</text>
            </div>
        </div>
    }
}

fn page_dots_playground(controls: Controls) -> impl View {
    let count = controls.number("count", 4.0, 1.0..=8.0);
    let page = signal(0usize);
    let dots = dynamic(move || {
        let count = count.get().round() as usize;
        page.set_if_changed(page.get_untracked().min(count.saturating_sub(1)));
        page_dots(page, count)
    });
    with_status(dots, "where", move || format!("Page {}", page.get() + 1)).gap(Space::X2)
}

const PAGES: [Card; 3] = [
    (
        IconName::MessageCircle,
        "Inbox",
        "Three threads wait for a reply.",
    ),
    (
        IconName::Pencil,
        "Drafts",
        "Two drafts are saved on this device.",
    ),
    (
        IconName::Archive,
        "Archive",
        "Older threads, out of the way.",
    ),
];

fn tabs_playground(controls: Controls) -> impl View {
    let floating = controls.bool("bar", false);
    let icons = controls.bool("icons", true);
    let unread = controls.number("unread", 3.0, 0.0..=120.0);
    let dot = controls.bool("dot", true);
    let accessory = controls.bool("accessory", false);
    let selected = signal(0);
    dynamic(move || {
        let add = |tabs: Tabs, (icon, label, summary): Card| {
            let content = move || {
                view! {
                    <div flex col gap=Space::X2 p=Space::X6 compact:p=Space::X4>
                        <text heading primary test_id="page-title">{label}</text>
                        <text body secondary>{summary}</text>
                    </div>
                }
            };
            if icons.get() {
                tabs.icon_tab(icon, label, content)
            } else {
                tabs.tab(label, content)
            }
        };
        let [inbox, drafts, archive] = PAGES;
        let tabs = add(tabs(selected), inbox).badge(move || unread.get().round() as usize);
        let tabs = add(tabs, drafts).dot(dot);
        add(tabs, archive)
            .test_id("tabs")
            .size_full()
            .when(accessory.get(), |tabs| {
                tabs.accessory(|| icon_button(IconName::Plus, "New thread".to_owned()))
            })
            .when(floating.get(), Tabs::bar)
    })
}
