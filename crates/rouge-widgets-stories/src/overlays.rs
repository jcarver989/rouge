use crate::fixtures::{PEOPLE, TRACKS};
use crate::support::{opener, with_status};
use rouge::core::access::Role as AccessRole;
use rouge::core::{
    Anchor, AnyView, Apply, Ground, Ink, Placement, Styled, View, anchor, div, dynamic, pct, px,
    text, view,
};
use rouge::reactive::{Callback, Signal, signal};
use rouge::widgets::tokens::{
    CARD_WIDTH, GROUP_HEIGHT, Hold, PICKER_LIST_HEIGHT, PICKER_SPOTLIGHT_WIDTH, PICKER_WIDTH,
    Radius, Space,
};
use rouge::widgets::{
    AvatarSize, Backdrop, ButtonVariant, Detent, Icon, IconName, Material, MaterialExt, MenuFocus,
    MenuItem, Modal, ModalSize, PickerItem, SearchPicker, SearchPickerEvent, SearchPickerHandle,
    Slotted, UiStyles, avatar, backdrop, button, context_menu, emoji_picker, fuzzy_filter,
    hover_card, icon_button, keyboard_bar, list_row, modal, muted_text, picker_list, popover,
    search_field, search_picker, select, sheet, text_input, tooltip, transient,
};
use rouge_stories::{Controls, Stories};
use std::time::Duration;

const MATERIALS: [Material; 3] = [Material::SeaGlass, Material::Foam, Material::Dew];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Overlays/Modal", modal_playground)
        .story("Overlays/Backdrop", backdrop_playground)
        .story("Overlays/Emoji picker", emoji_picker_playground)
        .states(["frequent"])
        .story("Overlays/Keyboard bar", keyboard_bar_playground)
        .story("Overlays/Context menu", context_menu_playground)
        .story("Overlays/Select", select_playground)
        .story("Overlays/Search picker", search_picker_playground)
        .states(["preview", "spotlight"])
        .story("Overlays/Picker list", picker_list_playground)
        .states(["empty"])
        .story("Overlays/Fuzzy filter", fuzzy_filter_playground)
        .story("Overlays/Popover", popover_playground)
        .story("Overlays/Tooltip", tooltip_playground)
        .story("Overlays/Hover card", hover_card_playground)
        .story("Overlays/Sheet", sheet_playground)
        .story("Overlays/Transient", transient_playground)
}

fn modal_playground(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let title = controls.text("title", "Remove 3 albums from your library?");
    let hint = controls.text("hint", "Downloads are deleted from this device.");
    let size = controls.choice("size", ModalSize::ALL, ModalSize::Compact);
    let top = controls.bool("align top", false);
    let (keep, remove) = (controls.action("keep"), controls.action("remove"));
    let close = move |action: Callback| {
        move || {
            action.call();
            open.set(false);
        }
    };
    let buttons = move || {
        view! {
            <div flex flex_wrap justify_end gap=Space::X2 pt=Space::X2>
                <button label="Keep albums" variant=ButtonVariant::Secondary on_click={close(keep)}/>
                <button label="Remove albums" variant=ButtonVariant::Destructive on_click={close(remove)}/>
            </div>
        }
    };
    let dialog = dynamic(move || {
        modal(open, title.get(), buttons)
            .hint(hint.get())
            .modal_size(size.get())
            .test_id("dialog")
            .when(top.get(), Modal::align_top)
    });
    view! {
        <div flex col items_center gap=Space::X3>
            {opener("Remove 3 albums", open)}
            {dialog}
        </div>
    }
}

const FILTERS_WIDTH: f32 = 256.0;

fn backdrop_playground(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let top = controls.bool("align top", false);
    let dismiss = controls.action("dismiss");
    let layer = dynamic(move || {
        backdrop(move || open.get(), move || filters(open))
            .test_id("backdrop")
            .on_dismiss(move || {
                open.set(false);
                dismiss.call();
            })
            .when(top.get(), Backdrop::align_top)
    });
    view! {
        <div flex col items_center>
            {opener("Show filters", open)}
            {layer}
        </div>
    }
}

fn filters(open: Signal<bool>) -> impl View {
    view! {
        <div test_id="panel" role=AccessRole::Dialog access_label="Filters" flex col gap=Space::X3 p=Space::X4
             w=FILTERS_WIDTH max_w=pct(100.0) material=Material::SeaGlass>
            <text title primary>"Filters"</text>
            <muted_text>"A backdrop holds any panel: it supplies the scrim, focus and dismissal."</muted_text>
            <div flex justify_end>
                <button label="Done" variant=ButtonVariant::Primary on_click={move || open.set(false)}/>
            </div>
        </div>
    }
}

