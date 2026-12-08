use rouge::core::{
    Appearance, AppearanceMode, Scheme, appearance, appearance_mode, scheme, virtual_items,
};
use rouge::prelude::*;
use rouge::widgets::tokens::{BAR_HEIGHT, HAIRLINE, Radius, Space};
use rouge::widgets::{
    ButtonVariant, ControlSize, Elevation, ElevationExt, Icon, IconName, Material, MaterialExt,
    NoticeTone, SelectionState, Side, UiStyles, action_bar, avatar, badge, breadcrumb, button,
    chip, column, count_badge, data_table, icon_button, list_row, modal, pane, pane_nav,
    panel_toggle, progress_ring, row_action, section_header, segment, segmented_control, select,
    slider, split_view, tabs, text_input, toggle, unread_dot,
};

const SIDEBAR: f32 = 216.0;
const INSPECTOR: f32 = 288.0;
const MIN_READINGS: f32 = 480.0;
const ALERT_LINE: f32 = 10.0;

#[derive(Clone, Copy, PartialEq)]
struct Reading {
    site: &'static str,
    status: &'static str,
    tone: NoticeTone,
    flow: Option<f32>,
    when: &'static str,
}

const READINGS: [Reading; 9] = [
    reading(
        "Aptos Creek at the trestle",
        "Review",
        NoticeTone::Warning,
        Some(8.6),
        "09:52",
    ),
    reading(
        "Trout Gulch",
        "Passed",
        NoticeTone::Positive,
        Some(4.2),
        "09:40",
    ),
    reading(
        "Valencia Creek",
        "Passed",
        NoticeTone::Positive,
        Some(2.8),
        "09:15",
    ),
    reading(
        "Mangels Gulch",
        "Draft",
        NoticeTone::Neutral,
        Some(1.1),
        "08:58",
    ),
    reading(
        "Five Finger Falls",
        "Passed",
        NoticeTone::Positive,
        Some(0.9),
        "08:31",
    ),
    reading(
        "Maple Falls",
        "Passed",
        NoticeTone::Positive,
        Some(0.7),
        "08:02",
    ),
    reading("Bridge Creek", "Offline", NoticeTone::Error, None, "03:20"),
    reading(
        "Hinckley Basin",
        "Passed",
        NoticeTone::Positive,
        Some(0.4),
        "Yesterday",
    ),
    reading(
        "Buzzard Lagoon",
        "Passed",
        NoticeTone::Positive,
        Some(0.2),
        "Yesterday",
    ),
];

const fn reading(
    site: &'static str,
    status: &'static str,
    tone: NoticeTone,
    flow: Option<f32>,
    when: &'static str,
) -> Reading {
    Reading {
        site,
        status,
        tone,
        flow,
        when,
    }
}

pub(crate) fn survey() -> impl View {
    let (scheme, mode) = (scheme(), appearance_mode());
    let dark = signal(appearance().get_untracked() == Appearance::Dark);
    effect(move || {
        mode.set(if dark.get() {
            AppearanceMode::Dark
        } else {
            AppearanceMode::Light
        });
    });
    let (sidebar, inspector) = (signal(true), signal(true));
    let (rail, detail) = (signal(SIDEBAR), signal(INSPECTOR));
    let chosen = signal(Some(1_usize));
    let adding = signal(false);
    let bar = view! {
        <div flex flex_none items_center gap=Space::X2 h=BAR_HEIGHT px=Space::X2 bg=Role::Chrome
             border_b=HAIRLINE border_color=Role::BorderSubtle>
            {panel_toggle(Side::Left, sidebar, "sidebar").test_id("toggle-sidebar")}
            <div flex_1 flex justify_center><text label secondary>"Aptos Creek survey"</text></div>
            {select(scheme, [(Scheme::Nisene, "Nisene".to_owned()), (Scheme::Rio, "Rio".to_owned())])
                .access_label("Theme")}
            <div flex items_center gap=Space::X2>
                <text small secondary>"Dark"</text>
                {toggle(dark).access_label("Dark").test_id("dark")}
            </div>
            {panel_toggle(Side::Right, inspector, "inspector").test_id("toggle-inspector")}
        </div>
    };
    let panes = split_view(move || readings(chosen, adding))
        .min_primary(MIN_READINGS)
        .leading(
            pane(rail, places)
                .min_size(160.0)
                .max_size(320.0)
                .open(sidebar)
                .test_id("sidebar"),
        )
        .trailing(
            pane(detail, move || gauge(chosen))
                .min_size(240.0)
                .max_size(400.0)
                .open(inspector)
                .test_id("inspector"),
        );
    view! {
        <div flex col size_full bg=Role::Canvas text_color=Role::Text>
            {bar}
            <div flex flex_1 min_h=0.0>{panes}</div>
            {new_reading(adding)}
        </div>
    }
}

