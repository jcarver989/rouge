use crate::components::icon_button;
use crate::icon::IconName;
use crate::kbd::{kbd, key_hints};
use crate::page_chrome::{Chromed, Morph, PageChrome, Screen, full_screen};
use crate::popover::popover;
use crate::tokens::{BAR_HEIGHT, HAIRLINE, Radius, Space};
use crate::typography::UiStyles;
use crate::util::{TestId, by_touch};
use crate::web_card::PAGE;
use rouge_core::{
    Anchor, AnyView, BuildCx, Cursor, DelegateStyle, Div, DragPhase, FocusHandle, Ground, Ink,
    IntoProp, Key, KeyConvention, KeyEvent, Modifiers, Motion, Placement, Point, Prop, Rect, Size,
    StyleDelta, Styled, View, anchor, component, div, each, focus_handle, key_convention,
    modifiers, switch, text, view,
};
use rouge_reactive::{Callback, Memo, ReadSignal, Signal, effect, memo, signal, untrack, watch};
use rouge_webview::{ExclusiveGroup, WebPage, exclusive_group, web_view};

#[derive(Clone, Debug, PartialEq)]
pub struct Artboard {
    pub key: String,
    pub name: String,
    pub page: WebPage,
    focus: Option<FocusHandle>,
    awake: Option<ReadSignal<bool>>,
    selected: bool,
    anchor: Option<Anchor>,
}

impl Artboard {
    pub fn new(key: impl Into<String>, name: impl Into<String>, page: WebPage) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            page,
            focus: None,
            awake: None,
            selected: false,
            anchor: None,
        }
    }

    pub fn track_focus(mut self, focus: FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }

    pub fn awake(mut self, awake: ReadSignal<bool>) -> Self {
        self.awake = Some(awake);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = Some(anchor);
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub offset: Point,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            offset: Point::ZERO,
            zoom: 1.0,
        }
    }
}

impl Camera {
    pub const MIN_ZOOM: f32 = 0.02;
    pub const MAX_ZOOM: f32 = 4.0;

    pub fn to_screen(self, world: Rect) -> Rect {
        world.scale(self.zoom).translate(self.offset)
    }

    pub fn to_world(self, screen: Point) -> Point {
        let p = screen - self.offset;
        Point::new(p.x / self.zoom, p.y / self.zoom)
    }

    pub fn panned(self, by: Point) -> Self {
        Self {
            offset: self.offset + by,
            ..self
        }
    }

    pub fn zoomed(self, factor: f32, about: Point) -> Self {
        let zoom = (self.zoom * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        let world = self.to_world(about);
        Self {
            zoom,
            offset: about - Point::new(world.x * zoom, world.y * zoom),
        }
    }

    pub fn fitting(world: Rect, viewport: Size, margin: f32) -> Self {
        if world.is_empty() || viewport.width <= 0.0 || viewport.height <= 0.0 {
            return Self::default();
        }
        let fit = |room: f32, length| (room - 2.0 * margin).max(1.0) / length;
        let zoom = fit(viewport.width, world.size.width)
            .min(fit(viewport.height, world.size.height))
            .clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        Self {
            zoom,
            offset: Point::new(viewport.width / 2.0, viewport.height / 2.0)
                - world.scale(zoom).center(),
        }
    }
}

pub struct Board {
    artboards: Prop<Vec<Artboard>>,
    chrome: PageChrome,
    camera: Option<Signal<Option<Camera>>>,
    reveal: Option<Signal<Option<String>>>,
    selected: Option<Signal<Option<String>>>,
    single: Option<Signal<bool>>,
    style: StyleDelta,
}

#[component]
pub fn board<T>(artboards: impl IntoProp<Vec<Artboard>, T>, #[prop(into)] name: String) -> Board {
    let artboards = artboards.into_prop();
    let pages = artboards
        .clone()
        .map(|artboards| artboards.iter().map(|a| a.page).collect());
    Board {
        artboards,
        chrome: PageChrome::new(pages, name),
        camera: None,
        reveal: None,
        selected: None,
        single: None,
        style: StyleDelta::default(),
    }
}

impl Chromed for Board {
    fn chrome(&mut self) -> &mut PageChrome {
        &mut self.chrome
    }
}

impl DelegateStyle for Board {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl Board {
    pub fn single(mut self, single: Signal<bool>) -> Self {
        self.single = Some(single);
        self
    }

    pub fn camera(mut self, camera: Signal<Option<Camera>>) -> Self {
        self.camera = Some(camera);
        self
    }