const FREQUENT: [&str; 6] = ["+1", "joy", "tada", "fire", "eyes", "rocket"];

fn emoji_picker_playground(controls: Controls) -> impl View {
    let with_frequent = controls.bool("frequent", true);
    let report = controls.action("pick");
    let picked = signal(String::from("Nothing picked"));
    let on_pick = Callback::from(move |emoji: String| {
        picked.set(format!("Picked {emoji}"));
        report.call();
    });
    let panel = dynamic(move || {
        let frequent = if with_frequent.get() {
            FREQUENT.to_vec()
        } else {
            Vec::new()
        };
        view! {
            <div material=Material::SeaGlass rounded=Radius::Panel>
                <emoji_picker on_pick=on_pick frequent=frequent test_id="emoji"/>
            </div>
        }
    });
    with_status(panel, "picked", picked)
}

const FIELDS: [&str; 3] = ["Name", "Email", "Note"];

fn keyboard_bar_playground(controls: Controls) -> impl View {
    let stepping = controls.bool("previous and next", true);
    let done_label = controls.text("done label", "Done");
    let trailing = controls.bool("trailing", true);
    let done = controls.action("done");
    let at = signal(Some(0_usize));
    let last = FIELDS.len() - 1;
    let bar = dynamic(move || {
        keyboard_bar()
            .done_label(done_label.get())
            .test_id("keys")
            .on_done(move || {
                at.set(None);
                done.call();
            })
            .when(stepping.get(), |bar| {
                bar.on_previous(move || {
                    at.update(|at| *at = Some(at.unwrap_or(0).saturating_sub(1)));
                })
                .on_next(move || at.update(|at| *at = Some((at.unwrap_or(0) + 1).min(last))))
            })
            .when(trailing.get(), |bar| {
                bar.trailing(|| icon_button(IconName::Paperclip, "Attach a file".to_owned()))
            })
    });
    div().child(form(at)).child(bar)
}

fn form(at: Signal<Option<usize>>) -> impl View {
    let fields = FIELDS.iter().enumerate().map(|(index, label)| {
        view! {
            <text_input value={signal(String::new())} placeholder={*label} access_label={*label}
                 test_id={format!("field-{index}")}/>
        }
    });
    let step = move || match at.get() {
        Some(index) => format!("{}, {} of {}", FIELDS[index], index + 1, FIELDS.len()),
        None => "Done".to_owned(),
    };
    view! {
        <div flex col gap=Space::X3 w=CARD_WIDTH>
            {..fields}
            <text small secondary test_id="step">{step}</text>
            <muted_text>"The bar rides on the on-screen keyboard and steps between fields."</muted_text>
        </div>
    }
}

const AREA_HEIGHT: f32 = 160.0;

fn context_menu_playground(controls: Controls) -> impl View {
    let focus = controls.choice("focus policy", MenuFocus::ALL, MenuFocus::Take);
    let report = controls.action("choose");
    let chosen = signal(String::from("Nothing chosen"));
    let menu = dynamic(move || {
        let area = view! {
            <div test_id="area" flex col items_center justify_center gap=Space::X1 w=CARD_WIDTH h=AREA_HEIGHT
                 rounded=Radius::Panel border=1.0 border_color=Ink::Border bg=Ground::Elevated>
                <text label primary>"Soft Machinery"</text>
                <muted_text>"Right-click, or press and hold"</muted_text>
            </div>
        };
        context_menu(area, items(chosen, report))
            .focus_policy(focus.get())
            .access_label("Album")
    });
    with_status(menu, "chosen", chosen)
}

fn items(chosen: Signal<String>, report: Callback) -> Vec<MenuItem> {
    let pick = move |label: &'static str| {
        move || {
            chosen.set(label.to_owned());
            report.call();
        }
    };
    vec![
        MenuItem::label("Queue"),
        MenuItem::callback("Play next", pick("Play next"))
            .icon(IconName::Play)
            .shortcut("secondary-enter")
            .id("play"),
        MenuItem::callback("Add to playlist", pick("Add to playlist"))
            .icon(IconName::Plus)
            .id("add"),
        MenuItem::label("Share"),
        MenuItem::callback("Copy link", pick("Copy link"))
            .icon(IconName::Copy)
            .shortcut("secondary-c")
            .id("copy"),
        MenuItem::Separator,
        MenuItem::callback("Remove from library", pick("Remove from library"))
            .icon(IconName::Trash)
            .destructive()
            .id("remove"),
    ]
}

