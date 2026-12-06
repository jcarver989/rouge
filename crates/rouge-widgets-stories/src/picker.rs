use rouge::core::{AnyView, Styled, View, div, dynamic, px, text, view};
use rouge::reactive::{Signal, signal};
use rouge::widgets::tokens::{PICKER_LIST_HEIGHT, PICKER_WIDTH, Space};
use rouge::widgets::{
    IconName, PickerItem, SearchPickerEvent, SearchPickerHandle, UiStyles, fuzzy_filter,
    muted_text, picker_list, search_field, search_picker,
};
use rouge_stories::{Controls, Stories};

const LIST_WIDTH: f32 = 280.0;

const ALBUMS: [(&str, &str, &str, &str); 6] = [
    ("glasswork", "Glasswork", "Ines Okafor", "Recent"),
    ("late-night", "Late night", "Tomas Reyes", "Recent"),
    ("soft-machinery", "Soft Machinery", "Ines Okafor", "Library"),
    ("north-light", "North light", "Ada Lindqvist", "Library"),
    ("slow-cities", "Slow cities", "Mira Sato", "Library"),
    ("paper-boats", "Paper boats", "Tomas Reyes", "Library"),
];

const WORDS: [&str; 8] = [
    "Records",
    "Recent downloads",
    "Radio",
    "Playlists",
    "Podcasts",
    "Settings",
    "Sleep timer",
    "Shared with you",
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Overlays/Search picker", search_playground)
        .states(["preview"])
        .story("Overlays/Picker list", list_playground)
        .states(["empty"])
        .story("Overlays/Fuzzy filter", fuzzy_playground)
}

fn albums() -> Vec<PickerItem> {
    ALBUMS
        .iter()
        .map(|(id, title, artist, group)| {
            PickerItem::new(*id, *title)
                .icon(IconName::AudioLines)
                .detail(*artist)
                .group(*group)
        })
        .collect()
}

fn chosen_line(chosen: Signal<String>) -> impl View {
    view! { <text small secondary test_id="chosen">{move || chosen.get()}</text> }
}

fn preview(index: usize) -> AnyView {
    let (_, title, artist, _) = ALBUMS[index];
    view! {
        <div flex col gap=Space::X1 p=Space::X3>
            <text label primary>{title}</text>
            <muted_text>{format!("By {artist}. 11 tracks.")}</muted_text>
        </div>
    }
    .into_any()
}

fn search_playground(controls: Controls) -> impl View {
    let searchable = controls.bool("searchable", true);
    let titled = controls.bool("title", false);
    let previewed = controls.bool("preview", false);
    let footer = controls.bool("footer", true);
    let warned = controls.bool("status", false);
    let height = controls.number(
        "list height",
        PICKER_LIST_HEIGHT,
        120.0..=PICKER_LIST_HEIGHT,
    );
    let report = controls.action("choose");
    let chosen = signal(String::from("Nothing chosen"));
    let status = signal(None::<String>);
    let picker = dynamic(move || {
        status.set(
            warned
                .get()
                .then(|| "Showing albums on this device only".to_owned()),
        );
        let handle = SearchPickerHandle::new(albums(), move |event| {
            if let SearchPickerEvent::Chose(index) = event {
                chosen.set(format!("Chose {}", ALBUMS[index].1));
                report.call();
            }
        });
        let mut picker = search_picker(handle)
            .empty("No matching albums")
            .status(status)
            .max_list_height(px(height.get()))
            .test_id("picker");
        if searchable.get() {
            picker = picker.searchable("Search albums");
        }
        if titled.get() {
            picker = picker.title("Add to queue");
        }
        if previewed.get() {
            picker = picker.preview(preview);
        }
        if footer.get() {
            picker = picker.footer(view! {
                <div px=Space::X2><text caption muted>"Enter to choose, Esc to close"</text></div>
            });
        }
        picker
    });
    view! {
        <div flex col items_center gap=Space::X3 w_full max_w=PICKER_WIDTH px=Space::X4>
            {picker}
            {chosen_line(chosen)}
        </div>
    }
}

fn list_playground(controls: Controls) -> impl View {
    let empty = controls.bool("empty", false);
    let report = controls.action("choose");
    let chosen = signal(String::from("Nothing chosen"));
    let highlighted = signal(Some(0_usize));
    let list = dynamic(move || {
        let items = if empty.get() { Vec::new() } else { albums() };
        picker_list(items)
            .highlighted(move || highlighted.get())
            .empty("No albums yet")
            .on_hover(move |index: usize| highlighted.set(Some(index)))
            .on_choose(move |index: usize| {
                chosen.set(format!("Chose {}", ALBUMS[index].1));
                report.call();
            })
            .w(LIST_WIDTH)
    });
    view! {
        <div flex col items_center gap=Space::X3>
            {list}
            {chosen_line(chosen)}
        </div>
    }
}

fn fuzzy_playground(_: Controls) -> impl View {
    let query = signal(String::new());
    let matches = move || {
        let mut found = Vec::new();
        query.with(|query| fuzzy_filter(query, WORDS.iter(), &mut found));
        let rows = found.into_iter().enumerate().map(|(rank, index)| {
            view! {
                <div flex items_center gap=Space::X3>
                    <text caption muted w=Space::X4>{format!("{}", rank + 1)}</text>
                    <div test_id={format!("match-{rank}")}><text body primary>{WORDS[index]}</text></div>
                </div>
            }
        });
        div().flex().col().gap(Space::X1).children(rows)
    };
    view! {
        <div flex col gap=Space::X3 w=LIST_WIDTH>
            <search_field value=query placeholder="Filter, best match first" test_id="query"/>
            <dynamic>{matches()}</dynamic>
        </div>
    }
}