    pub fn reveal(mut self, reveal: Signal<Option<String>>) -> Self {
        self.reveal = Some(reveal);
        self
    }

    pub fn selected(mut self, selected: Signal<Option<String>>) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn present_full_screen<T>(
        self,
        open: impl IntoProp<bool, T>,
        source: Anchor,
        on_close: impl Into<Callback>,
    ) -> impl View {
        let morph = Morph::presented(open, on_close);
        let placed = memo(move || arrange(self.artboards.get()));
        let selected = self.selected.unwrap_or_else(|| signal(None));
        let lifted = Stage::lifted(placed, selected, self.reveal, morph, self.single);
        lifted.screen(self.chrome, source, morph, self.style.test_id)
    }
}

impl View for Board {
    fn build(self, cx: &mut BuildCx<'_>) {
        let placed = memo(move || arrange(self.artboards.get()));
        let morph = Morph::new();
        let camera = self.camera.unwrap_or_else(|| signal(None));
        let selected = self.selected.unwrap_or_else(|| signal(None));
        let inline = Stage::new(placed, camera, selected, None, morph.fade, self.single);
        let lifted = Stage::lifted(placed, selected, self.reveal, morph, self.single);
        inline.follow(self.reveal, move || !morph.shown.get());
        let id = self.style.test_id.clone();
        let status = self.chrome.status(hint);
        let frame = anchor();
        let screen = lifted.screen(self.chrome.clone(), frame, morph, id.clone());
        let foot = self.chrome.foot(id.part("footer"));
        let status =
            view! { <text small muted truncate test_id?=id.part("status")>{status}</text> };
        let expand = view! {
            <icon_button icon=IconName::Maximize label="Full screen" on_click={move || morph.expand()}
                 test_id?=id.part("expand")/>
        };
        let bar = self.chrome.bar(status, expand, &id, false);
        let content = inline.content(id);
        let root = view! {
            <div flex col min_w=0.0 rounded=Radius::Panel border=HAIRLINE border_color=Ink::BorderSubtle
                 bg=Ground::Surface overflow_hidden anchor=frame
                 opacity={move || if morph.shown.get() { 0.0 } else { 1.0 }}>
                {bar}
                {content}
                {foot}
                {screen}
            </div>
        };
        self.style.apply(root).build(cx);
    }
}

fn hint() -> String {
    format!("{} a page to interact", by_touch("Tap", "Click"))
}

#[derive(Clone, Copy)]
struct Stage {
    placed: Memo<Vec<(Artboard, Rect)>>,
    camera: Signal<Option<Camera>>,
    selected: Signal<Option<String>>,
    single: Option<Signal<bool>>,
    shortcuts: Signal<bool>,
    group: Option<ExclusiveGroup>,
    fade: Motion,
    viewport: Anchor,
    focus: FocusHandle,
}

impl Stage {
    fn new(
        placed: Memo<Vec<(Artboard, Rect)>>,
        camera: Signal<Option<Camera>>,
        selected: Signal<Option<String>>,
        group: Option<ExclusiveGroup>,
        fade: Motion,
        single: Option<Signal<bool>>,
    ) -> Self {
        let stage = Stage {
            placed,
            camera,
            selected,
            single,
            shortcuts: signal(false),
            group,
            fade,
            viewport: anchor(),
            focus: focus_handle(),
        };
        effect(move || {
            let size = stage.viewport.size();
            if camera.with(Option::is_none)
                && shown(size)
                && !placed.with(|items| bounds(items)).is_empty()
            {
                stage.fit_all();
            }
        });
        watch(
            move || stage.viewport.size(),
            move |size, previous| {
                if let Some(previous) = previous.filter(|p| shown(**p) && shown(*size)) {
                    let by = Point::new(size.width - previous.width, size.height - previous.height);
                    camera.update(|c| *c = c.map(|c| c.panned(Point::new(by.x / 2.0, by.y / 2.0))));
                }
            },
        );
        stage
    }

    fn lifted(
        placed: Memo<Vec<(Artboard, Rect)>>,
        selected: Signal<Option<String>>,
        reveal: Option<Signal<Option<String>>>,
        morph: Morph,
        single: Option<Signal<bool>>,
    ) -> Self {
        let stage = Stage::new(
            placed,
            signal(None),
            selected,
            Some(exclusive_group()),
            morph.fade,
            single,
        );
        if single.is_none() {
            effect(move || {
                if !morph.shown.get() {
                    stage.camera.set(None);
                }
            });
        }
        stage.follow(reveal, move || morph.shown.get());
        stage
    }

