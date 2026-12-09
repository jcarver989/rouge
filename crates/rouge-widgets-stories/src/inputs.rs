use crate::fixtures::Length;
use crate::support::{card_column, readout};
use rouge::core::{
    Apply, ContentType, InputHints, IntoProp, Styled, View, div, dynamic, text, view,
};
use rouge::reactive::{Signal, keyed_list, memo, signal};
use rouge::widgets::tokens::{CARD_WIDTH, Space};
use rouge::widgets::{
    CheckModel, CheckState, Date, IconName, InlineEdit, Slotted, TextInput, UiStyles, checkbox,
    code_input, date_picker, field, inline_edit, number_field, radio, search_field, segment,
    segmented_control, slider, tag_input, text_input, toggle, unread_dot, wheel,
};
use rouge_stories::{Controls, Stories};

const ROW_WIDTH: f32 = 240.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Inputs/Toggle", toggle_playground)
        .states(["checked", "disabled"])
        .story("Inputs/Radio", radio_playground)
        .states(["selected", "disabled"])
        .story("Inputs/Code input", code_input_playground)
        .states(["length"])
        .story("Inputs/Checkbox", checkbox_playground)
        .states(["checked", "indeterminate", "disabled"])
        .story("Inputs/Segmented control", segmented_playground)
        .states(["content", "detail", "badge"])
        .story("Inputs/Date picker", date_picker_playground)
        .story("Inputs/Field", field_playground)
        .states(["label", "hint", "error"])
        .story("Inputs/Inline edit", inline_edit_playground)
        .states(["look"])
        .story("Inputs/Text input", text_input_playground)
        .states(["multiline"])
        .story("Inputs/Number field", number_field_playground)
        .story("Inputs/Search field", search_field_playground)
        .states(["scopes"])
        .story("Inputs/Slider", slider_playground)
        .states(["value"])
        .story("Inputs/Tag input", tag_input_playground)
        .story("Inputs/Wheel", wheel_playground)
        .states(["labels"])
}

fn toggle_playground(controls: Controls) -> impl View {
    let checked = controls.bool("checked", true);
    let disabled = controls.bool("disabled", false);
    let label = controls.text("label", "Notifications");
    let switch = toggle(checked)
        .disabled(disabled)
        .access_label(move || label.get())
        .test_id("toggle");
    view! {
        <div flex items_center justify_between gap=Space::X6 w=ROW_WIDTH>
            <text body primary>{move || label.get()}</text>
            {switch}
        </div>
    }
}

const QUALITIES: [&str; 3] = ["Lossless", "High", "Data saver"];

fn radio_playground(controls: Controls) -> impl View {
    let chosen = controls.choice("selected", QUALITIES, "High");
    let disabled = controls.bool("disabled", false);
    dynamic(move || {
        let selected = signal(chosen.get());
        let radios =
            QUALITIES.map(|quality| radio(selected, quality).label(quality).disabled(disabled));
        view! {
            <div flex col gap=Space::X1>
                <text label primary>"Streaming quality"</text>
                {..radios}
            </div>
        }
    })
}

fn code_input_playground(controls: Controls) -> impl View {
    let value = controls.text("value", "");
    let length = controls.choice("length", [4_usize, 6, 8], 6);
    let complete = controls.action("complete");
    dynamic(move || {
        code_input(value, length.get())
            .on_complete(move |_: String| complete.call())
            .access_label("Verification code")
            .test_id("code")
    })
}

#[derive(Clone, Copy)]
struct Tristate {
    checked: Signal<bool>,
    indeterminate: Signal<bool>,
}

impl CheckModel for Tristate {
    fn state(self) -> CheckState {
        match (self.indeterminate.get(), self.checked.get()) {
            (true, _) => CheckState::Indeterminate,
            (false, true) => CheckState::Checked,
            (false, false) => CheckState::Unchecked,
        }
    }

    fn toggle(self) {
        self.checked
            .set(self.indeterminate.get_untracked() || !self.checked.get_untracked());
        self.indeterminate.set(false);
    }
}

fn checkbox_playground(controls: Controls) -> impl View {
    let checked = controls.bool("checked", false);
    let disabled = controls.bool("disabled", false);
    let label = controls.text("label", "Accept the terms");
    let indeterminate = controls.bool("indeterminate", false);
    let check = checkbox(Tristate {
        checked,
        indeterminate,
    })
    .disabled(disabled)
    .access_label(move || label.get())
    .test_id("checkbox");
    view! {
        <div flex items_center gap=Space::X2>
            {check}
            <text body primary>{move || label.get()}</text>
        </div>
    }
}

