use crate::fixtures::{Length, PEOPLE, TRACKS, Track, landscape, portrait};
use crate::support::frame;
use rouge::core::access::Role as AccessRole;
use rouge::core::{
    AnyView, Apply, Div, ImageSource, Role, Styled, Text, View, div, dynamic, text, view,
};
use rouge::reactive::{Callback, KeyedList, Signal, effect, keyed_list, signal, watch};
use rouge::widgets::tokens::{
    CARD_WIDTH, ICON_SIZE_SMALL, MODAL_WIDTH, MODAL_WIDTH_COMPACT, PREVIEW_WIDTH, ROW_HEIGHT,
    Radius, Space, THUMBNAIL_SIZE_SMALL,
};
use rouge::widgets::{
    Avatar, AvatarSize, ButtonVariant, Column, ControlSize, DataTable, Icon, IconName, ListRow,
    Material, MaterialExt, Presence, Reorder, SelectionState, Slotted, Sort, UiStyles, avatar,
    avatar_group, button, chip, chip_row, column, data_table, file_card, file_chip, icon_tile,
    lightbox, link_preview, list_group, list_row, muted_text, profile_card, row_action, sortable,
    sortable_by, thumbnail, tree_row,
};
use rouge_stories::{Controls, Stories};

const WIDTH: f32 = 320.0;
const CARD_FRAME: f32 = CARD_WIDTH + 2.0 * Space::X4.px();

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Collections/File chip", file_chip_playground)
        .states(["name", "kind", "removable"])
        .story("Collections/File card", file_card_playground)
        .states(["kind", "downloadable"])
        .story("Collections/Thumbnail", thumbnail_playground)
        .states(["size", "more"])
        .story("Collections/Lightbox", lightbox_playground)
        .story("Collections/Avatar", avatar_playground)
        .states(["size", "presence", "image"])
        .story("Collections/Avatar group", avatar_group_playground)
        .states(["people", "size", "image"])
        .story("Collections/Chip", chip_playground)
        .states(["label", "size", "selected", "disabled"])
        .story("Collections/Chip row", chip_row_playground)
        .story("Collections/List row", list_row_playground)
        .states(["title", "selection", "detail"])
        .story("Collections/Data table", data_table_playground)
        .states(["sortable", "selected"])
        .story("Collections/Link preview", link_preview_playground)
        .states(["picture"])
        .story("Collections/List group", list_group_playground)
        .states(["icon tiles", "values", "chevrons"])
        .story("Collections/Profile card", profile_card_playground)
        .states(["status", "image"])
        .story("Collections/Sortable", sortable_playground)
        .story("Collections/Sortable by", sortable_by_playground)
        .story("Collections/Tree", tree_playground)
        .states(["label", "selection", "expandable"])
}

const KINDS: [(IconName, &str); 4] = [
    (IconName::FileText, "Text"),
    (IconName::Image, "Image"),
    (IconName::FileDiff, "Patch"),
    (IconName::Code, "Code"),
];

fn file_chip_playground(controls: Controls) -> impl View {
    let name = controls.choice("name", Length::ALL, Length::Short);
    let kind = controls.choice("kind", KINDS.map(|(_, kind)| kind), "Image");
    let removable = controls.bool("removable", true);
    let click = controls.action("click");
    let remove = controls.action("remove");
    dynamic(move || {
        let icon = icon_of(kind.get());
        let name = name.get().of("frame-01.png");
        let remove = if removable.get() {
            remove
        } else {
            Callback::default()
        };
        view! { <file_chip icon name on_click=click on_remove=remove test_id="chip"/> }
    })
}

fn file_card_playground(controls: Controls) -> impl View {
    let name = controls.text("name", "chat-tokens.patch");
    let detail = controls.text("detail", "Patch · 4.1 KB");
    let kind = controls.choice("kind", KINDS.map(|(_, kind)| kind), "Patch");
    let downloadable = controls.bool("downloadable", true);
    let open = controls.action("open");
    let download = controls.action("download");
    dynamic(move || {
        let (icon, name) = (icon_of(kind.get()), name.get());
        let detail = Some(detail.get()).filter(|detail| !detail.is_empty());
        let download = if downloadable.get() {
            download
        } else {
            Callback::default()
        };
        frame(CARD_FRAME).child(view! {
            <file_card icon name detail?=detail on_click=open on_download=download test_id="card"/>
        })
    })
}