fn places() -> impl View {
    let place = signal("Readings");
    let row = move |icon: IconName, label: &'static str, count: usize| {
        let trailing = (count > 0).then(|| count_badge(count).quiet());
        list_row()
            .leading(Icon::inherit(icon))
            .selection(move || {
                if place.get() == label {
                    SelectionState::Selected
                } else {
                    SelectionState::None
                }
            })
            .on_click(move || place.set(label))
            .child(view! { <div flex_1><text body primary>{label}</text></div> })
            .child(trailing)
    };
    let gauge = |label: &'static str, flagged: bool| {
        list_row()
            .depth(1)
            .child(view! { <div flex_1><text body primary>{label}</text></div> })
            .child(flagged.then(unread_dot))
    };
    view! {
        <div flex col size_full gap=Space::X1 p=Space::X2 bg=Role::Chrome border_r=HAIRLINE
             border_color=Role::BorderSubtle>
            {row(IconName::Archive, "Inbox", 3)}
            {row(IconName::Flag, "My sites", 0)}
            {row(IconName::Cloud, "Readings", 42)}
            {row(IconName::File, "Reports", 0)}
            <section_header title="Aptos Creek"/>
            {gauge("Trout Gulch", true)}
            {gauge("Bridge Creek", false)}
            {gauge("Trestle", false)}
        </div>
    }
}

fn readings(chosen: Signal<Option<usize>>, adding: Signal<bool>) -> impl View {
    let (view, filter) = (signal(0_usize), signal(String::new()));
    let (today, flagged) = (signal(true), signal(false));
    let shown = memo(move || {
        let needle = filter.get().to_lowercase();
        READINGS
            .into_iter()
            .filter(|reading| reading.site.to_lowercase().contains(&needle))
            .filter(|reading| !flagged.get() || reading.tone == NoticeTone::Warning)
            .filter(|reading| !today.get() || reading.when != "Yesterday")
            .collect::<Vec<_>>()
    });
    let rows = virtual_items(
        move || shown.with(Vec::len),
        move |index| shown.with(|shown| shown[index]),
    );
    let table = data_table(rows)
        .column(
            column("Site", |reading: &Reading| {
                text(reading.site).body_strong().truncate()
            })
            .flex(2.0),
        )
        .column(column("Status", |reading: &Reading| {
            view! { <div flex><badge tone={reading.tone}>{reading.status}</badge></div> }
        }))
        .column(column("Flow", |reading: &Reading| {
            text(
                reading
                    .flow
                    .map_or_else(|| "no data".to_owned(), |flow| format!("{flow:.1} cfs")),
            )
            .body()
            .truncate()
        }))
        .column(column("When", |reading: &Reading| {
            text(reading.when).small().muted().truncate()
        }))
        .selection(chosen)
        .access_label("Readings")
        .test_id("readings");
    let header = view! {
        <div flex flex_none items_center justify_between gap=Space::X3 px=Space::X4 pt=Space::X3>
            <div flex items_center gap=Space::X2 min_w=0.0>
                {pane_nav(Some("show-sidebar".to_owned()))}
                {breadcrumb().link("Aptos Creek", || {}).current("Readings")}
            </div>
            <div flex items_center gap=Space::X2>
                <segmented_control test_id="view">
                    <segment label="List" icon=IconName::List labelled selected={move || view.get() == 0}
                         on_click={move || view.set(0)}/>
                    <segment label="Map" icon=IconName::Globe labelled selected={move || view.get() == 1}
                         on_click={move || view.set(1)}/>
                </segmented_control>
                {button("New reading").icon(IconName::Plus).variant(ButtonVariant::Primary)
                    .on_click(move || adding.set(true)).test_id("new")}
            </div>
        </div>
    };
    let filters = view! {
        <div flex flex_none items_center gap=Space::X2 px=Space::X4 py=Space::X3>
            <div flex_1 min_w=160.0>{text_input(filter).placeholder("Filter readings").test_id("filter")}</div>
            {chip("Today".to_owned()).selected(today).on_click(move || today.toggle()).test_id("today")}
            {chip("Flagged".to_owned()).selected(flagged).on_click(move || flagged.toggle()).test_id("flagged")}
        </div>
    };
    let selection = view! {
        <show when={move || chosen.get().is_some()}>
            <div absolute left=0.0 right=0.0 bottom=Space::X4 flex justify_center pass_through>
                <div material=Material::SeaGlass overflow_hidden>
                    {action_bar()
                        .action(row_action("Approve", || {}).icon(IconName::Check))
                        .action(row_action("Export", || {}).icon(IconName::Download))
                        .child(icon_button(IconName::X, "Clear selection".to_owned())
                            .control_size(ControlSize::Small)
                            .on_click(move || chosen.set(None)))
                        .bg(Color::TRANSPARENT)
                        .test_id("selection")}
                </div>
            </div>
        </show>
    };
    view! {
        <div relative flex col size_full>
            {header}
            {filters}
            <div flex col flex_1 min_h=0.0 px=Space::X2>{table.h_full()}</div>
            {selection}
        </div>
    }
}

