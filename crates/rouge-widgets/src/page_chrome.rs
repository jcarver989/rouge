use crate::components::icon_button;
use crate::icon::{Icon, IconName};
use crate::progress::spinner;
use crate::style::UiStyle;
use crate::tokens::{
    BAR_HEIGHT, HAIRLINE, ICON_SIZE, ICON_SIZE_SMALL, MotionScale, Radius, Space, TINT_ALPHA,
};
use crate::typography::UiStyles;
use crate::util::{SCRIM_BLUR, TestId};
use rouge_core::access::Role as AccessRole;
use rouge_core::{
    Anchor, AnyView, BackdropBlur, BoxShadow, Color, Corners, Div, Ease, Edges, Ground, Ink,
    IntoProp, Key, Motion, Prop, Rect, Size, Styled, Theme, Tween, View, anchor, div, motion,
    overlay, safe_area, show, text, view,
};
use rouge_reactive::{Callback, Signal, effect, memo, signal, spawn, untrack};
use rouge_webview::WebPage;
use std::f32::consts::PI;
use std::rc::Rc;

pub(crate) type Action = Rc<dyn Fn() -> AnyView>;

#[derive(Clone)]
pub struct PageChrome {
    pub(crate) pages: Prop<Vec<WebPage>>,
    pub(crate) name: String,
    pub(crate) icon: IconName,
    pub(crate) tag: Option<Prop<String>>,
    pub(crate) open: Callback,
    pub(crate) actions: Vec<Action>,
    toolbar: Option<Rc<dyn Fn(AnyView, bool) -> Div>>,
    pub(crate) footer: Option<Action>,
    footer_visible: Prop<bool>,
    pub(crate) dock: Option<Anchor>,
}

impl PageChrome {
    pub(crate) fn new(pages: Prop<Vec<WebPage>>, name: String) -> Self {
        PageChrome {
            pages,
            name,
            icon: IconName::Globe,
            tag: None,
            open: Callback::default(),
            actions: Vec::new(),
            toolbar: None,
            footer: None,
            footer_visible: Prop::Static(true),
            dock: None,
        }
    }

    pub(crate) fn foot(&self, id: Option<Prop<String>>) -> Option<impl View + use<>> {
        let visible = self.footer_visible.clone();
        self.footer
            .clone()
            .map(move |build| show(move || visible.get(), move || foot(build(), id.clone())))
    }

    pub(crate) fn status<T: Fn() -> String + Clone + 'static>(
        &self,
        hint: T,
    ) -> impl Fn() -> String + Clone + 'static + use<T> {
        let pages = self.pages.clone();
        move || {
            let pages = pages.get();
            let failure = pages
                .iter()
                .find_map(|page| page.state().with(|state| state.failure.clone()));
            if !pages.is_empty() && pages.iter().all(|page| page.error().is_some()) {
                "Unavailable here".to_owned()
            } else if let Some(reason) = failure {
                format!("Couldn't load: {reason}")
            } else if pages.iter().any(loading) {
                "Loading".to_owned()
            } else {
                hint()
            }
        }
    }

    pub(crate) fn bar(
        &self,
        status: impl View,
        toggle: impl View,
        id: &impl TestId,
        screen: bool,
    ) -> Div {
        if let Some(toolbar) = &self.toolbar {
            return toolbar(toggle.into_any(), screen)
                .flex_none()
                .border_b(HAIRLINE)
                .border_color(Ink::BorderSubtle);
        }
        let (pages, open) = (self.pages.clone(), self.open);
        let (busy, reload) = (pages.clone(), pages.clone());
        let unavailable = move || pages.get().iter().all(|page| page.error().is_some());
        view! {
            <div flex flex_none items_center gap=Space::X2 min_h=BAR_HEIGHT border_b=HAIRLINE
                 border_color=Ink::BorderSubtle pl=Space::X3 pr=Space::X2>
                {title(self.icon, self.name.clone(), self.tag.clone())}
                <div flex_1 min_w=0.0>{status}</div>
                <show when={move || busy.get().iter().any(loading)}>
                    <spinner size=ICON_SIZE_SMALL flex_none/>
                </show>
                {..self.actions.iter().map(|build| build()).collect::<Vec<_>>()}
                {toggle}
                <icon_button icon=IconName::RotateCw label="Reload"
                     on_click={move || reload.get().into_iter().for_each(WebPage::reload)}
                     disabled=unavailable test_id?=id.part("reload")/>
                {open.is_set().then(|| view! {
                    <icon_button icon=IconName::ExternalLink label="Open in the browser" on_click=open
                         test_id?=id.part("open")/>
                })}
            </div>
        }
    }
}

