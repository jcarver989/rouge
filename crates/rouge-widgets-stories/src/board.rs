use rouge::core::{Role, Styled, View, div, text, view};
use rouge::webview::{WebContent, WebPage, web_page};
use rouge::widgets::tokens::{HAIRLINE, Space};
use rouge::widgets::{Artboard, UiStyles, board};
use rouge_stories::{Controls, Stories};

const SCREENS: [(&str, &str, &str); 6] = [
    ("monthly", "Pricing · Monthly", "$24 a month"),
    ("yearly", "Pricing · Yearly", "$19 a month, billed yearly"),
    ("checkout", "Checkout", "Card details"),
    ("receipt", "Receipt", "Thanks for your order"),
    ("empty", "Empty cart", "Nothing here yet"),
    ("error", "Payment failed", "Try another card"),
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Content/Board", playground)
}

fn playground(controls: Controls) -> impl View {
    let count = controls.number("artboards", 3.0, 1.0..=6.0);
    let selected = controls.number("selected", 1.0, 0.0..=6.0);
    let pages = pages();
    let artboards = move || {
        let count = count.get().round() as usize;
        let selected = selected.get().round() as usize;
        artboards(&pages[..count], selected)
    };
    stage(unnamed(
        view! { <board artboards=artboards test_id="board" size_full/> },
    ))
}

fn unnamed(board: impl View) -> impl View {
    view! { <div flex col flex_1 min_h=0.0 access_hidden=true>{board}</div> }
}

fn stage(content: impl View) -> impl View {
    view! {
        <div flex col size_full>
            <div flex col flex_none gap=Space::X1 px=Space::X4 py=Space::X3 bg=Role::Chrome
                 border_b=HAIRLINE border_color=Role::BorderSubtle>
                <text title primary>"Checkout review"</text>
                <text small muted>"Drag to pan, pinch or scroll with Ctrl to zoom, click a page to use it."</text>
            </div>
            {content}
        </div>
    }
}

fn pages() -> Vec<WebPage> {
    SCREENS
        .iter()
        .map(|(_, name, line)| web_page(WebContent::html(screen(name, line))))
        .collect()
}

fn artboards(pages: &[WebPage], selected: usize) -> Vec<Artboard> {
    SCREENS
        .iter()
        .zip(pages)
        .enumerate()
        .map(|(index, ((key, name, _), page))| {
            Artboard::new(*key, *name, *page).selected(index + 1 == selected)
        })
        .collect()
}

fn screen(name: &str, line: &str) -> String {
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>:root {{ color-scheme: light dark; }} body {{ margin: 0; padding: 96px; font: 20px/1.5 system-ui, sans-serif; }} h1 {{ font-size: 64px; margin: 0 0 16px; }}</style></head><body><h1>{name}</h1><p>{line}</p></body></html>"
    )
}