fn gauge(chosen: Signal<Option<usize>>) -> impl View {
    let reading = move || chosen.get().and_then(|index| READINGS.get(index).copied());
    let (tab, alert) = (signal(0_usize), signal(ALERT_LINE));
    let (note, notes) = (signal(String::new()), signal(Vec::<String>::new()));
    let share = move || {
        reading()
            .and_then(|reading| reading.flow)
            .map_or(0.0, |flow| (flow / alert.get()).clamp(0.0, 1.0))
    };
    let summary = view! {
        <div flex items_center gap=Space::X4 p=Space::X3 material=Material::Foam>
            {progress_ring(share, Role::Accent).size(40.0)}
            <div flex col>
                <text heading primary>
                    {move || reading().and_then(|reading| reading.flow).map_or_else(|| "No data".to_owned(), |flow| format!("{flow:.1} cfs"))}
                </text>
                <text small muted>{move || format!("{:.0}% of the {:.0} cfs alert line", share() * 100.0, alert.get())}</text>
            </div>
        </div>
    };
    let activity = move || {
        let said = |who: &'static str, when: &'static str, what: String| {
            view! {
                <div flex gap=Space::X2>
                    {avatar(who.to_owned())}
                    <div flex col flex_1 min_w=0.0>
                        <div flex items_baseline gap=Space::X2>
                            <text body_strong primary>{who}</text>
                            <text small muted>{when}</text>
                        </div>
                        <text body secondary>{what}</text>
                    </div>
                </div>
            }
        };
        let mine = dynamic(move || {
            let mine = notes
                .get()
                .into_iter()
                .map(|note| said("Ana Okafor", "now", note));
            div().flex().col().gap(Space::X4).children(mine)
        });
        view! {
            <div flex col gap=Space::X4 pt=Space::X3>
                {said("Dev Patel", "09:40", "Logged the reading. Water is clear again after Sunday.".to_owned())}
                {said("Marisol Vega", "09:44", "Thanks. Approving this one and Valencia.".to_owned())}
                {mine}
            </div>
        }
    };
    let details = move || {
        view! {
            <div flex col gap=Space::X2 pt=Space::X3>
                <text label secondary>"Alert line"</text>
                {slider(alert).range((2.0, 20.0)).step(0.5).format(|value| format!("{value:.1} cfs")).access_label("Alert line")
                    .test_id("alert")}
            </div>
        }
    };
    let send = move |_: String| {
        let said = note.get_untracked();
        if !said.trim().is_empty() {
            notes.update(|notes| notes.push(said));
            note.set(String::new());
        }
    };
    view! {
        <div flex col size_full gap=Space::X3 p=Space::X4 border_l=HAIRLINE border_color=Role::BorderSubtle>
            <div flex col>
                <text display primary truncate>{move || reading().map_or("No gauge", |reading| reading.site)}</text>
                <text small muted>"Gauge TG-0042 · Aptos Creek"</text>
            </div>
            {summary}
            <div flex col flex_1 min_h=0.0>
                {tabs(tab).tab("Activity", activity).tab("Details", details).test_id("gauge-tabs")}
            </div>
            <div flex_none rounded=Radius::Control elevation=Elevation::Rest>
                {text_input(note).placeholder("Reply").on_submit(send).test_id("reply")}
            </div>
        </div>
    }
}

fn new_reading(adding: Signal<bool>) -> impl View {
    let (flow, turbidity) = (signal(String::new()), signal(String::new()));
    let close = move || adding.set(false);
    view! {
        <modal open=adding title="New reading" hint="Readings are sent to the survey team when you save."
             test_id="new-reading">
            <div flex col gap=Space::X3 pt=Space::X2>
                {text_input(flow).placeholder("Flow, cfs").test_id("flow")}
                {text_input(turbidity).placeholder("Turbidity, NTU")}
                <div flex justify_end gap=Space::X2 pt=Space::X2>
                    {button("Cancel").on_click(close)}
                    {button("Save reading").variant(ButtonVariant::Primary).on_click(close).test_id("save")}
                </div>
            </div>
        </modal>
    }
}
