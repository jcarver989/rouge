use crate::components::{ControlSize, IconButton, icon_button, rippling};
use crate::icon::{Icon, IconName};
use crate::menu::context_menu;
use crate::tokens::{ICON_BUTTON_SIZE, ICON_SIZE_SMALL, Radius, Space};
use crate::typography::UiStyles;
use crate::util::{TestId, focus_ring};
use rouge_core::{
    AnyView, Apply, BuildCx, Color, DelegateStyle, Div, Ground, Ink, MenuItem, StyleDelta, Styled,
    Text, View, component, div, text, view,
};
use rouge_reactive::Callback;

struct Crumb {
    label: String,
    leading: Option<AnyView>,
    on_click: Option<Callback>,
}

pub struct Breadcrumb {
    crumbs: Vec<Crumb>,
    max_links: Option<usize>,
    style: StyleDelta,
}

#[component]
pub fn breadcrumb() -> Breadcrumb {
    Breadcrumb {
        crumbs: Vec::new(),
        max_links: None,
        style: StyleDelta::default(),
    }
}

impl Breadcrumb {
    pub fn link(mut self, label: impl Into<String>, on_click: impl Into<Callback>) -> Self {
        self.crumbs.push(Crumb {
            label: label.into(),
            leading: None,
            on_click: Some(on_click.into()),
        });
        self
    }

    pub fn current(mut self, label: impl Into<String>) -> Self {
        self.crumbs.retain(|crumb| crumb.on_click.is_some());
        self.crumbs.push(Crumb {
            label: label.into(),
            leading: None,
            on_click: None,
        });
        self
    }

    pub fn icon(self, icon: IconName) -> Self {
        self.leading(Icon::new(icon, Ink::Muted))
    }

    pub fn leading(mut self, leading: impl View) -> Self {
        if let Some(crumb) = self.crumbs.last_mut() {
            crumb.leading = Some(leading.into_any());
        }
        self
    }

    pub fn max_links(mut self, max_links: usize) -> Self {
        self.max_links = Some(max_links.max(1));
        self
    }
}

impl DelegateStyle for Breadcrumb {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl View for Breadcrumb {
    fn build(self, cx: &mut BuildCx<'_>) {
        let test_id = self.style.test_id.clone();
        let face = |leading: Option<AnyView>, label: Text| {
            view! {
                <div flex items_center gap=Space::X1 min_h=ICON_BUTTON_SIZE px=Space::X1 rounded=Radius::Inner
                     border=1.0 border_color=Color::TRANSPARENT>
                    {leading.map(|leading| view! { <div flex flex_none>{leading}</div> })}
                    {label}
                </div>
            }
        };
        let arrow = || Icon::new(IconName::ChevronRight, Ink::Muted).size(ICON_SIZE_SMALL);
        let (links, current): (Vec<_>, Vec<_>) =
            self.crumbs.into_iter().partition(|c| c.on_click.is_some());
        let count = links.len();
        let folded = match self.max_links {
            Some(max) if count > max => 1..count + 1 - max,
            _ => 0..0,
        };
        let (mut parts, mut hidden) = (Vec::new(), Vec::new());
        for (index, crumb) in links.into_iter().enumerate() {
            let on_click = crumb.on_click.unwrap_or_default();
            if folded.contains(&index) {
                hidden.push(MenuItem::callback(crumb.label, move || on_click.call()));
                if index + 1 == folded.end {
                    let more = icon_button(IconName::Ellipsis, "Show hidden levels".to_owned())
                        .control_size(ControlSize::Small)
                        .when_some(test_id.part("more"), IconButton::test_id);
                    let menu = context_menu(more, hidden.drain(..))
                        .dropdown()
                        .access_label("Hidden levels");
                    parts.extend([arrow().into_any(), menu.into_any()]);
                }
                continue;
            }
            if index > 0 {
                parts.push(arrow().into_any());
            }
            let label = view! { <text body truncate min_w=0.0>{crumb.label}</text> };
            let link = rippling(
                focus_ring(face(crumb.leading, label))
                    .flex_shrink(LINKS_SHRINK_FIRST)
                    .text_color(Ink::Muted)
                    .hover(|style| style.bg(Ground::SurfaceHover).text_color(Ink::Text))
                    .on_activate(move || on_click.call())
                    .when_some(test_id.part(format_args!("{index}")), Div::test_id),
                Radius::Inner,
            );
            parts.push(link.into_any());
        }
        if let Some(current) = current.into_iter().next() {
            if !parts.is_empty() {
                parts.push(arrow().into_any());
            }
            let label = view! { <text body weight=500.0 truncate min_w=0.0>{current.label}</text> };
            let here = face(current.leading, label)
                .min_w(0.0)
                .overflow_hidden()
                .text_color(Ink::Text)
                .when_some(test_id.part("current"), Div::test_id);
            parts.push(here.into_any());
        }
        let root = view! { <div flex items_center gap=Space::X1>{..parts}</div> };
        self.style.apply(root).build(cx);
    }
}

const LINKS_SHRINK_FIRST: f32 = 1000.0;