pub trait Chromed: Sized {
    fn chrome(&mut self) -> &mut PageChrome;

    fn icon(mut self, icon: IconName) -> Self {
        self.chrome().icon = icon;
        self
    }

    fn tag<T>(mut self, tag: impl IntoProp<String, T>) -> Self {
        self.chrome().tag = Some(tag.into_prop());
        self
    }

    fn toolbar(mut self, toolbar: impl Fn(AnyView, bool) -> Div + 'static) -> Self {
        self.chrome().toolbar = Some(Rc::new(toolbar));
        self
    }

    fn action<T: View>(mut self, action: impl Fn() -> T + 'static) -> Self {
        let action: Action = Rc::new(move || action().into_any());
        self.chrome().actions.push(action);
        self
    }

    fn footer_visible<T>(mut self, visible: impl IntoProp<bool, T>) -> Self {
        self.chrome().footer_visible = visible.into_prop();
        self
    }

    fn footer<T: View>(mut self, footer: impl Fn() -> T + 'static) -> Self {
        self.chrome().footer = Some(Rc::new(move || footer().into_any()));
        self
    }

    fn bottom_dock(mut self, dock: Anchor) -> Self {
        self.chrome().dock = Some(dock);
        self
    }
}

impl Chromed for PageChrome {
    fn chrome(&mut self) -> &mut PageChrome {
        self
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Morph {
    pub(crate) shown: Signal<bool>,
    pub(crate) fade: Motion,
    grown: Motion,
    turn: Signal<u64>,
    still: bool,
    on_leave: Callback,
}

impl Morph {
    pub(crate) fn new() -> Self {
        Morph {
            shown: signal(false),
            grown: motion(0.0),
            fade: motion(1.0),
            turn: signal(0),
            still: MotionScale::current() == MotionScale::None,
            on_leave: Callback::default(),
        }
    }

    pub(crate) fn presented<T>(
        open: impl IntoProp<bool, T>,
        on_close: impl Into<Callback>,
    ) -> Self {
        let morph = Morph {
            on_leave: on_close.into(),
            ..Morph::new()
        };
        let open = open.into_prop();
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
        morph
    }

    fn leave(self) {
        if self.on_leave.is_set() {
            self.on_leave.call();
        } else {
            self.collapse();
        }
    }

    fn landed(self) -> bool {
        self.shown.get() && self.grown.get() >= 1.0
    }

    pub(crate) fn expand(self) {
        let Some(current) = self.begin(true) else {
            return;
        };
        spawn(async move {
            if !self.shown.get_untracked() {
                if !self.fade.animate_to(0.0, FADE_OUT).await || !current() {
                    return;
                }
                self.shown.set(true);
            }
            if self.grown.animate_to(1.0, GROW).await && current() {
                self.fade.animate_to(1.0, FADE_IN);
            }
        });
    }

    pub(crate) fn collapse(self) {
        let Some(current) = self.begin(false) else {
            return;
        };
        spawn(async move {
            if self.shown.get_untracked() {
                if !self.fade.animate_to(0.0, FADE_OUT).await || !current() {
                    return;
                }
                if !self.grown.animate_to(0.0, SHRINK).await || !current() {
                    return;
                }
                self.shown.set(false);
            }
            self.fade.animate_to(1.0, FADE_IN);
        });
    }

    fn begin(self, expand: bool) -> Option<impl Fn() -> bool + 'static> {
        let turn = self.turn.get_untracked() + 1;
        self.turn.set(turn);
        if self.still {
            self.shown.set(expand);
            self.grown.set(f32::from(expand));
            self.fade.set(1.0);
            return None;
        }
        Some(move || self.turn.get_untracked() == turn)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Screen {
    area: Anchor,
    morph: Morph,
}

impl Screen {
    pub(crate) fn width(self) -> f32 {
        self.reveal(self.area.size().width)
    }

    pub(crate) fn height(self) -> f32 {
        self.reveal(self.area.size().height)
    }

    pub(crate) fn opacity(self) -> f32 {
        self.morph.fade.get()
    }

    fn reveal(self, length: f32) -> f32 {
        if self.morph.landed() { length } else { 0.0 }
    }
}

pub(crate) fn full_screen<T: View>(
    header: PageChrome,
    card: Anchor,
    status: impl Fn() -> String + Clone + 'static,
    morph: Morph,
    id: Option<Prop<String>>,
    body: impl Fn(Screen) -> T + 'static,
) -> impl View {
    let (grown, dock) = (morph.grown, header.dock);
    let leave = move || morph.leave();
    let (insets, theme) = (safe_area(), Theme::current());
    let radius = UiStyle::current().radii.px(Radius::Panel);
    let progress = move || grown.get().clamp(0.0, 1.0);
    let corners = move || Corners::all(radius * (1.0 - progress()));
    let border = move || {
        let color = theme.get().border_subtle;
        color.with_alpha(color.a * (1.0 - progress()))
    };
    let lift = move || {
        let lift = (PI * progress()).sin();
        BoxShadow::new(
            0.0,
            LIFT_Y * lift,
            LIFT_BLUR * lift,
            Color::BLACK.with_alpha(LIFT_ALPHA * lift),
        )
    };
    let inset = move |side: fn(Edges) -> f32| side(insets.get()) * progress();
    let screen = move || {
        let (window, area) = (anchor(), anchor());
        let layout = memo(move || {
            let bounds = window.bounds();
            let dock = dock.map_or(Rect::ZERO, |dock| dock.bounds().intersect(&bounds));
            let height = if dock.is_empty() {
                bounds.size.height
            } else {
                dock.origin.y - bounds.origin.y
            };
            (
                Rect {
                    size: Size::new(bounds.size.width, height),
                    ..bounds
                },
                bounds.around(&dock),
            )
        });
        let toward = move |from: Rect| {
            let target = layout.get().0;
            if window.bounds().is_empty() {
                from
            } else if from.is_empty() {
                target
            } else {
                between(from, target, grown.get())
            }
        };
        let frame = memo(move || toward(card.paint_region().frame));
        let clip = memo(move || toward(card.paint_region().bounds));
        let status = view! {
            <div min_w=0.0 opacity=grown.map(LEAVES, [1.0, 0.0])>
                <text small muted truncate>{status.clone()}</text>
            </div>
        };
        let swap = view! {
            <div relative flex_none>
                <div opacity=grown.map(ENTERS, [0.0, 1.0])>
                    <icon_button icon=IconName::Minimize label="Exit full screen" on_click=leave
                         test_id?=id.part("collapse")/>
                </div>
                <div absolute inset=0.0 flex items_center justify_center pass_through access_hidden=true
                     opacity=grown.map(LEAVES, [1.0, 0.0])>
                    {Icon::new(IconName::Maximize, Ink::Muted).size(ICON_SIZE)}
                </div>
            </div>
        };
        let content = body(Screen { area, morph });
        let bar = header.bar(status, swap, &id.part("screen"), true);
        view! {
                <div absolute inset=0.0 pass_through focus_scope focus_scope_with?=dock autofocus tab_index=-1 anchor=window
                     role=AccessRole::Dialog access_label={header.name.clone()}
                     on_key_down={move |event| {
                         if event.key == Key::Escape {
                             event.stop_propagation();
                             leave();
                         }
                     }}
                     test_id?=id.part("screen")>
                    {VEILS.into_iter().enumerate().map(|(index, fill)| {
                        let at = move || layout.get().1[index];
                        view! {
                            <div absolute bg=fill backdrop=BackdropBlur::new(SCRIM_BLUR)
                                 opacity=grown.map(SCRIM_RISES, [0.0, 1.0])
                                 left={move || at().origin.x} top={move || at().origin.y}
                                 w={move || at().size.width} h={move || at().size.height}/>
                        }
                    }).collect::<Vec<_>>()}
                    <div absolute rounded=corners bg=Ground::Surface shadow=lift
                         left={move || clip.get().origin.x} top={move || clip.get().origin.y}
                         w={move || clip.get().size.width} h={move || clip.get().size.height}/>
                    <div absolute overflow_hidden left={move || clip.get().origin.x} top={move || clip.get().origin.y}
                         w={move || clip.get().size.width} h={move || clip.get().size.height}>
                        <div absolute flex col overflow_hidden rounded=corners bg=Ground::Surface
                             border={move || HAIRLINE * (1.0 - progress())} border_color=border test_id?=id.part("screen-container")
                             left={move || frame.get().origin.x - clip.get().origin.x}
                             top={move || frame.get().origin.y - clip.get().origin.y}
                             w={move || frame.get().size.width} h={move || frame.get().size.height}
                             pt={move || inset(|edges| edges.top)} pr={move || inset(|edges| edges.right)}
                             pb={move || inset(|edges| edges.bottom)} pl={move || inset(|edges| edges.left)}>
                            {bar}
                            <div relative flex_1 min_h=0.0 bg=Ground::Canvas anchor=area
                                 test_id?=id.part("screen-placeholder")>
                                {content}
                            </div>
                            {header.foot(id.part("screen-footer"))}
                        </div>
                    </div>
                </div>
        }
    };
    view! { <overlay><show when={move || morph.shown.get()} children=screen/></overlay> }
}

fn loading(page: &WebPage) -> bool {
    page.state().with(|state| state.loading)
}

fn foot(content: AnyView, id: Option<Prop<String>>) -> Div {
    view! {
        <div flex flex_none items_center gap=Space::X2 min_h=FOOTER_HEIGHT border_t=HAIRLINE
             border_color=Ink::BorderSubtle px=Space::X3 small muted overflow_hidden
             test_id?=id>
            {content}
        </div>
    }
}

fn title(icon: IconName, name: String, label: Option<Prop<String>>) -> Div {
    view! {
        <div flex items_center gap=Space::X2 min_w=0.0>
            {Icon::new(icon, Ink::Secondary).size(ICON_SIZE_SMALL)}
            <text code small primary truncate>{name}</text>
            {label.map(tag)}
        </div>
    }
}

fn tag(tag: Prop<String>) -> Div {
    let theme = Theme::current();
    let tint = move || theme.get().text.with_alpha(TINT_ALPHA / 2.0);
    view! {
        <div flex_none px=Space::X1 rounded=Radius::Inner bg=tint>
            <text caption secondary no_wrap>{tag}</text>
        </div>
    }
}

fn between(from: Rect, to: Rect, progress: f32) -> Rect {
    if progress <= 0.0 {
        return from;
    }
    if progress >= 1.0 {
        return to;
    }
    let mix = |from: f32, to: f32| (from + (to - from) * progress).round();
    Rect::new(
        mix(from.origin.x, to.origin.x),
        mix(from.origin.y, to.origin.y),
        mix(from.size.width, to.size.width),
        mix(from.size.height, to.size.height),
    )
}

const FOOTER_HEIGHT: f32 = 36.0;
const LEAVES: [f32; 2] = [0.0, 0.3];
const ENTERS: [f32; 2] = [0.3, 0.9];
const SCRIM_RISES: [f32; 2] = [0.0, 0.5];
const VEILS: [Ground; 4] = [
    Ground::Scrim,
    Ground::Canvas,
    Ground::Canvas,
    Ground::Canvas,
];
const LIFT_Y: f32 = 12.0;
const LIFT_BLUR: f32 = 36.0;
const LIFT_ALPHA: f32 = 0.24;
const GROW: Tween = Tween::ms(300.0).ease(Ease::cubic_bezier(0.05, 0.7, 0.1, 1.0));
const SHRINK: Tween = Tween::ms(250.0).ease(Ease::cubic_bezier(0.2, 0.0, 0.0, 1.0));
const FADE_OUT: Tween = Tween::ms(90.0).ease(Ease::In);
const FADE_IN: Tween = Tween::ms(180.0).ease(Ease::Out);
