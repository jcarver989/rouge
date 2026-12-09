use crate::components::{empty_state, icon_button};
use crate::icon::IconName;
use crate::page_chrome::{Chromed, Morph, PageChrome, Screen, full_screen};
use crate::style::UiStyle;
use crate::tokens::{HAIRLINE, Radius, TINT_ALPHA};
use crate::typography::UiStyles;
use crate::util::{TestId, by_touch};
use rouge_core::{
    Anchor, BoxShadow, BuildCx, Corners, Cursor, DelegateStyle, Fill, FocusHandle, IntoProp, Key,
    Prop, Role, Size, StyleDelta, Styled, Theme, View, anchor, component, div, focus_handle, text,
    view,
};
use rouge_reactive::{Callback, effect, memo, untrack};
use rouge_webview::{WebPage, WebView, exclusive_group, web_view};

pub struct WebCard {
    page: WebPage,
    chrome: PageChrome,
    page_size: Size,
    fill: bool,
    focus: Option<FocusHandle>,
    awake: Prop<bool>,
    on_expand: Option<Callback>,
    style: StyleDelta,
}

#[component]
pub fn web_card(page: WebPage, #[prop(into)] name: String) -> WebCard {
    WebCard {
        page,
        chrome: PageChrome::new(Prop::Static(vec![page]), name),
        page_size: PAGE,
        fill: false,
        focus: None,
        awake: Prop::Static(false),
        on_expand: None,
        style: StyleDelta::default(),
    }
}

impl WebCard {
    pub fn page_size(mut self, width: f32, height: f32) -> Self {
        self.page_size = Size::new(width, height);
        self
    }

    pub fn fill_height(mut self) -> Self {
        self.fill = true;
        self
    }

    pub fn track_focus(mut self, focus: FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }

    pub fn awake<T>(mut self, awake: impl IntoProp<bool, T>) -> Self {
        self.awake = awake.into_prop();
        self
    }

    pub fn on_open(mut self, on_open: impl Into<Callback>) -> Self {
        self.chrome.open = on_open.into();
        self
    }

    pub fn on_expand(mut self, on_expand: impl Into<Callback>) -> Self {
        self.on_expand = Some(on_expand.into());
        self
    }

    pub fn present_full_screen<T>(
        self,
        open: impl IntoProp<bool, T>,
        source: Anchor,
        on_close: impl Into<Callback>,
    ) -> impl View {
        let morph = Morph::new().on_leave(on_close.into());
        let open = open.into_prop();
        let hint = by_touch("Tap", "Click");
        effect(move || {
            let open = open.get();
            untrack(|| {
                if open {
                    morph.expand();
                } else {
                    morph.collapse();
                }
            });
        });
        let status = self.chrome.status(move || format!("{hint} to interact"));
        let body = page_body(
            self.page,
            self.chrome.name.clone(),
            self.style.test_id.clone(),
        );
        full_screen(self.chrome, source, status, morph, self.style.test_id, body)
    }
}

impl Chromed for WebCard {
    fn chrome(&mut self) -> &mut PageChrome {
        &mut self.chrome
    }
}