    fn screen(
        self,
        chrome: PageChrome,
        source: Anchor,
        morph: Morph,
        id: Option<Prop<String>>,
    ) -> impl View {
        let (screen_id, status) = (id.part("screen"), chrome.status(hint));
        full_screen(chrome, source, status, morph, id, move |screen: Screen| {
            let content = self.content(screen_id.clone());
            view! {
                <div absolute left=0.0 top=0.0 flex col
                     w={move || screen.width()} h={move || screen.height()}>
                    {content}
                </div>
            }
        })
    }

    fn content(self, id: Option<Prop<String>>) -> AnyView {
        let overview = move || {
            let toolbar = self.toolbar(&id);
            let canvas = self
                .canvas(id.clone())
                .flex_1()
                .min_h(0.0)
                .bg(Ground::Canvas);
            view! { <div flex col flex_1 min_h=0.0>{canvas}{toolbar}</div> }.into_any()
        };
        let Some(single) = self.single else {
            return overview();
        };
        let current = move || {
            if !single.get() {
                return None;
            }
            let key = self.selected.get();
            self.placed.with(|items| {
                items
                    .iter()
                    .find(|(a, _)| key.as_ref() == Some(&a.key))
                    .or_else(|| items.first())
                    .map(|(a, _)| a.clone())
            })
        };
        switch(current, move |item| match item {
            Some(item) => self.page(item).into_any(),
            None => overview(),
        })
        .into_any()
    }

    fn page(self, item: Artboard) -> impl View {
        let viewport = anchor();
        let group = self.group;
        let zoom = move || {
            if group.is_some() {
                1.0
            } else {
                (viewport.size().width / PAGE.width).max(0.01)
            }
        };
        let focus = focus_handle();
        let awake =
            move || group.is_some() || focus.is_focused() || item.awake.is_some_and(|on| on.get());
        view! {
            <div relative flex_1 min_h=0.0 anchor=viewport cursor={move || (!awake()).then_some(Cursor::Pointer)}
                 on_key_down={move |event| if group.is_none() && event.key == Key::Escape && focus.is_focused() {
                     event.stop_propagation();
                     focus.blur();
                 }}>
                <web_view page=item.page exclusive?=group absolute inset=0.0 interactive=awake
                          track_focus=focus page_zoom=zoom page_opacity={move || self.fade.get()}
                          access_label=item.name fallback={|error| text(error.to_string())}/>
            </div>
        }
    }

    fn follow(self, reveal: Option<Signal<Option<String>>>, active: impl Fn() -> bool + 'static) {
        let Some(reveal) = reveal else { return };
        effect(move || {
            let Some(key) = reveal.get() else { return };
            let size = self.viewport.size();
            if !active() || !shown(size) || self.single.is_some_and(|single| single.get()) {
                return;
            }
            let frame = self.placed.with(|items| {
                items
                    .iter()
                    .find(|(a, _)| a.key == key)
                    .map(|(_, frame)| *frame)
            });
            if let Some(frame) = frame {
                let current = self
                    .camera
                    .get_untracked()
                    .unwrap_or_default()
                    .to_screen(frame);
                let visible = Rect {
                    origin: Point::ZERO,
                    size,
                };
                if self.single.is_some() {
                    self.pan(visible.center() - current.center());
                } else if visible.intersect(&current) != current {
                    self.fit(frame);
                }
                reveal.set(None);
            }
        });
    }

    fn fit(self, world: Rect) {
        let size = self.viewport.size();
        let margin = if self.single.is_some() && self.group.is_none() {
            LABEL_HEIGHT
        } else {
            MARGIN
        };
        self.camera.set(Some(Camera::fitting(world, size, margin)));
    }

    fn fit_all(self) {
        self.fit(untrack(|| self.placed.with(|items| bounds(items))));
    }

    fn pan(self, delta: Point) {
        self.camera
            .update(|c| *c = Some(c.unwrap_or_default().panned(delta)));
    }

    fn zoom(self, factor: f32, point: Point) {
        let about = point - self.viewport.bounds().origin;
        self.camera
            .update(|c| *c = Some(c.unwrap_or_default().zoomed(factor, about)));
    }

    fn step(self, factor: f32) {
        self.zoom(factor, self.viewport.bounds().center());
    }

