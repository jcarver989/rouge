use crate::components::{Backdrop, IconButton, activate, backdrop, icon_button};
use crate::icon::{Icon, IconName};
use crate::list_group::icon_tile;
use crate::material::{Material, MaterialExt};
use crate::progress::spinner;
use crate::tokens::{
    CARD_WIDTH, CONTROL_HEIGHT_LARGE, HAIRLINE, ICON_BUTTON_SIZE, ICON_SIZE_SMALL, Radius, Space,
    THUMBNAIL_SIZE,
};
use crate::typography::UiStyles;
use crate::util::{TestId, focus_ring};
use rouge_core::access::Role as AccessRole;
use rouge_core::{
    Apply, Color, Cursor, Div, Fit, FocusPolicy, Ground, ImageSource, Ink, IntoProp, Key, KeyEvent,
    Prop, Styled, View, component, div, dynamic, image, pct, switch, text, view,
};
use rouge_reactive::{Callback, Signal};
use std::cell::RefCell;

#[component]
pub fn file_chip(
    icon: IconName,
    #[prop(into)] name: String,
    #[prop(into, default)] on_click: Callback,
    #[prop(into, default)] on_remove: Callback,
    #[prop(into)] test_id: Option<String>,
) -> Div {
    let test_id = test_id.map(Prop::Static);
    let remove = on_remove.is_set().then(|| {
        icon_button(IconName::X, format!("Remove {name}"))
            .icon_size(ICON_SIZE_SMALL)
            .on_click(on_remove)
            .mr(-Space::X2.px())
            .when_some(test_id.part("remove"), IconButton::test_id)
    });
    let root = view! {
        <div flex flex_none items_center gap=Space::X1 min_w=0.0 h=ICON_BUTTON_SIZE px=Space::X2
             rounded=Radius::Inner bg=Ground::SurfaceSelected border=HAIRLINE border_color=Color::TRANSPARENT
             unselectable test_id?=test_id>
            {Icon::new(icon, Ink::Muted).size(ICON_SIZE_SMALL)}
            <div min_w=0.0 overflow_hidden><text small secondary no_wrap>{name}</text></div>
            {remove}
        </div>
    };
    activate(focus_ring(root), on_click, FocusPolicy::Tab)
}

