use crate::fixtures::Length;
use crate::fixtures::landscape;
use crate::support::frame;
use rouge::core::{Div, ImageSource, Styled, View, div, dynamic, text, view};
use rouge::reactive::signal;
use rouge::widgets::tokens::{CARD_WIDTH, MODAL_WIDTH_COMPACT, Space, THUMBNAIL_SIZE_SMALL};
use rouge::widgets::{IconName, UiStyles, file_card, file_chip, lightbox, thumbnail};
use rouge_stories::{Controls, Stories};

const KINDS: [(IconName, &str); 4] = [
    (IconName::FileText, "Text"),
    (IconName::Image, "Image"),
    (IconName::FileDiff, "Patch"),
    (IconName::Code, "Code"),
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Collections/File chip", chip_playground)
        .states(["name", "kind", "removable"])
        .story("Collections/File card", card_playground)
        .states(["kind", "downloadable"])
        .story("Collections/Thumbnail", thumbnail_states)
        .story("Collections/Lightbox", gallery)
}

fn chip_playground(controls: Controls) -> impl View {
    let name = controls.choice("name", Length::ALL, Length::Short);
    let kind = controls.choice("kind", KINDS.map(|(_, kind)| kind), "Image");
    let removable = controls.bool("removable", true);
    let click = controls.action("click");
    let remove = controls.action("remove");
    dynamic(move || {
        let icon = icon_of(kind.get());
        let name = name.get().of("frame-01.png");
        if removable.get() {
            view! { <file_chip icon name on_click=click on_remove=remove test_id="chip"/> }
        } else {
            view! { <file_chip icon name on_click=click test_id="chip"/> }
        }
    })
}

fn card_playground(controls: Controls) -> impl View {
    let name = controls.text("name", "chat-tokens.patch");
    let detail = controls.text("detail", "Patch · 4.1 KB");
    let kind = controls.choice("kind", KINDS.map(|(_, kind)| kind), "Patch");
    let downloadable = controls.bool("downloadable", true);
    let open = controls.action("open");
    let download = controls.action("download");
    dynamic(move || {
        let (icon, name) = (icon_of(kind.get()), name.get());
        let detail = Some(detail.get()).filter(|detail| !detail.is_empty());
        let card = if downloadable.get() {
            view! { <file_card icon name detail?=detail on_click=open on_download=download test_id="card"/> }
        } else {
            view! { <file_card icon name detail?=detail on_click=open test_id="card"/> }
        };
        frame(CARD_WIDTH + 2.0 * Space::X4.px()).child(card)
    })
}

fn thumbnail_states(controls: Controls) -> impl View {
    let open = controls.action("open");
    let sizes = [
        (Some(THUMBNAIL_SIZE_SMALL), "Small"),
        (None, "Default"),
        (Some(128.0), "Custom side"),
    ]
    .map(|(side, label)| {
        let picture = landscape(1).map(|source| {
            view! { <thumbnail source side?=side name="Hills at dusk" on_click=open/> }
        });
        view! {
            <div flex col items_center gap=Space::X2>
                {picture}
                <text caption muted>{label}</text>
            </div>
        }
    });
    let counted = [0, 3, 24].map(|more| {
        landscape(more).map(|source| {
            view! { <thumbnail source more name="Photo" on_click=open/> }
        })
    });
    frame(MODAL_WIDTH_COMPACT)
        .gap(Space::X6)
        .child(labelled("Sizes", wrap(sizes)))
        .child(labelled("Counting what is hidden", wrap(counted)))
}

fn gallery(controls: Controls) -> impl View {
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

fn icon_of(kind: &str) -> IconName {
    KINDS
        .iter()
        .find(|(_, name)| *name == kind)
        .map_or(IconName::File, |(icon, _)| *icon)
}

fn labelled(label: &'static str, content: impl View) -> Div {
    view! {
        <div flex col gap=Space::X2>
            <text label secondary>{label}</text>
            {content}
        </div>
    }
}

fn wrap<T: View>(items: impl IntoIterator<Item = T>) -> Div {
    view! { <div flex flex_wrap items_end gap=Space::X2>{..items}</div> }
}