const LAYOUTS: [(&str, IconName, &str); 3] = [
    ("List", IconName::List, "12"),
    ("Columns", IconName::Columns2, "3"),
    ("Rows", IconName::Rows2, "8"),
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Content {
    Text,
    Icons,
    Both,
}

fn segmented_playground(controls: Controls) -> impl View {
    let chosen = controls.choice("selected", LAYOUTS.map(|(label, ..)| label), "List");
    let content = controls.choice(
        "content",
        [Content::Text, Content::Icons, Content::Both],
        Content::Text,
    );
    let detail = controls.bool("detail", false);
    let badge = controls.bool("badge", false);
    let disabled = controls.bool("disable rows", false);
    let change = controls.action("change");
    dynamic(move || {
        let chosen = chosen.get();
        let selected = signal(
            LAYOUTS
                .iter()
                .position(|(label, ..)| *label == chosen)
                .unwrap_or_default(),
        );
        let segments = LAYOUTS
            .iter()
            .enumerate()
            .map(|(index, &(label, icon, count))| {
                let segment = segment(label.to_owned())
                    .selected(move || selected.get() == index)
                    .on_click(move || {
                        selected.set(index);
                        change.call();
                    })
                    .test_id(format!("layout-{index}"));
                let segment = match content.get() {
                    Content::Text => segment,
                    Content::Icons => segment.icon(icon),
                    Content::Both => segment.icon(icon).labelled(),
                };
                segment
                    .when(detail.get(), |segment| segment.detail(count))
                    .when(badge.get() && index == 1, |segment| {
                        segment.badge(unread_dot())
                    })
                    .when(index == 2, |segment| segment.disabled(disabled))
            });
        segmented_control().test_id("layout").children(segments)
    })
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn date_picker_playground(controls: Controls) -> impl View {
    let first = controls.number("first year", 2016.0, 1950.0..=2026.0);
    let last = controls.number("last year", 2036.0, 2026.0..=2100.0);
    let value = signal(Date::new(2026, 3, 14));
    let picker = dynamic(move || {
        let years = first.get().round() as i32..=last.get().round() as i32;
        date_picker(value).years(years).test_id("date")
    });
    let shown = move || {
        let date = value.get();
        let month = MONTHS[usize::from(date.month - 1)];
        format!("{} {month} {}", date.day, date.year)
    };
    card_column()
        .child(picker)
        .child(readout("Date", "date-value", shown))
}

fn field_playground(controls: Controls) -> impl View {
    let label = controls.choice("label", Length::ALL, Length::Short);
    let hint = controls.bool("hint", true);
    let error = controls.bool("error", false);
    let value = controls.text("value", "Late night");
    let error = memo(move || error.get().then(|| "Choose a shorter name".to_owned()));
    dynamic(move || {
        let control = text_input(value).placeholder("Name your playlist");
        field(label.get().of("Playlist name"), control)
            .error(error)
            .test_id("field")
            .when(hint.get(), |field| field.hint("Shown on your profile"))
            .w(CARD_WIDTH)
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    Body,
    Title,
    Heading,
}

fn inline_edit_playground(controls: Controls) -> impl View {
    let value = controls.text("value", "Quarterly report");
    let look = controls.choice(
        "look",
        [Look::Body, Look::Title, Look::Heading],
        Look::Title,
    );
    let begun = controls.bool("begin editing", false);
    let commit = controls.action("commit");
    let cancel = controls.action("cancel");
    let edit = dynamic(move || {
        let edit = inline_edit(value.into_prop())
            .on_commit(move |text: String| {
                value.set(text);
                commit.call();
            })
            .on_cancel(cancel)
            .test_id("edit")
            .when(begun.get(), InlineEdit::begin_editing);
        match look.get() {
            Look::Body => edit,
            Look::Title => edit.title(),
            Look::Heading => edit.heading(),
        }
    });
    card_column().child(edit).child(
        text("Double-click or double-tap to edit. Enter keeps the change and Escape discards it.")
            .small()
            .secondary(),
    )
}

fn text_input_playground(controls: Controls) -> impl View {
    let value = controls.text("value", "");
    let placeholder = controls.text("placeholder", "Search the docs");
    let multiline = controls.bool("multiline", false);
    let rows = controls.number("rows", 3.0, 1.0..=8.0);
    let submit_on_enter = controls.bool("submit on enter", true);
    let content = controls.choice("content", ContentType::ALL, ContentType::Text);
    let submit = controls.action("submit");
    dynamic(move || {
        text_input(value)
            .placeholder(placeholder.get())
            .input_hints(InputHints {
                content: content.get(),
                ..InputHints::default()
            })
            .on_submit(move |_: String| submit.call())
            .access_label("Search")
            .test_id("input")
            .w(CARD_WIDTH)
            .when(submit_on_enter.get(), TextInput::submit_on_enter)
            .when(multiline.get(), |input| {
                let rows = rows.get().round() as usize;
                input.multiline().min_rows(rows).max_rows(rows)
            })
    })
}

fn number_field_playground(controls: Controls) -> impl View {
    let label = controls.text("label", "Gain");
    let suffix = controls.text("suffix", "dB");
    let min = controls.number("min", -12.0, -100.0..=0.0);
    let max = controls.number("max", 12.0, 0.0..=100.0);
    let step = controls.choice("step", [0.1, 0.5, 1.0, 5.0], 0.5);
    let value = signal(2.5_f64);
    let field = dynamic(move || {
        let (label, suffix) = (label.get(), suffix.get());
        let field = number_field(value)
            .range((f64::from(min.get()), f64::from(max.get())))
            .step(step.get())
            .test_id("number")
            .when(!suffix.is_empty(), |field| field.suffix(suffix));
        if label.is_empty() {
            field.access_label("Number")
        } else {
            field.label(label)
        }
    });
    card_column()
        .child(field)
        .child(readout("Value", "number-value", move || {
            value.get().to_string()
        }))
}

fn search_field_playground(controls: Controls) -> impl View {
    let value = controls.text("value", "");
    let placeholder = controls.text("placeholder", "Search the library");
    let scoped = controls.bool("scopes", false);
    let submit = controls.action("submit");
    let scope = signal(0_usize);
    dynamic(move || {
        let placeholder = placeholder.get();
        search_field(value)
            .on_submit(move |_: String| submit.call())
            .access_label("Search")
            .test_id("search")
            .w(CARD_WIDTH)
            .when(!placeholder.is_empty(), |field| {
                field.placeholder(placeholder)
            })
            .when(scoped.get(), |field| {
                field.scopes(scope, ["All", "Unread", "Flagged"])
            })
    })
}

fn slider_playground(controls: Controls) -> impl View {
    let value = controls.number("value", 0.4, 0.0..=1.0);
    let stepped = controls.bool("stepped", false);
    let formatted = controls.bool("formatted", false);
    dynamic(move || {
        slider(value)
            .access_label("Volume")
            .test_id("slider")
            .w(ROW_WIDTH)
            .when(stepped.get(), |slider| slider.step(0.1))
            .when(formatted.get(), |slider| {
                slider.format(|value| format!("{:.0}%", value * 100.0))
            })
    })
}

fn tag_input_playground(controls: Controls) -> impl View {
    let placeholder = controls.text("placeholder", "Add a mood");
    let tags = keyed_list(String::clone);
    tags.extend(["ambient", "vinyl"].map(str::to_owned));
    let field = dynamic(move || {
        let placeholder = placeholder.get();
        tag_input(tags)
            .access_label("Moods")
            .test_id("tags")
            .when(!placeholder.is_empty(), |field| {
                field.placeholder(placeholder)
            })
    });
    let shown = move || {
        let names = tags.keys().get();
        if names.is_empty() {
            "None".to_owned()
        } else {
            names.join(", ")
        }
    };
    card_column()
        .child(field)
        .child(readout("Tags", "tags-value", shown))
}

const FLAVORS: [&str; 7] = [
    "Vanilla",
    "Chocolate",
    "Strawberry",
    "Pistachio",
    "Mango",
    "Hazelnut",
    "Lemon",
];
const SIZES: [&str; 3] = ["Small", "Medium", "Large"];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Labels {
    Flavors,
    Sizes,
    Hours,
}

fn wheel_playground(controls: Controls) -> impl View {
    let labels = controls.choice(
        "labels",
        [Labels::Flavors, Labels::Sizes, Labels::Hours],
        Labels::Flavors,
    );
    let width = controls.number("width", 160.0, 80.0..=CARD_WIDTH);
    let selected = signal(3_usize);
    let names = move || -> Vec<String> {
        match labels.get() {
            Labels::Flavors => FLAVORS.map(str::to_owned).to_vec(),
            Labels::Sizes => SIZES.map(str::to_owned).to_vec(),
            Labels::Hours => (1..=12).map(|hour| hour.to_string()).collect(),
        }
    };
    let picker = dynamic(move || {
        wheel(selected, names())
            .access_label("Choice")
            .test_id("wheel")
            .w(width.get())
    });
    let shown = move || {
        let names = names();
        let at = selected.get().min(names.len().saturating_sub(1));
        names.get(at).cloned().unwrap_or_default()
    };
    card_column()
        .items_center()
        .child(picker)
        .child(readout("Choice", "wheel-value", shown).w_full())
}
