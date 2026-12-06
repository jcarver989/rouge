use rouge::core::{Styled, View, div, dynamic, pct, text, view};
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{AvatarSize, UiStyles, avatar, muted_text, skeleton};
use rouge_stories::{Controls, Stories};

const WIDTH: f32 = 280.0;
const LINE_WIDTHS: [f32; 4] = [100.0, 92.0, 84.0, 60.0];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Feedback/Skeleton", playground)
        .states(["loaded", "avatar"])
}

fn lines(count: usize) -> impl View {
    let lines = (0..count).map(|line| {
        let width = if line + 1 == count && count > 1 {
            LINE_WIDTHS[3]
        } else {
            LINE_WIDTHS[line % 3]
        };
        skeleton().w(pct(width))
    });
    div().flex().col().gap(Space::X2).w_full().children(lines)
}

fn playground(controls: Controls) -> impl View {
    let loaded = controls.bool("loaded", false);
    let count = controls.number("lines", 3.0, 1.0..=6.0);
    let with_avatar = controls.bool("avatar", true);
    dynamic(move || {
        let face = with_avatar.get().then(|| {
            if loaded.get() {
                avatar("Ines Okafor".to_owned())
                    .avatar_size(AvatarSize::Large)
                    .into_any()
            } else {
                skeleton()
                    .size(AvatarSize::Large.px())
                    .flex_none()
                    .rounded(Radius::Full)
                    .into_any()
            }
        });
        let body = if loaded.get() {
            view! {
                <div flex col gap=Space::X1 flex_1 min_w=0.0>
                    <text label primary>"Ines Okafor"</text>
                    <muted_text>"Producer in Lagos. Makes slow records about fast cities, mostly at night."</muted_text>
                </div>
            }
        } else {
            view! {
                <div flex col gap=Space::X1 flex_1 min_w=0.0>
                    {lines(count.get().round() as usize)}
                </div>
            }
        };
        view! {
            <div flex items_start gap=Space::X3 w=WIDTH>
                {face}
                {body}
            </div>
        }
    })
}