const FIELD_WIDTH: f32 = 200.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Quality {
    Low,
    Normal,
    High,
    Lossless,
}

fn select_playground(controls: Controls) -> impl View {
    let label = controls.text("label", "Streaming quality");
    let value = signal(Quality::Normal);
    let options = [
        Quality::Low,
        Quality::Normal,
        Quality::High,
        Quality::Lossless,
    ]
    .map(|quality| (quality, format!("{quality:?}")));
    let field = select(value, options).access_label(label).w(FIELD_WIDTH);
    view! {
        <div flex col gap=Space::X2 w=FIELD_WIDTH>
            <text label primary>{move || label.get()}</text>
            <div test_id="quality">{field}</div>
            <text small secondary test_id="quality-value">{move || format!("{:?}", value.get())}</text>
        </div>
    }
}

fn search_picker_playground(controls: Controls) -> impl View {
    let searchable = controls.bool("searchable", true);
    let titled = controls.bool("title", false);
    let previewed = controls.bool("preview", false);
    let spotlight = controls.bool("spotlight", false);
    let scoped = controls.bool("scopes", false);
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
                chosen.set(format!("Chose {}", TRACKS[index].title));
                report.call();
            }
        });
        search_picker(handle)
            .when(spotlight.get(), SearchPicker::spotlight)
            .when(scoped.get(), |picker| {
                picker
                    .scopes(signal(0_usize), ["All", "Recent", "Library"])
                    .accessory(view! { <text caption muted no_wrap>"2 shelves"</text> })
            })
            .empty("No matching albums")
            .status(status)
            .max_list_height(px(height.get()))
            .test_id("picker")
            .when(searchable.get(), |picker| {
                picker.searchable("Search albums")
            })
            .when(titled.get(), |picker| picker.title("Add to queue"))
            .when(previewed.get(), |picker| picker.preview(preview))
            .when(footer.get(), |picker| {
                picker.footer(view! {
                    <div px=Space::X2><text caption muted>"Enter to choose, Esc to close"</text></div>
                })
            })
    });
    with_status(picker, "chosen", chosen)
        .w_full()
        .max_w(move || {
            if spotlight.get() {
                PICKER_SPOTLIGHT_WIDTH
            } else {
                PICKER_WIDTH
            }
        })
        .px(Space::X4)
}

fn albums() -> Vec<PickerItem> {
    TRACKS[..6]
        .iter()
        .enumerate()
        .map(|(index, track)| {
            PickerItem::new(track.title, track.title)
                .icon(IconName::AudioLines)
                .context(track.artist)
                .detail(track.length)
                .group(if index < 2 { "Recent" } else { "Library" })
        })
        .collect()
}

fn preview(index: usize) -> AnyView {
    let track = &TRACKS[index];
    view! {
        <div flex col gap=Space::X1 p=Space::X3>
            <text label primary>{track.title}</text>
            <muted_text>{format!("By {}. {}.", track.artist, track.length)}</muted_text>
        </div>
    }
    .into_any()
}

fn picker_list_playground(controls: Controls) -> impl View {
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
                chosen.set(format!("Chose {}", TRACKS[index].title));
                report.call();
            })
            .w(CARD_WIDTH)
    });
    with_status(list, "chosen", chosen)
}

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

fn fuzzy_filter_playground(_: Controls) -> impl View {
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
        <div flex col gap=Space::X3 w=CARD_WIDTH>
            <search_field value=query placeholder="Filter, best match first" test_id="query"/>
            <dynamic>{matches()}</dynamic>
        </div>
    }
}

const DETAILS_WIDTH: f32 = 240.0;

fn popover_playground(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let placement = controls.choice("placement", Placement::ALL, Placement::Below);
    let material = controls.choice("material", MATERIALS, Material::SeaGlass);
    dynamic(move || {
        let trigger = button("Details")
            .variant(ButtonVariant::Secondary)
            .test_id("open");
        popover(open, trigger, || {
            view! {
                <div flex col gap=Space::X1 p=Space::X3 w=DETAILS_WIDTH>
                    <text label primary>"Soft Machinery"</text>
                    <div test_id="popover-body"><muted_text>"Ines Okafor. 11 tracks, 43 minutes."</muted_text></div>
                </div>
            }
        })
        .placement(placement.get())
        .material(material.get())
        .access_label("Album details")
    })
}