fn icon_of(kind: &str) -> IconName {
    KINDS
        .iter()
        .find(|(_, name)| *name == kind)
        .map_or(IconName::File, |(icon, _)| *icon)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ThumbnailSize {
    Small,
    Default,
    Custom,
}

fn thumbnail_playground(controls: Controls) -> impl View {
    let size = controls.choice(
        "size",
        [
            ThumbnailSize::Small,
            ThumbnailSize::Default,
            ThumbnailSize::Custom,
        ],
        ThumbnailSize::Default,
    );
    let more = controls.number("more", 3.0, 0.0..=24.0);
    let open = controls.action("open");
    dynamic(move || {
        let edge = match size.get() {
            ThumbnailSize::Small => Some(THUMBNAIL_SIZE_SMALL),
            ThumbnailSize::Default => None,
            ThumbnailSize::Custom => Some(128.0),
        };
        let more = more.get().round() as usize;
        landscape(1).map(|source| {
            view! { <thumbnail source side?=edge more name="Hills at dusk" on_click=open/> }
        })
    })
}

fn lightbox_playground(controls: Controls) -> impl View {
    let open = controls.action("open");
    let shown = signal(None::<ImageSource>);
    let photos = (0..3).map(|index| {
        landscape(index).map(|source| {
            let picked = source.clone();
            let more = if index == 2 { 5 } else { 0 };
            let click = move || {
                shown.set(Some(picked.clone()));
                open.call();
            };
            view! {
                <div test_id={format!("photo-{index}")}>
                    <thumbnail source more name={format!("Photo {}", index + 1)} on_click=click/>
                </div>
            }
        })
    });
    frame(MODAL_WIDTH_COMPACT)
        .gap(Space::X3)
        .child(view! { <div flex gap=Space::X2>{..photos}</div> })
        .child(text("Click a photo to see it whole. Escape, the close button or a click outside closes it.").small().secondary())
        .child(view! { <lightbox shown test_id="lightbox"/> })
}

fn avatar_playground(controls: Controls) -> impl View {
    let name = controls.text("name", PEOPLE[0]);
    let size = controls.choice("size", AvatarSize::ALL, AvatarSize::XLarge);
    let presence = controls.choice("presence", Presence::ALL, Presence::Active);
    let image = controls.bool("image", false);
    let identity = controls.bool("identity color", true);
    dynamic(move || {
        let name = name.get();
        avatar(name.clone())
            .avatar_size(size.get())
            .presence(move || presence.get())
            .test_id("avatar")
            .when(identity.get(), |face| face.identity(name.to_lowercase()))
            .when_some(portrait(0).filter(|_| image.get()), Avatar::image)
    })
}

fn avatar_group_playground(controls: Controls) -> impl View {
    let count = controls.number("people", 6.0, 1.0..=8.0);
    let max = controls.number("max", 4.0, 1.0..=8.0);
    let size = controls.choice("size", AvatarSize::ALL, AvatarSize::Medium);
    let image = controls.bool("image", false);
    dynamic(move || {
        let people = PEOPLE
            .iter()
            .enumerate()
            .take(count.get().round() as usize)
            .map(|(index, name)| {
                let picture = portrait(index).filter(|_| image.get() && index % 2 == 1);
                avatar((*name).to_owned())
                    .identity(name.to_lowercase())
                    .when_some(picture, Avatar::image)
            });
        avatar_group(people)
            .max(max.get().round() as usize)
            .avatar_size(size.get())
            .test_id("group")
    })
}

fn chip_playground(controls: Controls) -> impl View {
    let label = controls.choice("label", Length::ALL, Length::Short);
    let icon = controls.bool("icon", true);
    let glyph = controls.bool("glyph", false);
    let count = controls.number("count", 12.0, 0.0..=99.0);
    let size = controls.choice(
        "size",
        [ControlSize::Small, ControlSize::Medium],
        ControlSize::Medium,
    );
    let selected = controls.bool("selected", false);
    let disabled = controls.bool("disabled", false);
    let click = controls.action("click");
    dynamic(move || {
        chip(label.get().of("Unread"))
            .control_size(size.get())
            .count(move || count.get().round() as usize)
            .selected(selected)
            .disabled(disabled)
            .on_click(move || {
                selected.update(|on| *on = !*on);
                click.call();
            })
            .test_id("chip")
            .when(icon.get(), |chip| chip.icon(IconName::Circle))
            .when(glyph.get(), |chip| chip.glyph("🌿"))
    })
}

const FILTERS: [&str; 5] = ["Unread", "Flagged", "Attachments", "Mentions", "Drafts"];

fn chip_row_playground(controls: Controls) -> impl View {
    let width = controls.number("width", CARD_WIDTH, 120.0..=CARD_WIDTH);
    let chosen = signal(0_usize);
    let chips = FILTERS.iter().enumerate().map(|(index, label)| {
        chip((*label).to_owned())
            .selected(move || chosen.get() == index)
            .on_click(move || chosen.set(index))
    });
    div()
        .w(width)
        .child(chip_row().children(chips).test_id("filters"))
}

fn list_row_playground(controls: Controls) -> impl View {
    let title = controls.choice("title", Length::ALL, Length::Short);
    let detail = controls.bool("detail", true);
    let leading = controls.bool("leading", true);
    let trailing = controls.bool("trailing", true);
    let chevron = controls.bool("chevron", false);
    let actions = controls.bool("actions", false);
    let depth = controls.number("depth", 0.0, 0.0..=3.0);
    let selection = controls.choice("selection", SelectionState::ALL, SelectionState::None);
    let open = controls.action("open");
    let archive = controls.action("archive");
    let delete = controls.action("delete");
    dynamic(move || {
        let row = list_row()
            .selection(move || selection.get())
            .depth(depth.get().round() as usize)
            .role(AccessRole::ListItem)
            .access_label(title.get().of("Glasswork"))
            .test_id("row")
            .on_click(open)
            .child(text(title.get().of("Glasswork")).body().truncate())
            .when(detail.get(), |row| row.detail("4:12 · Soft Machinery"))
            .when(leading.get(), |row| {
                row.leading(Icon::new(IconName::AudioLines, Role::TextSecondary))
            })
            .when(trailing.get(), |row| {
                row.trailing(muted_text("4:12".to_owned()))
            })
            .when(chevron.get(), ListRow::chevron)
            .when(actions.get(), |row| {
                row.action(row_action("Archive", archive).icon(IconName::Archive))
                    .action(
                        row_action("Delete", delete)
                            .icon(IconName::Trash)
                            .destructive(),
                    )
            });
        div().w(WIDTH).child(row)
    })
}

type Tracks = KeyedList<&'static str, Track>;

const COLUMNS: [&str; 4] = ["Title", "Artist", "Plays", "Length"];
const TABLE_HEIGHT: f32 = 9.0 * ROW_HEIGHT + 2.0;

fn data_table_playground(controls: Controls) -> impl View {
    let rows = controls.number("rows", 8.0, 0.0..=8.0);
    let sortable = controls.bool("sortable", true);
    let resizable = controls.bool("resizable", false);
    let selected = controls.bool("selected", true);
    let open = controls.action("open");
    let table = dynamic(move || {
        let count = rows.get().round() as usize;
        let list = keyed_list(|track: &Track| track.title);
        list.extend(TRACKS[..count].iter().cloned());
        let first = (selected.get() && count > 1).then_some(TRACKS[1].title);
        let width = resizable.get().then(|| signal(160.0));
        track_table(list, sortable.get(), width)
            .selection(signal(first))
            .sort(sorted_by(list, &TRACKS[..count]))
            .on_open(move |_: &'static str| open.call())
            .test_id("tracks")
            .h(TABLE_HEIGHT)
    });
    frame(MODAL_WIDTH).child(table)
}

fn track_table(
    list: Tracks,
    sortable: bool,
    width: Option<Signal<f32>>,
) -> DataTable<Track, Tracks> {
    let sorted = |column: Column<Track>| column.when(sortable, Column::sortable);
    let title = sorted(column(COLUMNS[0], |track: &Track| cell(track.title)).flex(1.4))
        .when_some(width, Column::width);
    data_table(list)
        .column(title)
        .column(sorted(column(COLUMNS[1], |track: &Track| {
            cell(track.artist)
        })))
        .column(sorted(column(COLUMNS[2], |track: &Track| {
            cell(grouped(track.plays as usize))
        })))
        .column(column(COLUMNS[3], |track: &Track| cell(track.length)).flex(0.6))
        .access_label("Tracks")
}

fn sorted_by(list: Tracks, tracks: &[Track]) -> Signal<Option<Sort>> {
    let sort = signal(None::<Sort>);
    let tracks = tracks.to_vec();
    effect(move || {
        let Some(sort) = sort.get() else { return };
        let mut ordered = tracks.clone();
        ordered.sort_by(|a, b| match sort.column {
            0 => a.title.cmp(b.title),
            1 => a.artist.cmp(b.artist),
            _ => a.plays.cmp(&b.plays),
        });
        if sort.descending {
            ordered.reverse();
        }
        for (index, track) in ordered.iter().enumerate() {
            list.move_to(&track.title, index);
        }
    });
    sort
}

fn cell(value: impl Into<String>) -> Text {
    text(value.into()).body().truncate()
}

fn grouped(value: usize) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn link_preview_playground(controls: Controls) -> impl View {
    let site = controls.text("site", "github.com");
    let title = controls.text("title", "feat(rouge-widgets): message row and reactions");
    let summary = controls.text(
        "summary",
        "Adds the chat widgets: a message row, reactions and a composer that grows with its text.",
    );
    let picture = controls.bool("picture", true);
    let click = controls.action("click");
    dynamic(move || {
        let (site, title) = (site.get(), title.get());
        let summary = Some(summary.get()).filter(|summary| !summary.is_empty());
        let picture = landscape(0).filter(|_| picture.get());
        frame(PREVIEW_WIDTH).child(view! {
            <link_preview site title summary?=summary picture?=picture on_click=click test_id="preview"/>
        })
    })
}

const SETTINGS: [(IconName, &str, &str); 6] = [
    (IconName::Cloud, "Wi-Fi", "Studio 5G"),
    (IconName::Bell, "Notifications", "On"),
    (IconName::Moon, "Focus", "Off"),
    (IconName::Lock, "Passcode", "Required"),
    (IconName::Globe, "Language", "English"),
    (IconName::Download, "Storage", "48 GB free"),
];

fn list_group_playground(controls: Controls) -> impl View {
    let title = controls.text("title", "Device");
    let rows = controls.number("rows", 3.0, 1.0..=6.0);
    let tiles = controls.bool("icon tiles", true);
    let values = controls.bool("values", true);
    let chevrons = controls.bool("chevrons", true);
    let click = controls.action("click");
    let group = dynamic(move || {
        let title = title.get();
        let rows = SETTINGS
            .iter()
            .take(rows.get().round() as usize)
            .map(|&(icon, label, value)| {
                list_row()
                    .on_click(click)
                    .access_label(label)
                    .child(text(label).body().truncate())
                    .when(tiles.get(), |row| row.leading(icon_tile(icon)))
                    .when(values.get(), |row| {
                        row.trailing(muted_text(value.to_owned()))
                    })
                    .when(chevrons.get(), ListRow::chevron)
            })
            .collect::<Vec<_>>();
        list_group()
            .children(rows)
            .test_id("group")
            .when(!title.is_empty(), |group| group.title(title))
    });
    frame(MODAL_WIDTH_COMPACT).child(group)
}

fn profile_card_playground(controls: Controls) -> impl View {
    let name = controls.text("name", PEOPLE[5]);
    let role = controls.text("role", "Design engineer");
    let detail = controls.text("detail", "14:20 local time");
    let shows_presence = controls.bool("presence", true);
    let presence = controls.choice("status", Presence::ALL, Presence::Active);
    let image = controls.bool("image", false);
    let actions = controls.bool("actions", true);
    let message = controls.action("message");
    let call = controls.action("huddle");
    dynamic(move || {
        let (name, role, detail) = (name.get(), role.get(), detail.get());
        let identity = Some(name.to_lowercase());
        let role = Some(role).filter(|role| !role.is_empty());
        let detail = Some(detail).filter(|detail| !detail.is_empty());
        let picture = portrait(0).filter(|_| image.get());
        let status = shows_presence.get().then(|| presence.get());
        let actions = if actions.get() {
            buttons(message, call)
        } else {
            Vec::new()
        };
        view! {
            <profile_card name identity?=identity image?=picture presence?=status role?=role detail?=detail
                 actions test_id="card"/>
        }
        .material(Material::Foam)
    })
}

fn buttons(message: Callback, call: Callback) -> Vec<AnyView> {
    vec![
        button("Message")
            .variant(ButtonVariant::Primary)
            .on_click(message)
            .into_any(),
        button("Huddle")
            .variant(ButtonVariant::Secondary)
            .on_click(call)
            .into_any(),
    ]
}

const TASKS: [&str; 8] = [
    "Write the brief",
    "Sketch the layout",
    "Pick the palette",
    "Build the prototype",
    "Test with five people",
    "Fix what they found",
    "Write the release notes",
    "Ship it",
];

fn sortable_playground(controls: Controls) -> impl View {
    let count = controls.number("items", 5.0, 1.0..=8.0);
    let reorder = controls.action("reorder");
    dynamic(move || {
        let list = keyed_list(|task: &&'static str| *task);
        list.extend(TASKS.iter().take(count.get().round() as usize).copied());
        watch(
            move || list.keys().get(),
            move |_, before| {
                if before.is_some() {
                    reorder.call();
                }
            },
        );
        let rows = sortable(list, |task: &&'static str, _| task_row(task, grip())).test_id("tasks");
        frame(CARD_FRAME).child(surface().child(rows))
    })
}

fn sortable_by_playground(controls: Controls) -> impl View {
    let reorder = controls.action("reorder");
    let tasks = signal(TASKS[..4].to_vec());
    let rows = sortable_by(
        tasks,
        Clone::clone,
        move |change: Reorder<&'static str>| {
            tasks.update(|tasks| {
                change.apply(tasks);
            });
            reorder.call();
        },
        |task, handle| {
            let task = task.get_untracked();
            let label = format!("Move {task}");
            task_row(task, handle.bind(div().access_label(label).child(grip())))
        },
    )
    .test_id("handles");
    frame(CARD_FRAME).child(surface().child(rows))
}

fn task_row(task: &'static str, grip: impl View) -> Div {
    let index = TASKS.iter().position(|other| *other == task);
    view! {
        <div flex items_center gap=Space::X3 h=40.0 px=Space::X3 test_id?={index.map(|index| format!("task-{index}"))}
             access_label=task>
            {grip}
            <text body primary truncate>{task}</text>
        </div>
    }
}

fn grip() -> Icon {
    Icon::new(IconName::ChevronsUpDown, Role::TextMuted).size(ICON_SIZE_SMALL)
}

fn surface() -> Div {
    div()
        .flex()
        .col()
        .p(Space::X1)
        .rounded(Radius::Control)
        .bg(Role::Elevated)
        .border(1.0)
        .border_color(Role::BorderSubtle)
}

fn tree_playground(controls: Controls) -> impl View {
    let label = controls.choice("label", Length::ALL, Length::Short);
    let depth = controls.number("depth", 1.0, 0.0..=6.0);
    let expandable = controls.bool("expandable", true);
    let expanded = controls.bool("expanded", true);
    let icon = controls.bool("icon", true);
    let count = controls.bool("count", false);
    let selection = controls.choice("selection", SelectionState::ALL, SelectionState::Selected);
    let click = controls.action("click");
    let toggle = controls.action("toggle");
    let row = dynamic(move || {
        tree_row(label.get().of("components"))
            .depth(depth.get().round() as usize)
            .selection(move || selection.get())
            .on_click(click)
            .on_toggle(move || {
                expanded.update(|open| *open = !*open);
                toggle.call();
            })
            .test_id("row")
            .when(expandable.get(), |row| row.expanded(move || expanded.get()))
            .when(icon.get(), |row| {
                row.icon(if expanded.get() && expandable.get() {
                    IconName::FolderOpen
                } else {
                    IconName::Folder
                })
            })
            .when(count.get(), |row| row.child(muted_text("12".to_owned())))
    });
    frame(WIDTH).child(row)
}
