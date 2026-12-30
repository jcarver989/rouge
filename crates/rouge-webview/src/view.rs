use crate::engine::{PageScale, Placement, WebEngine};
use crate::error::WebViewError;
use crate::page::WebPage;
use rouge_core::access::Role;
use rouge_core::{
    Anchor, AnyView, BuildCx, DelegateStyle, Div, FocusHandle, IntoProp, Prop, Rect, Size, Styled,
    View, anchor, component, device_scale, div, zoom,
};
use rouge_reactive::{memo, use_context};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

type Fallback = Box<dyn FnOnce(WebViewError) -> AnyView>;

pub struct WebView {
    div: Div,
    page: WebPage,
    interactive: Prop<bool>,
    page_zoom: Prop<f32>,
    page_size: Option<Prop<Size>>,
    page_opacity: Prop<f32>,
    exclusive: Option<ExclusiveGroup>,
    floating: bool,
    fallback: Option<Fallback>,
}

#[component]
pub fn web_view(page: WebPage) -> WebView {
    WebView {
        div: div().relative(),
        page,
        interactive: Prop::Static(true),
        page_zoom: Prop::Static(1.0),
        page_size: None,
        page_opacity: Prop::Static(1.0),
        exclusive: None,
        floating: false,
        fallback: None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExclusiveGroup(u64);

pub fn exclusive_group() -> ExclusiveGroup {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    ExclusiveGroup(NEXT.fetch_add(1, Ordering::Relaxed))
}

impl WebView {
    pub fn interactive<T>(mut self, interactive: impl IntoProp<bool, T>) -> Self {
        self.interactive = interactive.into_prop();
        self
    }

    pub fn page_zoom<T>(mut self, zoom: impl IntoProp<f32, T>) -> Self {
        self.page_zoom = zoom.into_prop();
        self
    }

    pub fn page_size<T>(mut self, size: impl IntoProp<Size, T>) -> Self {
        self.page_size = Some(size.into_prop());
        self
    }

    pub fn page_opacity<T>(mut self, opacity: impl IntoProp<f32, T>) -> Self {
        self.page_opacity = opacity.into_prop();
        self
    }

    pub fn exclusive(mut self, group: ExclusiveGroup) -> Self {
        self.exclusive = Some(group);
        self
    }

    pub fn floating(mut self) -> Self {
        self.floating = true;
        self
    }

    pub fn fallback<T: View>(mut self, view: impl FnOnce(WebViewError) -> T + 'static) -> Self {
        self.fallback = Some(Box::new(move |error| view(error).into_any()));
        self
    }

    pub fn track_focus(mut self, focus: FocusHandle) -> Self {
        self.div = self.div.focusable().track_focus(focus);
        self
    }

    pub fn access_label(mut self, label: impl Into<String>) -> Self {
        self.div = self.div.role(Role::Group).access_label(label.into());
        self
    }
}

impl DelegateStyle for WebView {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.div
    }
}

impl View for WebView {
    fn build(self, cx: &mut BuildCx<'_>) {
        let page = self.page;
        if let Some(error) = page.error() {
            self.div
                .child(self.fallback.map(|fallback| fallback(error)))
                .build(cx);
            return;
        }
        let region = anchor();
        let group = self.exclusive.map(|group| group.0);
        let scale = move || match &self.page_size {
            Some(size) => PageScale::Fit(size.get()),
            None => PageScale::Zoom(self.page_zoom.get()),
        };
        let presence = page.attach(
            group,
            self.floating,
            track_placement(region, scale, self.interactive, self.page_opacity),
        );
        let beneath = use_context::<Rc<dyn WebEngine>>().is_some_and(|engine| engine.beneath());
        self.div
            .anchor(region)
            .child(
                presence
                    .filter(|_| beneath)
                    .map(|presence| cutout(region, move || presence.get())),
            )
            .build(cx);
    }
}

pub(crate) fn cutout(region: Anchor, presence: impl Fn() -> f32 + 'static) -> Div {
    let corners = memo(move || region.paint_region().corners);
    div()
        .absolute()
        .inset(0.0)
        .rounded(move || corners.get())
        .opacity(presence)
        .cutout()
}

pub(crate) fn track_placement(
    region: Anchor,
    scale: impl Fn() -> PageScale + 'static,
    interactive: Prop<bool>,
    opacity: Prop<f32>,
) -> impl Fn() -> (Placement, Rect) {
    let (window_zoom, device_scale) = (zoom(), device_scale());
    move || {
        let paint = region.paint_region();
        if paint.behind_overlay() {
            return (Placement::default(), Rect::ZERO);
        }
        let opacity = opacity.get().clamp(0.0, 1.0);
        let mut placement = Placement::from_region(
            &paint,
            window_zoom.get(),
            device_scale.get(),
            scale(),
            interactive.get() && opacity == 1.0,
        );
        placement.opacity = opacity;
        let bounds = if placement.visible() {
            paint.bounds
        } else {
            Rect::ZERO
        };
        (placement, bounds)
    }
}