fn tooltip_playground(controls: Controls) -> impl View {
    let label = controls.text("label", "Copy link");
    let shortcut = controls.bool("shortcut", true);
    let delay = controls.number("delay", 0.5, 0.0..=2.0);
    dynamic(move || {
        let trigger = icon_button(IconName::Copy, "Copy link".to_owned()).test_id("hinted");
        tooltip(trigger, move || label.get())
            .delay(Duration::from_secs_f32(delay.get()))
            .content(move || {
                view! {
                    <div test_id="tooltip-body"><text small primary no_wrap>{move || label.get()}</text></div>
                }
            })
            .when(shortcut.get(), |hint| hint.shortcut("secondary-c"))
    })
}

fn hover_card_playground(controls: Controls) -> impl View {
    let pinned = controls.bool("open", true);
    let placement = controls.choice("placement", Placement::ALL, Placement::Below);
    let material = controls.choice("material", MATERIALS, Material::SeaGlass);
    let (spot, hovered) = (anchor(), signal(false));
    let card = dynamic(move || {
        hover_card(
            move || pinned.get() || hovered.get(),
            move || spot.bounds(),
            profile,
        )
        .placement(placement.get())
        .material(material.get())
    });
    div().child(mention(spot, hovered)).child(card)
}

fn mention(spot: Anchor, hovered: Signal<bool>) -> impl View {
    view! {
        <div flex items_center gap=Space::X1>
            <text body primary>"Produced by"</text>
            <div test_id="mention" anchor=spot on_hover={move |inside| hovered.set(inside)}>
                <text body color=Ink::Accent>"@ines"</text>
            </div>
        </div>
    }
}

fn profile() -> impl View {
    view! {
        <div flex col gap=Space::X3 p=Space::X4 w=CARD_WIDTH test_id="profile-card">
            <div flex items_center gap=Space::X3>
                {avatar(PEOPLE[0].to_owned()).avatar_size(AvatarSize::Large)}
                <div flex col>
                    <text label primary>{PEOPLE[0]}</text>
                    <text small secondary>"@ines"</text>
                </div>
            </div>
            <muted_text>"Producer in Lagos. Makes slow records about fast cities."</muted_text>
        </div>
    }
}

fn sheet_playground(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let detents = controls.choice(
        "detents",
        [
            vec![Detent::Content],
            vec![Detent::Medium],
            vec![Detent::Large],
            vec![Detent::Medium, Detent::Large],
        ],
        vec![Detent::Content],
    );
    let sheet = dynamic(move || {
        sheet(open, move || sleep_timer(open))
            .detents(detents.get())
            .test_id("sheet")
    });
    div()
        .child(opener("Sleep timer", open).icon(IconName::Timer))
        .child(sheet)
}

fn sleep_timer(open: Signal<bool>) -> impl View {
    let option = |label: &'static str, id: &'static str| {
        view! {
            <list_row test_id=id on_click={move || open.set(false)}>
                <text body primary flex_1>{label}</text>
            </list_row>
        }
    };
    view! {
        <div flex col gap=Space::X4 px=Space::X4 pb=Space::X4>
            <div flex col gap=Space::X1>
                <text heading primary>"Sleep timer"</text>
                <muted_text>"Playback stops and fades out when the timer ends."</muted_text>
            </div>
            <div flex col>
                {option("15 minutes", "fifteen")}
                {option("30 minutes", "thirty")}
                {option("End of track", "track")}
            </div>
            <button label="Done" test_id="done" variant=ButtonVariant::Primary
                 on_click={move || open.set(false)}/>
        </div>
    }
}

fn transient_playground(controls: Controls) -> impl View {
    let hold = controls.number("hold", 2.0, 0.5..=5.0);
    dynamic(move || {
        let shown = transient(Hold::seconds(hold.get()));
        shown.flash("Link copied");
        let copy = button("Copy link")
            .icon(IconName::Copy)
            .variant(ButtonVariant::Secondary)
            .test_id("link")
            .on_click(move || shown.flash("Link copied"));
        view! {
            <div flex col items_center gap=Space::X3>
                {copy}
                <div flex items_center justify_center h=GROUP_HEIGHT>
                    {shown.each(|label| view! {
                        <div test_id="flash" flex items_center gap=Space::X2 px=Space::X3 py=Space::X1
                             rounded=Radius::Control material=Material::SeaGlass>
                            {Icon::new(IconName::Check, Ink::Positive)}
                            <div test_id="flash-label"><text label primary no_wrap>{label}</text></div>
                        </div>
                    })}
                </div>
            </div>
        }
    })
}