#[component]
pub fn file_card(
    icon: IconName,
    #[prop(into)] name: String,
    #[prop(into)] detail: Option<String>,
    #[prop(reactive)] state: Option<Prop<AttachmentState>>,
    #[prop(into, default)] on_click: Callback,
    #[prop(into, default)] on_download: Callback,
    #[prop(into, default)] on_remove: Callback,
    #[prop(into)] test_id: Option<String>,
) -> Div {
    let test_id = test_id.map(Prop::Static);
    let download = on_download.is_set().then(|| {
        icon_button(IconName::Download, format!("Download {name}"))
            .on_click(on_download)
            .when_some(test_id.part("download"), IconButton::test_id)
    });
    let remove = on_remove.is_set().then(|| {
        icon_button(IconName::X, format!("Remove {name}"))
            .on_click(on_remove)
            .when_some(test_id.part("remove"), IconButton::test_id)
    });
    let state = state.unwrap_or_default();
    let tile = switch(
        move || state.get(),
        move |state| match state {
            AttachmentState::Ready => icon_tile(icon).size(FILE_TILE).into_any(),
            AttachmentState::Busy => file_tile(spinner().color(Ink::Text)).into_any(),
            AttachmentState::Failed => {
                file_tile(Icon::new(IconName::TriangleAlert, Ink::Destructive)).into_any()
            }
        },
    );
    let clickable = on_click.is_set();
    let root = view! {
        <div flex items_center gap=Space::X3 w=CARD_WIDTH max_w=pct(100.0) h=CONTROL_HEIGHT_LARGE
             pl=Space::X1 pr=Space::X2 material=Material::Foam
             when:cursor=(clickable, Cursor::Pointer) test_id?=test_id>
            {tile}
            <div flex col flex_1 min_w=0.0 overflow_hidden>
                <text body_strong primary no_wrap>{name}</text>
                {detail.map(|detail| view! { <text caption muted no_wrap>{detail}</text> })}
            </div>
            {download}
            {remove}
        </div>
    };
    let root = if clickable {
        root.hover(|style| style.bg(Ground::SurfaceHover))
    } else {
        root
    };
    activate(focus_ring(root), on_click, FocusPolicy::Tab)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentState {
    #[default]
    Ready,
    Busy,
    Failed,
}

#[component]
pub fn thumbnail<T>(
    source: impl IntoProp<ImageSource, T>,
    side: Option<f32>,
    #[prop(default)] more: usize,
    #[prop(into)] name: Option<String>,
    #[prop(reactive)] state: Option<Prop<AttachmentState>>,
    #[prop(into, default)] on_click: Callback,
    #[prop(into, default)] on_remove: Callback,
    #[prop(into)] test_id: Option<String>,
) -> Div {
    let test_id = test_id.map(Prop::Static);
    let name = name.unwrap_or_else(|| "Image".to_owned());
    let veil = state.map(|state| {
        dynamic(move || {
            let mark = match state.get() {
                AttachmentState::Ready => return None,
                AttachmentState::Busy => spinner().color(Ink::Text).into_any(),
                AttachmentState::Failed => {
                    Icon::new(IconName::TriangleAlert, Ink::Destructive).into_any()
                }
            };
            Some(view! {
                <div absolute inset=0.0 flex items_center justify_center bg=Ground::Scrim pass_through>
                    {mark}
                </div>
            })
        })
    });
    let remove = on_remove.is_set().then(|| {
        let remove = icon_button(IconName::X, format!("Remove {name}"))
            .icon_size(ICON_SIZE_SMALL)
            .on_click(on_remove)
            .when_some(test_id.part("remove"), IconButton::test_id);
        view! {
            <div absolute top=Space::X1 right=Space::X1 flex rounded=Radius::Inner material=Material::Mist>
                {remove}
            </div>
        }
    });
    let more = (more > 0).then(|| {
        view! {
            <div absolute inset=0.0 flex items_center justify_center bg=Ground::Scrim pass_through>
                <text heading no_wrap color=Color::WHITE>{format!("+{more}")}</text>
            </div>
        }
    });
    let root = view! {
        <div relative flex_none size={side.unwrap_or(THUMBNAIL_SIZE)} rounded=Radius::Control overflow_hidden
             border=HAIRLINE border_color=Ink::Border bg=Ground::SurfaceSelected
             when:cursor=(on_click.is_set(), Cursor::Pointer)
             role=AccessRole::Image access_label=name test_id?=test_id>
            <image source=source fit=Fit::Cover size_full/>
            {more}
            {veil}
            {remove}
        </div>
    };
    activate(focus_ring(root), on_click, FocusPolicy::Tab)
}

#[component]
pub fn lightbox(
    shown: Signal<Option<ImageSource>>,
    #[prop(into, default)] on_previous: Callback,
    #[prop(into, default)] on_next: Callback,
    #[prop(into)] test_id: Option<String>,
) -> impl View {
    let id = test_id.clone().map(Prop::Static);
    build_media_lightbox(
        move || shown.with(Option::is_some),
        move || shown.set(None),
        on_previous,
        on_next,
        Callback::default(),
        test_id,
        move || {
            let last = RefCell::new(None);
            let picture = dynamic(move || {
                if let Some(source) = shown.get() {
                    last.replace(Some(source));
                }
                let source = last.borrow().clone()?;
                Some(
                    image(source)
                        .fit(Fit::Contain)
                        .max_w(pct(100.0))
                        .max_h(pct(100.0)),
                )
            });
            view! {
                <div flex max_w=pct(100.0) min_h=0.0 rounded=Radius::Panel overflow_hidden test_id?={id.part("image")}>
                    {picture}
                </div>
            }
        },
    )
}

pub fn build_media_lightbox<T: View>(
    open: impl Fn() -> bool + 'static,
    on_close: impl Into<Callback>,
    on_previous: Callback,
    on_next: Callback,
    on_download: Callback,
    test_id: Option<String>,
    children: impl Fn() -> T + 'static,
) -> impl View {
    let on_close = on_close.into();
    let test_id = test_id.map(Prop::Static);
    let id = test_id.clone();
    let content = move || {
        let close = icon_button(IconName::X, "Close".to_owned())
            .on_click(on_close)
            .when_some(id.part("close"), IconButton::test_id);
        let step = |icon, label: &str, on_step: Callback, part| {
            on_step.is_set().then(|| {
                icon_button(icon, label.to_owned())
                    .on_click(on_step)
                    .when_some(id.part(part), IconButton::test_id)
            })
        };
        let previous = step(IconName::ChevronLeft, "Previous", on_previous, "previous");
        let next = step(IconName::ChevronRight, "Next", on_next, "next");
        let on_key = move |event: &KeyEvent| {
            let on_step = match event.key {
                Key::ArrowLeft => on_previous,
                Key::ArrowRight => on_next,
                _ => return,
            };
            if on_step.is_set() {
                on_step.call();
                event.stop_propagation();
            }
        };
        let download = step(IconName::Download, "Download", on_download, "download");
        view! {
            <div relative flex col items_end gap=Space::X2 max_w=pct(100.0) max_h=pct(100.0)
                 on_key_down=on_key>
                <div flex material=Material::Mist>{download}{previous}{next}{close}</div>
                {children()}
            </div>
        }
    };
    backdrop(open, content)
        .on_dismiss(on_close)
        .when_some(test_id, Backdrop::test_id)
}

fn file_tile(mark: impl View) -> Div {
    view! { <div flex flex_none items_center justify_center size=FILE_TILE>{mark}</div> }
}

const FILE_TILE: f32 = CONTROL_HEIGHT_LARGE - 2.0 * Space::X1.px();
