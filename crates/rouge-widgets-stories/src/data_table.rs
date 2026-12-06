use rouge::core::{Div, Styled, Text, View, div, dynamic, text};
use rouge::reactive::{KeyedList, Signal, effect, keyed_list, signal};
use rouge::widgets::tokens::{MODAL_WIDTH, ROW_HEIGHT, Space};
use rouge::widgets::{Column, DataTable, Sort, UiStyles, column, data_table};
use rouge_stories::{Controls, Stories};

type Tracks = KeyedList<&'static str, Track>;

const COLUMNS: [&str; 4] = ["Title", "Artist", "Plays", "Length"];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Collections/Data table", playground)
        .states(["sortable", "selected"])
}

#[derive(Clone)]
struct Track {
    title: &'static str,
    artist: &'static str,
    plays: u32,
    length: &'static str,
}

const TRACKS: [Track; 8] = [
    track("Glasswork", "Ines Okafor", 4120, "3:42"),
    track("Harmattan", "Marek Havel", 960, "4:05"),
    track("Low Tide", "Yuki Tan", 12_800, "2:58"),
    track("Paper Moons", "Sal Choir", 730, "5:11"),
    track("Saltwater", "Ines Okafor", 2210, "3:20"),
    track("Northern Lines", "Marek Havel", 1875, "4:44"),
    track("Velvet Hour", "Kofi Lund", 310, "6:02"),
    track("Kites", "Yuki Tan", 5400, "3:33"),
];

const fn track(
    title: &'static str,
    artist: &'static str,
    plays: u32,
    length: &'static str,
) -> Track {
    Track {
        title,
        artist,
        plays,
        length,
    }
}

fn playground(controls: Controls) -> impl View {
    let rows = controls.number("rows", 8.0, 0.0..=8.0);
    let sortable = controls.bool("sortable", true);
    let resizable = controls.bool("resizable", false);
    let selected = controls.bool("selected", true);
    let open = controls.action("open");
    let table = dynamic(move || {
        let count = rows.get() as usize;
        let list = tracks(&TRACKS[..count]);
        let sort = sorted_by(list, &TRACKS[..count]);
        let first = (selected.get() && count > 1).then_some(TRACKS[1].title);
        let width = resizable.get().then(|| signal(160.0));
        track_table(list, sortable.get(), width)
            .selection(signal(first))
            .sort(sort)
            .on_open(move |_: &'static str| open.call())
            .test_id("tracks")
            .h(table_height(8))
    });
    frame().child(table)
}

fn track_table(
    list: Tracks,
    sortable: bool,
    width: Option<Signal<f32>>,
) -> DataTable<Track, Tracks> {
    let sorted = |column: Column<Track>| {
        if sortable { column.sortable() } else { column }
    };
    let title = sorted(column(COLUMNS[0], |track: &Track| cell(track.title)).flex(1.4));
    let title = match width {
        Some(width) => title.width(width),
        None => title,
    };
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

fn tracks(tracks: &[Track]) -> Tracks {
    let list = keyed_list(|track: &Track| track.title);
    list.extend(tracks.iter().cloned());
    list
}

fn cell(value: impl Into<String>) -> Text {
    text(value.into()).body().truncate()
}

fn frame() -> Div {
    div().flex().col().w_full().max_w(MODAL_WIDTH).p(Space::X4)
}

fn table_height(rows: usize) -> f32 {
    (rows + 1) as f32 * ROW_HEIGHT + 2.0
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
