use rouge::core::{IntoProp, Styled, View, div, dynamic, text, view};
use rouge::reactive::signal;
use rouge::widgets::tokens::Space;
use rouge::widgets::{IconName, Tabs, UiStyles, icon_button, tabs};
use rouge_stories::{Controls, Stories};

type Page = (IconName, &'static str, &'static str);

const PAGES: [Page; 3] = [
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

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Navigation/Tabs", playground)
        .states(["bar", "icons", "dot"])
}

fn playground(controls: Controls) -> impl View {
    let floating = controls.bool("bar", false);
    let icons = controls.bool("icons", true);
    let unread = controls.number("unread", 3.0, 0.0..=120.0);
    let dot = controls.bool("dot", true);
    let accessory = controls.bool("accessory", false);
    let selected = signal(0);
    dynamic(move || {
        let count = move || unread.get().round() as usize;
        let tabs = sections(tabs(selected), icons.get(), count, dot)
            .test_id("tabs")
            .size_full();
        let tabs = if accessory.get() {
            tabs.accessory(|| icon_button(IconName::Plus, "New thread".to_owned()))
        } else {
            tabs
        };
        if floating.get() { tabs.bar() } else { tabs }
    })
}

fn sections<T, U>(
    tabs: Tabs,
    icons: bool,
    unread: impl IntoProp<usize, T>,
    dot: impl IntoProp<bool, U>,
) -> Tabs {
    let [inbox, drafts, archive] = PAGES;
    let add = |tabs: Tabs, (icon, label, summary): Page| {
        let content = move || page(label, summary);
        if icons {
            tabs.icon_tab(icon, label, content)
        } else {
            tabs.tab(label, content)
        }
    };
    let tabs = add(tabs, inbox).badge(unread);
    let tabs = add(tabs, drafts).dot(dot);
    add(tabs, archive)
}

fn page(title: &'static str, summary: &'static str) -> impl View {
    view! {
        <div flex col gap=Space::X2 p=Space::X6 compact:p=Space::X4>
            <text heading primary test_id="page-title">{title}</text>
            <text body secondary>{summary}</text>
        </div>
    }
}
