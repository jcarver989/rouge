use crate::fixtures::landscape;
use rouge::core::{Div, Styled, View, div, dynamic, view};
use rouge::widgets::link_preview;
use rouge::widgets::tokens::{PREVIEW_WIDTH, Space};
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Collections/Link preview", playground)
        .states(["picture"])
}

fn playground(controls: Controls) -> impl View {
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
        frame().child(view! {
            <link_preview site title summary?=summary picture?=picture on_click=click test_id="preview"/>
        })
    })
}

fn frame() -> Div {
    div()
        .flex()
        .col()
        .w_full()
        .max_w(PREVIEW_WIDTH)
        .p(Space::X4)
}
