use rouge::core::{Styled, View, div, dynamic, view};
use rouge::widgets::breadcrumb;
use rouge_stories::{Controls, Stories};

const TRAIL: [&str; 4] = ["Home", "Projects", "Rouge", "Docs"];
const DEPTHS: [usize; 4] = [0, 1, 2, 3];
const WIDTH: f32 = 360.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Navigation/Breadcrumb", playground)
        .states(["links"])
}

fn playground(controls: Controls) -> impl View {
    let depth = controls.choice("links", DEPTHS, 2);
    let current = controls.text("current", "Guides");
    let width = controls.number("width", WIDTH, 120.0..=WIDTH);
    let visit = controls.action("visit");
    let path = dynamic(move || {
        let links = TRAIL[..depth.get()]
            .iter()
            .fold(breadcrumb(), |crumbs, label| crumbs.link(*label, visit));
        let shown = current.get();
        let crumbs = if shown.is_empty() {
            links
        } else {
            links.current(shown)
        };
        crumbs.test_id("path").min_w(0.0)
    });
    view! {
        <div flex w=width max_w=WIDTH overflow_hidden>{path}</div>
    }
}
