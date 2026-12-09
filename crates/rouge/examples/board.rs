use rouge::prelude::*;
use rouge::webview::{WebContent, web_page};
use rouge::widgets::tokens::Space;
use rouge::widgets::{Artboard, Chromed, IconName, board, icon_button};
use rouge::{App, AppError, WindowOptions};

fn main() -> Result<(), AppError> {
    let options = WindowOptions::default()
        .title("Rouge • Artboards")
        .size(1280.0, 820.0);
    App::new().window(options, review).run()
}

fn review() -> impl View {
    let pricing = || web_page(WebContent::html(include_str!("shared/artifact.html")));
    let artboards = vec![
        Artboard::new("monthly", "Monthly", pricing()),
        Artboard::new("yearly", "Yearly", pricing()),
    ];
    let reveal = signal(None);
    let yearly = move || {
        view! { <icon_button icon=IconName::Search label="Show yearly" on_click={move || reveal.set(Some("yearly".into()))}/> }
    };
    let hint = || {
        text(
            "Click a page and switch to yearly pricing. Pan, zoom or go full screen, then return to it.",
        )
    };
    view! {
        <div size_full flex col p=Space::X4 bg=Ground::Canvas>
            <board artboards name="pricing review" icon=IconName::FileText tag="2 pages"
                 action=yearly footer=hint reveal=reveal flex_1 min_h=0.0/>
        </div>
    }
}
