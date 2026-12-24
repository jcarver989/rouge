use crate::components::{ControlSize, rippled_on};
use crate::icon::{Icon, IconName};
use crate::tokens::{DISABLED_OPACITY, ICON_SIZE, Pace, Radius, Space};
use crate::typography::TITLE;
use crate::typography::UiStyles;
use crate::util::{focus_ring, hit_box};
use rouge_core::{
    AnyView, BuildCx, Color, Div, Ground, Ink, Prop, StyleDelta, Styled, View, component, div,
    scroll, show, text, view,
};
use rouge_reactive::Callback;

#[component]
pub struct Chip {
    label: String,
    icon: Option<IconName>,
    glyph: Option<String>,
    leading: Option<AnyView>,
    #[prop(default)]
    count: Prop<usize>,
    #[prop(default = ControlSize::Medium)]
    control_size: ControlSize,
    #[prop(default)]
    selected: Prop<bool>,
    #[prop(default)]
    disabled: Prop<bool>,
    #[prop(default = true)]
    ripple: bool,
    #[prop(default)]
    on_click: Callback,
    style: StyleDelta,
}

impl View for Chip {
    fn build(self, cx: &mut BuildCx<'_>) {
        let (on_click, count) = (self.on_click, self.count);
        let count = (!matches!(count, Prop::Static(0))).then(|| {
            let shown = count.clone();
            show(
                move || shown.get() > 0,
                move || view! { <text caption no_wrap>{count.clone().map(|n| n.to_string())}</text> },
            )
        });
        let (height, inset) = match self.control_size {
            ControlSize::Small => ControlSize::Small.metrics(),
            ControlSize::Medium | ControlSize::Large => ControlSize::Medium.metrics(),
        };
        let has_glyph = self.glyph.is_some();
        let glyph = self.glyph.map(|glyph| {
            text(glyph)
                .no_wrap()
                .text_size(ICON_SIZE)
                .line_height(TITLE.line_height * TITLE.size / ICON_SIZE)
        });
        let label = (!self.label.is_empty())
            .then(|| view! { <text label no_wrap>{self.label.clone()}</text> });
        let face = view! {
            <div flex flex_none items_center gap=Space::X1 h=height px=inset rounded=Radius::Control border=1.0
                 border_color=Ink::Border text_color=Ink::Secondary>
                {self.icon.map(Icon::inherit)}
                {self.leading}
                {glyph}
                {label}
                {count}
            </div>
        }
        .touch(|style| style.h(HEIGHT_TOUCH))
        .hover(|style| style.bg(Ground::SurfaceHover));
        let face = if matches!(self.selected, Prop::Static(false)) {
            face
        } else {
            face.selected(move |style| {
                if has_glyph {
                    style
                        .bg(Ground::AccentTint)
                        .border_color(Ink::Accent)
                        .text_color(Ink::Accent)
                } else {
                    style
                        .bg(Ground::Accent)
                        .border_color(Color::TRANSPARENT)
                        .text_color(Ink::Text)
                }
            })
            .is_selected(self.selected)
        }
        .transition(Pace::Press);
        let face = if self.ripple {
            rippled_on(face, &self.style, Radius::Control)
        } else {
            face
        };
        let root = focus_ring(hit_box(face))
            .disabled(|style| style.opacity(DISABLED_OPACITY))
            .enabled(self.disabled.map(|off| !off))
            .on_activate(move || on_click.call());
        self.style.apply(root).build(cx);
    }
}

#[component]
pub fn chip_row() -> Div {
    scroll().flex().flex_none().items_center().gap(Space::X2)
}

const HEIGHT_TOUCH: f32 = 32.0;
