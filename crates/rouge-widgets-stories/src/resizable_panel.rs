use rouge::core::{AnyView, Div, Role, Styled, View, div, dynamic, text, view};
use rouge::reactive::Signal;
use rouge::widgets::tokens::{CONTROL_HEIGHT_LARGE, Space};
use rouge::widgets::{
    Icon, IconName, ResizablePanel, Side, Slotted, UiStyles, list_row, panel_toggle,
    resizable_panel,
};
use rouge_stories::{Controls, Stories};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Divider {
    Border,
    Accent,
}

const SIDES: [Side; 4] = [Side::Left, Side::Right, Side::Top, Side::Bottom];
const DIVIDERS: [Divider; 2] = [Divider::Border, Divider::Accent];
const FILES: [&str; 4] = ["main.rs", "lib.rs", "tabs.rs", "pager.rs"];
const SIZE: f32 = 240.0;
const MIN: f32 = 160.0;
const MAX: f32 = 320.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Layout/Resizable panel", playground)
}

fn playground(controls: Controls) -> impl View {
    let edge = controls.choice("side", SIDES, Side::Left);
    let extent = controls.number("size", SIZE, 0.0..=480.0);
    let min = controls.number("min", MIN, 0.0..=320.0);
    let max = controls.number("max", MAX, 160.0..=480.0);
    let open = controls.bool("open", true);
    let divider = controls.choice("divider", DIVIDERS, Divider::Border);
    let resized = controls.action("resize");
    let reset = controls.action("reset");
    dynamic(move || {
        let side = edge.get();
        let panel = resizable_panel(side, extent)
            .min_size(min.get())
            .max_size(max.get())
            .reset_size(SIZE)
            .open(open)
            .divider_color(move || match divider.get() {
                Divider::Border => Role::Border,
                Divider::Accent => Role::Accent,
            })
            .on_resize(move |_| resized.call())
            .on_reset(move || reset.call())
            .bg(Role::Chrome)
            .child(files(side));
        arrange(side, panel, main("files", side, extent, open))
    })
}

fn arrange(side: Side, panel: ResizablePanel, main: Div) -> AnyView {
    let main = main.flex_1().min_w(0.0).min_h(0.0);
    let root = div().flex().size_full();
    match side {
        Side::Left => root.child(panel).child(main),
        Side::Right => root.child(main).child(panel),
        Side::Top => root.col().child(panel).child(main),
        Side::Bottom => root.col().child(main).child(panel),
    }
    .into_any()
}

fn main(id: &'static str, side: Side, extent: Signal<f32>, open: Signal<bool>) -> Div {
    let shown = move || if open.get() { "Shown" } else { "Hidden" };
    let measured = move || format!("{:.0} px", extent.get());
    view! {
        <div flex col>
            <div flex items_center gap=Space::X2 min_h=CONTROL_HEIGHT_LARGE px=Space::X2 py=Space::X1 border_b=1.0
                 border_color=Role::BorderSubtle>
                {panel_toggle(side, open, "files").test_id(format!("toggle-{id}"))}
                <text label primary>"Editor"</text>
            </div>
            <div flex col gap=Space::X2 p=Space::X4>
                <div flex gap=Space::X2>
                    <text small muted>"Panel"</text>
                    <text small secondary test_id={format!("{id}-state")}>{shown}</text>
                </div>
                <div flex gap=Space::X2>
                    <text small muted>"Size"</text>
                    <text small secondary test_id={format!("{id}-size")}>{measured}</text>
                </div>
                <text small muted>"Drag the divider to resize the panel, and double-click it to reset."</text>
            </div>
        </div>
    }
}

fn files(side: Side) -> Div {
    let rows = FILES.map(|name| {
        view! {
            <list_row leading={Icon::new(IconName::FileText, Role::TextMuted)}>
                <text label primary truncate>{name}</text>
            </list_row>
        }
    });
    let body = match side {
        Side::Left | Side::Right => div().flex().col(),
        Side::Top | Side::Bottom => div().flex().flex_wrap(),
    };
    view! {
        <div flex col size_full overflow_hidden>
            <div px=Space::X4 pt=Space::X3 pb=Space::X1><text caption muted>"Files"</text></div>
            {body.p(Space::X2).children(rows)}
        </div>
    }
}