    fn cycle(self, step: isize) {
        let next = self.placed.with_untracked(|items| {
            let selected = self.selected.get_untracked();
            let at = items
                .iter()
                .position(|(a, _)| selected.as_ref() == Some(&a.key));
            let at = at.map_or(isize::from(step < 0) - 1, usize::cast_signed);
            let (a, frame) = items.get(
                (at + step)
                    .rem_euclid(items.len().max(1).cast_signed())
                    .cast_unsigned(),
            )?;
            Some((a.key.clone(), *frame))
        });
        if let Some((key, frame)) = next {
            self.selected.set(Some(key));
            self.fit(frame);
        }
    }

    fn shortcut(self, event: &KeyEvent) {
        if event.modifiers.with(Modifiers::SHIFT) != Modifiers::SHIFT {
            return;
        }
        match &event.key {
            Key::Character(k) if k == "+" || k == "=" => self.step(STEP),
            Key::Character(k) if k == "-" => self.step(1.0 / STEP),
            Key::Character(k) if k == "0" => self.fit_all(),
            Key::Character(k) if k == "?" => self.shortcuts.update(|open| *open = !*open),
            Key::ArrowRight => self.cycle(1),
            Key::ArrowLeft => self.cycle(-1),
            _ => return,
        }
        event.stop_propagation();
    }

    fn toolbar(self, id: &impl TestId) -> Div {
        let zoom = move || {
            let zoom = self.camera.get().unwrap_or_default().zoom;
            format!("{:.0}%", zoom * 100.0)
        };
        let command = if key_convention() == KeyConvention::Apple {
            "⌘"
        } else {
            "Ctrl"
        };
        let zooming = by_touch("Pinch".to_owned(), format!("{command} scroll"));
        let hints = [(zooming.clone(), "to zoom"), ("Drag".to_owned(), "to pan")];
        let sheet = move || {
            let rows = [
                (zooming.clone(), "Zoom about the pointer"),
                ("Drag".to_owned(), "Pan"),
                ("+  −".to_owned(), "Zoom in or out"),
                ("0".to_owned(), "Fit everything"),
                ("←  →".to_owned(), "Show the previous or next page"),
                ("Esc".to_owned(), "Leave the page, then exit full screen"),
            ]
            .map(|(keys, action)| {
                view! {
                    <div flex items_center justify_between gap=Space::X4>
                        <text small secondary no_wrap>{action}</text>
                        <kbd>{keys}</kbd>
                    </div>
                }
            });
            view! { <div flex col gap=Space::X2 p=Space::X3>{..rows}</div> }
        };
        let trigger = view! {
            <icon_button icon=IconName::Info label="Keyboard shortcuts" shortcut="?"
                 test_id?=id.part("shortcuts")/>
        };
        let shortcuts = popover(self.shortcuts, trigger, sheet).placement(Placement::Above);
        view! {
            <div flex flex_none items_center gap=Space::X1 min_h=BAR_HEIGHT pl=Space::X3 pr=Space::X2
                 border_t=HAIRLINE border_color=Ink::BorderSubtle bg=Ground::Surface
                 test_id?=id.part("toolbar")>
                <div flex_1 min_w=0.0 overflow_hidden test_id?=id.part("hints")>{self.single.is_none().then(|| key_hints(hints))}</div>
                <icon_button icon=IconName::Minus label="Zoom out" shortcut="-"
                     on_click={move || self.step(1.0 / STEP)} test_id?=id.part("zoom-out")/>
                <div flex flex_none justify_center w=ZOOM_WIDTH>
                    <text small secondary no_wrap test_id?=id.part("zoom")>{zoom}</text>
                </div>
                <icon_button icon=IconName::Plus label="Zoom in" shortcut="+"
                     on_click={move || self.step(STEP)} test_id?=id.part("zoom-in")/>
                <icon_button icon=IconName::Scan label="Fit everything" shortcut="0"
                     on_click={move || self.fit_all()} test_id?=id.part("fit")/>
                {shortcuts}
            </div>
        }
    }