impl DelegateStyle for WebCard {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl View for WebCard {
    fn build(self, cx: &mut BuildCx<'_>) {
        let (page, header) = (self.page, self.chrome);
        let on_expand = self.on_expand;
        let focus = on_expand
            .is_none()
            .then(|| self.focus.unwrap_or_else(focus_handle));
        let held = self.awake;
        let held = memo(move || held.get());
        let focused = move || focus.is_some_and(|focus| focus.is_focused());
        let awake = move || focused() || held.get();
        let unavailable = page.error().is_some();
        let hint = by_touch("Tap", "Click");
        let status = header.status(move || {
            if on_expand.is_some() {
                format!("{hint} to open")
            } else if focused() {
                format!("{hint} outside to return")
            } else {
                format!("{hint} to interact")
            }
        });
        let (page_size, fill) = (self.page_size, self.fill);
        let home = anchor();
        let card = anchor();
        let fitted = move || {
            let fitted = home.size().width / page_size.width;
            if fitted > 0.0 { fitted } else { 1.0 }
        };
        let inner = UiStyle::current().radii.px(Radius::Panel) - HAIRLINE;
        let preview_label = format!("{} preview", header.name);
        let morph = on_expand.is_none().then(Morph::new);
        let (expand, expand_label) = match (on_expand, morph) {
            (Some(callback), _) => (callback, "Expand"),
            (None, morph) => (
                Callback::from(move || {
                    if let Some(morph) = morph {
                        morph.expand();
                    }
                }),
                "Full screen",
            ),
        };
        let screen = morph.map(|morph| {
            let body = page_body(page, header.name.clone(), self.style.test_id.clone());
            let id = self.style.test_id.clone();
            full_screen(header.clone(), card, status.clone(), morph, id, body)
        });
        let status = view! { <text small muted truncate test_id?=self.style.test_id.part("status")>{status}</text> };
        let expand = view! {
            <icon_button icon=IconName::Maximize label=expand_label on_click=expand disabled=unavailable
                 test_id?=self.style.test_id.part("expand")/>
        };
        let bottom = if header.footer.is_some() { 0.0 } else { inner };
        let foot = header.foot(self.style.test_id.part("footer"));
        let header = header.bar(status, expand, &self.style.test_id);
        let corners = Corners {
            top_left: 0.0,
            top_right: 0.0,
            bottom_right: bottom,
            bottom_left: bottom,
        };
        let expands = on_expand.filter(|_| !unavailable);
        let viewport = view! {
            <div relative w_full bg=Role::Canvas anchor=home
                 when:flex_1=fill when:min_h=(fill, 0.0)
                 when:flex_none={!fill} when:aspect_ratio=(!fill, page_size.width / page_size.height)
                 cursor={move || (!awake() && !unavailable).then_some(Cursor::Pointer)}
                 on_key_down={move |event| {
                     if event.key == Key::Escape
                         && let Some(focus) = focus.filter(FocusHandle::is_focused)
                     {
                         event.stop_propagation();
                         focus.blur();
                     }
                 }}
                 when:on_click=(expands.is_some(), move |_| expands.unwrap_or_default().call())
                 test_id?=self.style.test_id.part("viewport")>
                <web_view page absolute inset=0.0 rounded=corners
                     interactive=awake page_zoom=fitted
                     page_opacity={move || morph.map_or(1.0, |morph| morph.fade.get())}
                     track_focus?=focus access_label=preview_label
                     fallback={|error| view! {
                         <div size_full flex items_center justify_center>
                             <empty_state icon=IconName::Unplug title="No web view here" detail={error.to_string()}/>
                         </div>
                     }}
                     test_id?=self.style.test_id.part("page")/>
            </div>
        };

        let theme = Theme::current();
        let ring = move || {
            let alpha = if focused() { TINT_ALPHA / 2.0 } else { 0.0 };
            let color = theme.resolve(Fill::Role(Role::Text)).with_alpha(alpha);
            BoxShadow::new(0.0, 0.0, 0.0, color).spread(3.0)
        };
        let border = move || {
            if focused() {
                Role::TextMuted
            } else {
                Role::BorderSubtle
            }
        };
        let lifted = move || morph.is_some_and(|morph| morph.shown.get());
        let root = view! {
            <div flex col min_w=0.0 rounded=Radius::Panel border=HAIRLINE border_color=border
                 bg=Role::Surface shadow=ring overflow_hidden anchor=card
                 opacity={move || if lifted() { 0.0 } else { 1.0 }}>
                {header}
                {viewport}
                {foot}
                {screen}
            </div>
        };
        self.style.apply(root).build(cx);
    }
}

fn page_body(page: WebPage, name: String, id: Option<Prop<String>>) -> impl Fn(Screen) -> WebView {
    let group = exclusive_group();
    move |screen| {
        view! {
            <web_view page exclusive=group absolute left=0.0 top=0.0
                 w={move || screen.width()} h={move || screen.height()}
                 page_opacity={move || screen.opacity()}
                 access_label={name.clone()} test_id?=id.part("screen-page")/>
        }
    }
}

const PAGE: Size = Size::new(960.0, 600.0);
