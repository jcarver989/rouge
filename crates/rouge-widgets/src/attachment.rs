use crate::components::{IconButton, activate, backdrop, icon_button};
use crate::icon::{Icon, IconName};
use crate::list_group::icon_tile;
use crate::material::{Material, MaterialExt};
use crate::tokens::{HAIRLINE, ICON_BUTTON_SIZE, ICON_SIZE_SMALL, Radius, Space, THUMBNAIL_SIZE};
use crate::typography::UiStyles;
use crate::util::{TestId, focus_ring};
use rouge_core::access;
use rouge_core::{
    Apply, Color, Cursor, Div, Fit, FocusPolicy, ImageSource, IntoProp, Role, Styled, View,
    component, div, dynamic, image, pct, text, view,
};
use rouge_reactive::{Callback, Signal};

#[component]
pub fn file_chip(
    icon: IconName,
    #[prop(into)] name: String,
    #[prop(into, default)] on_click: Callback,
    #[prop(into, default)] on_remove: Callback,
    #[prop(into)] test_id: Option<String>,
) -> Div {
    let remove = on_remove.is_set().then(|| {
        icon_button(IconName::X, format!("Remove {name}"))
            .icon_size(ICON_SIZE_SMALL)
            .on_click(on_remove)
            .mr(-Space::X2.px())
            .when_some(test_id.part("remove"), IconButton::test_id)
    });
    let root = view! {
        <div flex flex_none items_center gap=Space::X1 min_w=0.0 h=ICON_BUTTON_SIZE px=Space::X2
             rounded=Radius::Inner bg=Role::SurfaceSelected unselectable test_id?=test_id>
            {Icon::new(icon, Role::TextMuted).size(ICON_SIZE_SMALL)}
            <div min_w=0.0 overflow_hidden><text small secondary no_wrap>{name}</text></div>
            {remove}
        </div>
    };
    activate(root, on_click, FocusPolicy::Tab)
}

#[component]
pub fn file_card(
    icon: IconName,
    #[prop(into)] name: String,
    #[prop(into)] detail: Option<String>,
    #[prop(into, default)] on_click: Callback,
    #[prop(into, default)] on_download: Callback,
    #[prop(into)] test_id: Option<String>,
) -> Div {
    let download = on_download.is_set().then(|| {
        icon_button(IconName::Download, format!("Download {name}"))
            .on_click(on_download)
            .when_some(test_id.part("download"), IconButton::test_id)
    });
    let root = view! {
        <div flex items_center gap=Space::X3 w=FILE_CARD_WIDTH max_w=pct(100.0) py=Space::X2 pl=Space::X2
             pr=Space::X3 material=Material::Surface test_id?=test_id>
            {icon_tile(icon)}
            <div flex col flex_1 min_w=0.0 overflow_hidden>
                <text body_strong primary no_wrap>{name}</text>
                {detail.map(|detail| view! { <text caption muted no_wrap>{detail}</text> })}
            </div>
            {download}
        </div>
    };
    activate(root, on_click, FocusPolicy::Tab)
}

#[component]
pub fn thumbnail<T>(
    source: impl IntoProp<ImageSource, T>,
    side: Option<f32>,
    #[prop(default)] more: usize,
    #[prop(into)] name: Option<String>,
    #[prop(into, default)] on_click: Callback,
) -> Div {
    let more = (more > 0).then(|| {
        view! {
            <div absolute inset=0.0 flex items_center justify_center bg=Role::Scrim pass_through>
                <text title no_wrap color=Color::WHITE weight=600.0>{format!("+{more}")}</text>
            </div>
        }
    });
    let root = view! {
        <div relative flex_none size={side.unwrap_or(THUMBNAIL_SIZE)} rounded=Radius::Inner overflow_hidden
             border=HAIRLINE border_color=Role::Border when:cursor=(on_click.is_set(), Cursor::Pointer)
             role=access::Role::Image access_label={name.unwrap_or_else(|| "Image".to_owned())}>
            <image source=source fit=Fit::Cover size_full/>
            {more}
        </div>
    };
    activate(focus_ring(root), on_click, FocusPolicy::Tab)
}

#[component]
pub fn lightbox(shown: Signal<Option<ImageSource>>) -> impl View {
    dynamic(move || {
        let source = shown.get()?;
        let close = icon_button(IconName::X, "Close".to_owned())
            .on_click(move || shown.set(None))
            .test_id("lightbox-close");
        Some(
            backdrop()
                .on_dismiss(move || shown.set(None))
                .test_id("lightbox")
                .child(view! {
                    <div relative flex col items_end gap=Space::X2 max_w=pct(100.0) max_h=pct(100.0)>
                        <div flex material=Material::GlassControl>{close}</div>
                        <div flex min_h=0.0 rounded=Radius::Control overflow_hidden test_id="lightbox-image">
                            {image(source).fit(Fit::Contain).max_w(pct(100.0)).max_h(pct(100.0))}
                        </div>
                    </div>
                }),
        )
    })
}

const FILE_CARD_WIDTH: f32 = 280.0;