    fn canvas(self, id: Option<Prop<String>>) -> Div {
        let held = modifiers();
        let card_id = id.clone();
        let cards = each(
            move || self.placed.get(),
            |(a, _)| a.key.clone(),
            move |item| {
                let id = item.with_untracked(|(a, _)| card_id.part(format!("card-{}", a.key)));
                card(item, self, id)
            },
        );
        view! {
            <div relative overflow_hidden focusable track_focus=self.focus cursor=Cursor::Grab anchor=self.viewport
                 on_key_down={move |event| self.shortcut(event)}
                 on_drag={move |e| if e.phase == DragPhase::Move { self.pan(e.delta); }}
                 on_pinch={move |e| { e.stop_propagation(); self.zoom(e.scale, e.position); }}
                 on_scroll={move |e| {
                     e.stop_propagation();
                     let held = held.get_untracked();
                     if held.meta || held.ctrl { self.zoom((e.delta.y * 0.01).exp(), e.position); } else { self.pan(e.delta); }
                 }}
                 test_id?=id.part("canvas")>
                {cards}
            </div>
        }
    }
}

fn card(item: ReadSignal<(Artboard, Rect)>, stage: Stage, id: Option<Prop<String>>) -> impl View {
    let (inline, group, fade) = (stage.group.is_none(), stage.group, stage.fade);
    let focus = item
        .with_untracked(|(a, _)| a.focus.filter(|_| inline))
        .unwrap_or_else(focus_handle);
    let name = move || item.with(|(a, _)| a.name.clone());
    let anchor = item.with_untracked(|(a, _)| a.anchor.filter(|_| inline));
    let selected = memo(move || {
        let picked = stage.selected.get();
        item.with(|(a, _)| a.selected || picked.as_ref() == Some(&a.key))
    });
    effect(move || {
        if focus.is_focused() {
            let key = item.with(|(a, _)| a.key.clone());
            untrack(|| stage.selected.set_if_changed(Some(key)));
        }
    });
    let screen = memo(move || {
        stage
            .camera
            .get()
            .unwrap_or_default()
            .to_screen(item.with(|(_, frame)| *frame))
    });
    let interactive = move || {
        (stage.single.is_none() && focus.is_focused())
            || item.with(|(a, _)| a.awake.is_some_and(|on| on.get()))
    };
    let body = switch(
        move || item.with(|(a, _)| a.page),
        move |page| {
            view! {
                <web_view page exclusive?=group absolute inset=0.0 interactive=interactive page_size=SIZE
                          page_opacity={move || fade.get()}
                          fallback={|error| text(error.to_string())}/>
            }
        },
    );
    view! {
        <div absolute left={move || screen.get().origin.x} top={move || screen.get().origin.y}
             w={move || screen.get().size.width} h={move || screen.get().size.height} test_id?=id.clone() anchor?=anchor>
            <div absolute left=0.0 right=0.0 top={-LABEL_HEIGHT} h=LABEL_HEIGHT cursor=Cursor::Pointer
                 on_activate={move || { stage.fit(item.with_untracked(|(_, frame)| *frame)); focus.focus(); }}>
                <text small muted truncate test_id?=id.part("label")>{name}</text>
            </div>
            <div absolute inset=0.0 overflow_hidden flex items_center justify_center bg=Ground::Surface
                 border=HAIRLINE border_color={move || if selected.get() || (stage.single.is_none() && focus.is_focused()) { Ink::Accent } else { Ink::BorderSubtle }}
                 access_label=name is_selected=selected track_focus=focus
                 when:on_double_click=(stage.single.is_some(), move |_| if let Some(single) = stage.single {
                     stage.selected.set(Some(item.with_untracked(|(a, _)| a.key.clone())));
                     single.set(true);
                 })
                 on_activate={move || focus.focus()}
                 on_key_down={move |e| if e.key == Key::Escape { e.stop_propagation(); stage.focus.focus(); }}>
                {body}
            </div>
        </div>
    }
}

fn shown(size: Size) -> bool {
    size.width > 0.0 && size.height > 0.0
}

fn bounds(items: &[(Artboard, Rect)]) -> Rect {
    items
        .iter()
        .map(|(_, frame)| *frame)
        .reduce(|a, b| a.union(&b))
        .unwrap_or_default()
}

fn arrange(artboards: Vec<Artboard>) -> Vec<(Artboard, Rect)> {
    let limit = SIZE
        .width
        .max((artboards.len() as f32 * SIZE.width * SIZE.height).sqrt() * 2.4);
    let (mut cursor, mut height) = (Point::ZERO, 0.0_f32);
    artboards
        .into_iter()
        .map(|a| {
            if cursor.x > 0.0 && cursor.x + SIZE.width > limit {
                cursor = Point::new(0.0, cursor.y + height + ROW_GAP);
                height = 0.0;
            }
            let origin = cursor;
            cursor.x += SIZE.width + 160.0;
            height = height.max(SIZE.height);
            (a, Rect { origin, size: SIZE })
        })
        .collect()
}

const SIZE: Size = Size::new(1440.0, 900.0);
const LABEL_HEIGHT: f32 = 24.0;
const MARGIN: f32 = 56.0;
const STEP: f32 = 1.25;
const ZOOM_WIDTH: f32 = 44.0;
const ROW_GAP: f32 = 240.0;
