use crate::effects::{Stream, poured};
use crate::elevation::{Elevation, ElevationExt};
use crate::{
    effects::Ripple,
    icon::{Icon, IconName},
    material::{Material, MaterialExt},
    popover::{AnchoredOverlay, FADED, Hint, POPPED, Tooltip, dismiss_layer, floating},
    progress::spinner,
    sheet::{Detent, Presenter},
    style::UiStyle,
    tokens::{self, Hold, MotionScale, Pace, Space},
    tree::indent,
    typography::UiStyles,
    util::{Slotted, Spot, TestId, focus_ring, hit_box, is_touch, tone_icon},
};
use rouge_core::access::{Role as AccessRole, Toggled};
use rouge_core::{
    Anchor, AnyView, Apply, BuildCx, Chord, Color, Container, Corners, Cursor, DelegateStyle, Div,
    DragAxis, DragPhase, Fill, FocusPolicy, InputKind, IntoChord, IntoProp, Key, LayoutTransition,
    Length, MotionProp, Path, Point, PointerButton, PointerEvent, Pose, Prop, StyleDelta, Styled,
    Text, Theme, Timing, View, anchor, auto, canvas, component, div, dynamic, haptic, motion, pct,
    px, show, summon, text, view,
};
use rouge_core::{Ground, Ink};
use rouge_reactive::{Callback, Signal, signal, spawn, untrack, use_context};
use rouge_theme::{
    ButtonVariant, ControlState, InteractionState, ModalSize, NoticeTone, SelectionState,
};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ControlSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ControlSize {
    pub const ALL: [ControlSize; 3] = [ControlSize::Small, ControlSize::Medium, ControlSize::Large];

    pub fn of(input: InputKind) -> Self {
        if input.is_touch() {
            ControlSize::Large
        } else {
            ControlSize::Medium
        }
    }

    pub(crate) const fn glyph(self) -> f32 {
        match self {
            ControlSize::Large => tokens::ICON_SIZE_LARGE,
            ControlSize::Small | ControlSize::Medium => tokens::ICON_SIZE,
        }
    }

    pub(crate) const fn metrics(self) -> (f32, f32) {
        match self {
            ControlSize::Small => (tokens::ICON_BUTTON_SIZE, tokens::CONTROL_PADDING_X_SMALL),
            ControlSize::Medium => (tokens::ROW_HEIGHT, tokens::CONTROL_PADDING_X_MEDIUM),
            ControlSize::Large => (
                tokens::CONTROL_HEIGHT_LARGE,
                tokens::CONTROL_PADDING_X_LARGE,
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CheckState {
    #[default]
    Unchecked,
    Checked,
    Indeterminate,
}

pub type Button = ButtonControl<ButtonContent>;
pub type IconButton = ButtonControl<IconContent>;

pub struct ButtonControl<T> {
    content: T,
    variant: Option<ButtonVariant>,
    size: Option<ControlSize>,
    disabled: Prop<bool>,
    confirm: Option<Hold>,
    selected: Prop<bool>,
    focus: FocusPolicy,
    on_click: Callback,
    ripple: bool,
    style: StyleDelta,
}

impl<T> ButtonControl<T> {
    fn new(content: T) -> Self {
        Self {
            content,
            variant: None,
            size: None,
            disabled: Prop::default(),
            confirm: None,
            selected: Prop::default(),
            focus: FocusPolicy::Tab,
            on_click: Callback::default(),
            ripple: true,
            style: StyleDelta::default(),
        }
    }

    pub fn ripple(mut self, ripple: bool) -> Self {
        self.ripple = ripple;
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    pub fn control_size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn disabled<U>(mut self, disabled: impl IntoProp<bool, U>) -> Self {
        self.disabled = disabled.into_prop();
        self
    }

    pub fn confirm(mut self, hold: Hold) -> Self {
        self.confirm = Some(hold);
        self
    }

    pub fn selected<U>(mut self, selected: impl IntoProp<bool, U>) -> Self {
        self.selected = selected.into_prop();
        self
    }

    pub fn focus_policy(mut self, focus: FocusPolicy) -> Self {
        self.focus = focus;
        self
    }

    pub fn on_click(mut self, on_click: impl Into<Callback>) -> Self {
        self.on_click = on_click.into();
        self
    }

    fn actuate(self, root: Div, busy: Prop<bool>, corners: Corners) -> (Div, T) {
        let ripples = self.ripple && self.confirm.is_none();
        let root = actuated(
            root.is_selected(self.selected),
            self.disabled,
            busy,
            self.confirm,
            self.on_click,
            self.focus,
        );
        let root = if ripples {
            rippled_on(root, &self.style, corners)
        } else {
            root
        };
        (self.style.apply(root), self.content)
    }
}

impl<T> DelegateStyle for ButtonControl<T> {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

#[derive(Default)]
pub struct ButtonContent {
    label: Prop<String>,
    icon: Option<IconName>,
    tooltip: Option<String>,
    loading: Prop<bool>,
}

#[component]
pub fn button<T>(label: impl IntoProp<String, T>) -> Button {
    ButtonControl::new(ButtonContent {
        label: label.into_prop(),
        ..Default::default()
    })
}

impl Button {
    pub fn icon(mut self, icon: IconName) -> Self {
        self.content.icon = Some(icon);
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.content.tooltip = Some(tooltip.into());
        self
    }

    pub fn loading<T>(mut self, loading: impl IntoProp<bool, T>) -> Self {
        self.content.loading = loading.into_prop();
        self
    }
}

impl View for Button {
    fn build(self, cx: &mut BuildCx<'_>) {
        let variant = self.variant.unwrap_or_default();
        let look = move |interaction, selected| {
            Theme::control_style(variant, ControlState::new(interaction).selected(selected))
        };
        let fill = move |interaction, selected| variant_fill(variant, interaction, selected);
        let ink = move |interaction, selected| look(interaction, selected).foreground;
        let edge = match variant {
            ButtonVariant::Secondary => Prop::Static(Ink::Border),
            ButtonVariant::Destructive => {
                let theme = Theme::current();
                let outline = move || theme.get().destructive.with_alpha(OUTLINE_ALPHA);
                Prop::Dynamic(Rc::new(move || Ink::Color(outline())))
            }
            ButtonVariant::Primary | ButtonVariant::Ghost => {
                Prop::Static(Ink::Color(Color::TRANSPARENT))
            }
        };
        let loading = self.content.loading.clone();
        let idle = matches!(loading, Prop::Static(false));
        let spinner_id = self.style.test_id.part("spinner");
        let spinner = (!idle).then(|| {
            let ring_arc = if variant == ButtonVariant::Destructive {
                Ink::Destructive
            } else {
                Ink::Accent
            };
            let busy = loading.clone();
            view! {
                <show when={move || busy.get()} enter=(POPPED, Pace::Enter) exit=(POPPED, Pace::Exit)>
                    <div test_id?={spinner_id.clone()} absolute inset=0.0 flex items_center justify_center pass_through>
                        {spinner().size(tokens::ICON_SIZE).color(ring_arc)}
                    </div>
                </show>
            }
        });
        let content = view! {
            <div flex items_center gap=Space::X2>
                {self.content.icon.map(Icon::inherit)}
                <text label no_wrap>{self.content.label.clone()}</text>
            </div>
        };
        let content = if idle {
            content
        } else {
            let loading = loading.clone();
            content
                .opacity(move || if loading.get() { 0.0 } else { 1.0 })
                .transition(Pace::Move)
        };
        let root = view! {
            <div relative flex items_center justify_center flex_none
                 border=1.0 border_color=edge font_weight=500.0 bg={fill(InteractionState::Rest, false)}
                 text_color={ink(InteractionState::Rest, false)}>
                {content}
                {spinner}
            </div>
        }
        .hover(|style| {
            style
                .bg(fill(InteractionState::Hovered, false))
                .text_color(ink(InteractionState::Hovered, false))
        })
        .selected(|style| {
            style
                .bg(fill(InteractionState::Rest, true))
                .text_color(ink(InteractionState::Rest, true))
                .font_weight(600.0)
        });
        let (root, corners) = sized(root, self.size);
        let (root, content) = self.actuate(root, loading, corners);
        root.hint(content.tooltip).build(cx);
    }
}

fn sized(root: Div, size: Option<ControlSize>) -> (Div, Corners) {
    let radii = UiStyle::current().radii;
    let corners = move |height| Corners::all(radii.control_at(height));
    let (height, padding) = size
        .unwrap_or(ControlSize::of(InputKind::Pointer))
        .metrics();
    let root = root.h(height).px(padding).rounded(corners(height));
    let (tall, wide) = ControlSize::of(InputKind::Touch).metrics();
    let root = match size {
        Some(_) => root,
        None => root.touch(move |style| style.h(tall).px(wide).rounded(corners(tall))),
    };
    (root, corners(height))
}

const OUTLINE_ALPHA: f32 = 0.45;

fn confirming(root: Div, hold: Hold, action: Callback, focus: FocusPolicy) -> Div {
    let theme = Theme::current();
    let (size, level) = (anchor(), motion(OFFSTAGE));
    let depth = move || size.size().height;
    let begin = move || {
        level.set(depth());
        let risen = level.animate_to(0.0, hold);
        spawn(async move {
            if risen.await {
                action.call();
                level.animate_to(depth(), Pace::Exit);
            }
        });
    };
    let release = move || {
        level.animate_to(depth(), Pace::Exit);
    };
    let keyed = |key: &Key| matches!(key, Key::Enter | Key::Space);
    let fill = view! {
        <div absolute inset=0.0 pass_through
             bg={move || theme.get().destructive.with_alpha(tokens::TINT_ALPHA)} translate_y=level/>
    };
    root.overflow_hidden()
        .anchor(size)
        .cursor(Cursor::Pointer)
        .role(AccessRole::Button)
        .focus_policy(focus)
        .on_press(move |down| if down { begin() } else { release() })
        .on_key_down(move |event| {
            if keyed(&event.key) {
                event.stop_propagation();
                if !event.repeat {
                    begin();
                }
            }
        })
        .on_key_up(move |event| {
            if keyed(&event.key) {
                release();
            }
        })
        .child(fill)
}

const OFFSTAGE: f32 = 4096.0;

pub fn rippling(surface: Div, radius: tokens::Radius) -> Div {
    rippled(surface, Prop::Static(Corners::from(radius)), None)
}

pub(crate) fn rippled_on(root: Div, style: &StyleDelta, rest: impl Into<Corners>) -> Div {
    let corners = style.corners().unwrap_or(Prop::Static(rest.into()));
    rippled(root, corners, style.test_id.part("ripple"))
}

pub(crate) fn rippled(root: Div, corners: Prop<Corners>, test_id: Option<Prop<String>>) -> Div {
    if MotionScale::current() == MotionScale::None {
        return root;
    }
    let pace = use_context::<Spot>().map_or(Pace::Ripple, |_| Pace::QuickRipple);
    let wave = summon(move |center: Point, wave| {
        let spent = motion(0.0).animate_to(1.0, pace);
        spawn(async move {
            if spent.await {
                wave.clear();
            }
        });
        div()
            .absolute()
            .inset(0.0)
            .pass_through()
            .bg(Color::TRANSPARENT)
            .rounded(corners.clone())
            .when_some(test_id.clone(), Div::test_id)
            .backdrop(Ripple { center, pace })
    });
    let press = wave.clone();
    root.relative()
        .on_pointer_down(move |event| {
            if event.button == PointerButton::Primary {
                press.show(event.local());
            }
        })
        .child(wave)
}

pub struct IconContent {
    icon: IconName,
    label: String,
    icon_size: Option<f32>,
    color: Option<Prop<Ink>>,
    shortcut: Option<Chord>,
}

#[component]
pub fn icon_button(icon: IconName, #[prop(into)] label: String) -> IconButton {
    ButtonControl::new(IconContent {
        icon,
        label,
        icon_size: None,
        color: None,
        shortcut: None,
    })
}

impl IconButton {
    pub fn icon_size(mut self, size: f32) -> Self {
        self.content.icon_size = Some(size);
        self
    }

    pub fn color<T>(mut self, color: impl IntoProp<Ink, T>) -> Self {
        self.content.color = Some(color.into_prop());
        self
    }

    #[track_caller]
    pub fn shortcut(mut self, chord: impl IntoChord) -> Self {
        self.content.shortcut = Some(chord.into_chord());
        self
    }
}

impl View for IconButton {
    fn build(mut self, cx: &mut BuildCx<'_>) {
        let icon = match self.content.color.take() {
            Some(color) => Icon::new(self.content.icon, color),
            None => Icon::inherit(self.content.icon),
        };
        let glyph = self.content.icon_size.unwrap_or_else(|| {
            self.size
                .unwrap_or(if is_touch() {
                    ControlSize::Large
                } else {
                    ControlSize::Small
                })
                .glyph()
        });
        let radii = UiStyle::current().radii;
        let sized = move |size: ControlSize| {
            let side = size.metrics().0;
            (side, Corners::all(radii.control_at(side)))
        };
        let (side, corners) = sized(self.size.unwrap_or(ControlSize::Small));
        let root = view! {
            <div flex flex_none items_center justify_center size=side rounded=corners
                 border=1.0 border_color=Color::TRANSPARENT>
                {icon.size(glyph)}
            </div>
        };
        let root = if self.size.is_none() {
            let (tall, round) = sized(ControlSize::Large);
            root.touch(move |style| style.size(tall).rounded(round))
        } else {
            root
        };
        let root = match self.variant {
            Some(variant) => {
                let rest = Theme::control_style(variant, ControlState::new(InteractionState::Rest));
                let lit =
                    Theme::control_style(variant, ControlState::new(InteractionState::Hovered));
                root.bg(variant_fill(variant, InteractionState::Rest, false))
                    .text_color(rest.foreground)
                    .hover(move |style| {
                        style
                            .bg(variant_fill(variant, InteractionState::Hovered, false))
                            .text_color(lit.foreground)
                    })
                    .selected(move |style| style.text_color(lit.foreground))
            }
            None => root
                .text_color(Ink::Muted)
                .hover(|style| style.bg(Ground::SurfaceHover).text_color(Ink::Text))
                .selected(|style| style.bg(Ground::Accent).text_color(Ink::Text))
                .disabled(|style| style.bg(Color::TRANSPARENT)),
        };
        let label = self.content.label.clone();
        let root = root.role(AccessRole::Button).access_label(label);
        let (root, content) = self.actuate(root, Prop::Static(false), corners);
        root.tooltip(content.label)
            .when_some(content.shortcut, Tooltip::shortcut)
            .build(cx);
    }
}

pub trait CheckModel: Copy + 'static {
    fn state(self) -> CheckState;
    fn toggle(self);
}

pub(crate) fn activate_check(model: impl CheckModel) {
    let before = untrack(|| model.state());
    model.toggle();
    let after = untrack(|| model.state());
    if before != after && after != CheckState::Indeterminate {
        haptic::toggle(after == CheckState::Checked);
    }
}

impl CheckModel for Signal<bool> {
    fn state(self) -> CheckState {
        if self.get() {
            CheckState::Checked
        } else {
            CheckState::Unchecked
        }
    }

    fn toggle(self) {
        Signal::toggle(&self);
    }
}

impl CheckModel for Signal<CheckState> {
    fn state(self) -> CheckState {
        self.get()
    }

    fn toggle(self) {
        self.update(|state| {
            *state = match state {
                CheckState::Checked => CheckState::Unchecked,
                CheckState::Unchecked | CheckState::Indeterminate => CheckState::Checked,
            }
        });
    }
}

pub struct Checkbox<T> {
    model: T,
    mark_color: Option<Color>,
    tooltip: Option<String>,
    disabled: Prop<bool>,
    style: StyleDelta,
}

#[component]
pub fn checkbox<T: CheckModel>(checked: T) -> Checkbox<T> {
    Checkbox {
        model: checked,
        mark_color: None,
        tooltip: None,
        disabled: Prop::Static(false),
        style: StyleDelta::default(),
    }
}

impl<T> Checkbox<T> {
    pub fn mark_color(mut self, color: Color) -> Self {
        self.mark_color = Some(color);
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn disabled<U>(mut self, disabled: impl IntoProp<bool, U>) -> Self {
        self.disabled = disabled.into_prop();
        self
    }
}

impl<T> DelegateStyle for Checkbox<T> {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl<T: CheckModel> View for Checkbox<T> {
    fn build(self, cx: &mut BuildCx<'_>) {
        let (model, mark_color) = (self.model, self.mark_color);
        let mark = canvas(move |painter| {
            let size = painter.size();
            let at = |x: f32, y: f32| (size.width * x, size.height * y);
            let path = match model.state() {
                CheckState::Unchecked => return,
                CheckState::Checked => {
                    let ((ax, ay), (bx, by), (cx, cy)) =
                        (at(0.22, 0.5), at(0.43, 0.72), at(0.78, 0.28));
                    Path::builder()
                        .move_to(ax, ay)
                        .line_to(bx, by)
                        .line_to(cx, cy)
                        .build()
                }
                CheckState::Indeterminate => {
                    let ((ax, ay), (bx, by)) = (at(0.25, 0.5), at(0.75, 0.5));
                    Path::builder().move_to(ax, ay).line_to(bx, by).build()
                }
            };
            let ink = mark_color.map_or(Ink::Text, Ink::Color);
            painter.stroke_round(&path, (size.width / 6.0).min(2.0), ink);
        })
        .size_full();
        let drawn = move |shown: f32, hidden: f32| {
            move || {
                if model.state() == CheckState::Unchecked {
                    hidden
                } else {
                    shown
                }
            }
        };
        let mark = view! {
            <div size_full scale=drawn(1.0, MARK_SCALE) opacity=drawn(1.0, 0.0) transition=Pace::Press>
                {mark}
            </div>
        };
        let marked = move || model.state() != CheckState::Unchecked;
        let root = view! {
            <div flex_none size=tokens::CHECKBOX_SIZE rounded=tokens::Radius::Inner border=1.0
                 bg={move || if marked() { Ground::Accent } else { Ground::Elevated }}
                 border_color={move || if marked() { Ink::Color(Color::TRANSPARENT) } else { Ink::Border }}>
                {mark}
            </div>
        }
        .touch(|style| style.size(tokens::CHECKBOX_SIZE_LARGE))
        .hover(|style| style.border_color(Ink::Accent));
        let root = focus_ring(hit_box(root))
            .disabled(|style| style.opacity(tokens::DISABLED_OPACITY))
            .enabled(self.disabled.map(|off| !off))
            .is_checked(move || model.state() == CheckState::Checked)
            .role(AccessRole::CheckBox)
            .toggled(move || match model.state() {
                CheckState::Unchecked => Toggled::False,
                CheckState::Checked => Toggled::True,
                CheckState::Indeterminate => Toggled::Mixed,
            })
            .on_activate(move || activate_check(model));
        let root = root.when_some(self.tooltip.clone(), Div::access_label);
        self.style.apply(root).hint(self.tooltip).build(cx);
    }
}

const MARK_SCALE: f32 = 0.5;

#[derive(Clone, Copy)]
struct SegmentIndicator(Spot, Ground);

pub struct SegmentedControl {
    indicator: StyleDelta,
    ground: Ground,
    children: Vec<AnyView>,
    style: StyleDelta,
}

#[component]
pub fn segmented_control() -> SegmentedControl {
    SegmentedControl {
        indicator: StyleDelta::default()
            .rounded(tokens::Radius::Inner)
            .bg(Ground::Accent),
        ground: Ground::Accent,
        children: Vec::new(),
        style: StyleDelta::default(),
    }
}

pub(crate) fn scope_bar(
    selected: Signal<usize>,
    labels: &[String],
    id: Option<Prop<String>>,
) -> SegmentedControl {
    segmented_control()
        .children(labels.iter().cloned().enumerate().map(|(index, label)| {
            segment(label)
                .selected(move || selected.get() == index)
                .on_click(move || selected.set(index))
                .flex_1()
        }))
        .when_some(id, SegmentedControl::test_id)
}

impl SegmentedControl {
    pub fn indicator(mut self, f: impl FnOnce(StyleDelta) -> StyleDelta) -> Self {
        self.indicator = f(self.indicator);
        self
    }

    pub fn raised(mut self) -> Self {
        self.ground = Ground::Elevated;
        self.indicator = self
            .indicator
            .bg(Ground::Elevated)
            .elevation(Elevation::Rest);
        self
    }
}

impl Slotted for SegmentedControl {
    fn slots(&mut self) -> &mut Vec<AnyView> {
        &mut self.children
    }
}

impl DelegateStyle for SegmentedControl {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl View for SegmentedControl {
    fn build(self, cx: &mut BuildCx<'_>) {
        let spot = Spot::new();
        let indicator = self
            .indicator
            .apply(spot.follower(|| false))
            .when_some(self.style.test_id.part("indicator"), Div::test_id);
        let root = view! {
            <div relative flex items_center gap=Space::X1 p=Space::X1 rounded=tokens::Radius::Control bg=Ground::Sunken
                 role=AccessRole::RadioGroup>
                {indicator}
                {..self.children}
            </div>
        };
        self.style
            .apply(root.provide(SegmentIndicator(spot, self.ground)))
            .build(cx);
    }
}

pub struct Segment {
    label: String,
    icon: Option<IconName>,
    detail: Option<Prop<String>>,
    labelled: bool,
    badge: Option<AnyView>,
    selected: Prop<bool>,
    disabled: Prop<bool>,
    on_click: Callback,
    style: StyleDelta,
}

#[component]
pub fn segment(#[prop(into)] label: String) -> Segment {
    Segment {
        label,
        icon: None,
        detail: None,
        labelled: false,
        badge: None,
        selected: Prop::Static(false),
        disabled: Prop::Static(false),
        on_click: Callback::default(),
        style: StyleDelta::default(),
    }
}

impl Segment {
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn detail<T>(mut self, detail: impl IntoProp<String, T>) -> Self {
        self.detail = Some(detail.into_prop());
        self
    }

    pub fn labelled(mut self) -> Self {
        self.labelled = true;
        self
    }

    pub fn badge(mut self, badge: impl View) -> Self {
        self.badge = Some(badge.into_any());
        self
    }

    pub fn selected<T>(mut self, selected: impl IntoProp<bool, T>) -> Self {
        self.selected = selected.into_prop();
        self
    }

    pub fn disabled<T>(mut self, disabled: impl IntoProp<bool, T>) -> Self {
        self.disabled = disabled.into_prop();
        self
    }

    pub fn on_click(mut self, on_click: impl Into<Callback>) -> Self {
        self.on_click = on_click.into();
        self
    }
}

impl DelegateStyle for Segment {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl View for Segment {
    fn build(self, cx: &mut BuildCx<'_>) {
        let Segment {
            label,
            icon,
            detail,
            labelled,
            badge,
            selected,
            disabled,
            on_click,
            style,
        } = self;
        let padding = if icon.is_some() && !labelled {
            tokens::CONTROL_PADDING_X_SMALL
        } else {
            tokens::CONTROL_PADDING_X_MEDIUM
        };
        let detail = detail.filter(|_| icon.is_some()).map(|detail| {
            let detail_id = style.test_id.part("detail");
            let shown = detail.clone();
            show(
                move || !shown.get().is_empty(),
                move || {
                    let (detail, detail_id) = (detail.clone(), detail_id.clone());
                    view! { <div test_id?=detail_id><text small>{detail}</text></div> }
                },
            )
        });
        let name = label.clone();
        let (caption, hint) = if icon.is_some() && !labelled {
            (None, Some(label))
        } else {
            (Some(label), None)
        };
        let icon = icon.map(|icon| {
            let icon_id = style.test_id.part("icon");
            view! { <div flex flex_none test_id?=icon_id>{Icon::inherit(icon)}</div> }
        });
        let badge = badge.map(|badge| {
            view! { <div absolute top=0.0 right=0.0 flex pass_through>{badge}</div> }
        });
        let root = view! {
            <div relative h=24.0 flex items_center justify_center gap=Space::X1 px=padding rounded=tokens::Radius::Inner
                 text_color=Ink::Secondary>
                {icon}
                {caption.map(|caption| view! { <text small truncate>{caption}</text> })}
                {detail}
                {badge}
            </div>
        }
        .touch(|style| style.h(SEGMENT_TOUCH))
        .hover(|style| style.text_color(Ink::Text))
        .selected(|style| style.text_color(Ink::Text));
        let root = match use_context::<SegmentIndicator>() {
            Some(SegmentIndicator(spot, ground)) => {
                let on = selected.clone();
                let root = root.selected(|style| style.ground(ground));
                spot.track(root, move || on.get())
            }
            None => root.selected(|style| style.bg(Ground::Accent)),
        }
        .is_selected(selected.clone())
        .role(AccessRole::RadioButton)
        .access_label(name)
        .toggled(selected.map(Toggled::from));
        let root = root
            .disabled(|style| style.opacity(tokens::DISABLED_OPACITY))
            .enabled(disabled.map(|disabled| !disabled));
        let root = activate(root, on_click, FocusPolicy::Tab);
        let root = rippled_on(root, &style, tokens::Radius::Inner);
        style.apply(root).hint(hint).build(cx);
    }
}

const SEGMENT_TOUCH: f32 = 36.0;

pub struct Disclosure {
    expanded: Prop<bool>,
    on_toggle: Callback,
    body: Option<Rc<dyn Fn() -> AnyView>>,
    children: Vec<AnyView>,
    style: StyleDelta,
}

#[component]
pub fn disclosure<T>(expanded: impl IntoProp<bool, T>) -> Disclosure {
    Disclosure {
        expanded: expanded.into_prop(),
        on_toggle: Callback::default(),
        body: None,
        children: Vec::new(),
        style: StyleDelta::default(),
    }
}

impl Disclosure {
    pub fn on_toggle(mut self, on_toggle: impl Into<Callback>) -> Self {
        self.on_toggle = on_toggle.into();
        self
    }

    pub fn body<T: View>(mut self, body: impl Fn() -> T + 'static) -> Self {
        self.body = Some(Rc::new(move || body().into_any()));
        self
    }

    pub fn accordion<T: Clone + PartialEq + 'static>(
        mut self,
        open: Signal<Option<T>>,
        key: T,
    ) -> Self {
        let held = key.clone();
        self.expanded = (move || open.with(|open| open.as_ref() == Some(&held))).into_prop();
        self.on_toggle = Callback::from(move || {
            open.update(|open| {
                *open = if open.as_ref() == Some(&key) {
                    None
                } else {
                    Some(key.clone())
                };
            });
        });
        self
    }
}

impl Slotted for Disclosure {
    fn slots(&mut self) -> &mut Vec<AnyView> {
        &mut self.children
    }
}

impl DelegateStyle for Disclosure {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl View for Disclosure {
    fn build(self, cx: &mut BuildCx<'_>) {
        let expanded = self.expanded;
        let header = view! {
            <div flex items_center gap=Space::X2 min_h=tokens::ICON_BUTTON_SIZE rounded=tokens::Radius::Inner border=1.0
                 border_color=Color::TRANSPARENT>
                {chevron(expanded.clone())}
                <div>{self.children}</div>
            </div>
        };
        let header = activate(focus_ring(header), self.on_toggle, FocusPolicy::Tab)
            .role(AccessRole::Button)
            .expanded(expanded.clone());
        let header = rippled_on(header, &self.style, tokens::Radius::Inner);
        let header = self.style.apply(header);
        let Some(body) = self.body else {
            return header.build(cx);
        };
        let hidden = Pose::new().opacity(0.0);
        let panel = view! {
            <show when={move || expanded.get()} enter=(hidden, Pace::Enter) exit=(hidden, Pace::Exit)>
                <div pl=DISCLOSURE_INDENT>{body()}</div>
            </show>
        };
        view! {
            <div flex col layout_transition=Pace::Layout>
                {header}
                {panel}
            </div>
        }
        .build(cx);
    }
}

const DISCLOSURE_INDENT: f32 = tokens::ICON_SIZE_SMALL + 8.0;

pub(crate) fn chevron<T>(expanded: impl IntoProp<bool, T>) -> Div {
    let pace = use_context::<Spot>().map_or(Pace::Move, |_| Pace::QuickMove);
    let rotate = expanded
        .into_prop()
        .map(|open| MotionProp::Value(if open { 90.0 } else { 0.0 }));
    view! {
        <div flex_none rotate=rotate transition=pace>
            {Icon::new(IconName::ChevronRight, Ink::Muted).size(tokens::ICON_SIZE_SMALL)}
        </div>
    }
}

#[component]
pub fn muted_text(#[prop(into)] children: String) -> Text {
    text(children).small().muted()
}

pub struct SectionHeader {
    title: String,
    expanded: Prop<bool>,
    detail: Option<String>,
    icon: Option<IconName>,
    badge: Option<AnyView>,
    action: Option<AnyView>,
    actions_always_visible: bool,
    on_toggle: Callback,
    style: StyleDelta,
}

#[component]
pub fn section_header(#[prop(into)] title: String) -> SectionHeader {
    SectionHeader {
        title,
        expanded: Prop::Static(true),
        detail: None,
        icon: None,
        badge: None,
        action: None,
        actions_always_visible: false,
        on_toggle: Callback::default(),
        style: StyleDelta::default(),
    }
}

impl SectionHeader {
    pub fn expanded<T>(mut self, expanded: impl IntoProp<bool, T>) -> Self {
        self.expanded = expanded.into_prop();
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn badge(mut self, badge: impl View) -> Self {
        self.badge = Some(badge.into_any());
        self
    }

    pub fn action(mut self, action: impl View) -> Self {
        self.action = Some(action.into_any());
        self
    }

    pub fn actions_always_visible(mut self) -> Self {
        self.actions_always_visible = true;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Into<Callback>) -> Self {
        self.on_toggle = on_toggle.into();
        self
    }
}

impl DelegateStyle for SectionHeader {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl View for SectionHeader {
    fn build(self, cx: &mut BuildCx<'_>) {
        let group = format!("section-{}", self.title);
        let always = self.actions_always_visible;
        let action = self.action.map(|action| {
            let root = div().child(action);
            if always {
                root
            } else {
                root.invisible().group_hover(group.clone(), Styled::visible)
            }
        });
        let toggle = self.style.test_id.part("toggle");
        let heading = view! {
            <div flex items_center gap=Space::X2>
                {self.icon.map(|icon| Icon::new(icon, Ink::Muted))}
                <text title primary>{self.title}</text>
                {self.detail.map(|detail| view! { <muted_text>{detail}</muted_text> })}
                {self.badge}
            </div>
        };
        let disclosure = disclosure(self.expanded)
            .on_toggle(self.on_toggle)
            .when_some(toggle, Disclosure::test_id)
            .child(heading);
        let root = view! {
            <div flex items_center justify_between px=Space::X2 h=tokens::GROUP_HEIGHT bg=Ground::Chrome>
                {disclosure}
                {action}
            </div>
        }
        .group(group);
        self.style.apply(root).build(cx);
    }
}

#[derive(Clone)]
pub struct RowAction {
    pub(crate) label: String,
    pub(crate) icon: Option<IconName>,
    icon_only: bool,
    pub(crate) destructive: bool,
    pub(crate) on_select: Callback,
    pub(crate) test_id: Option<String>,
}

pub fn row_action(label: impl Into<String>, on_select: impl Into<Callback>) -> RowAction {
    RowAction {
        label: label.into(),
        icon: None,
        icon_only: false,
        destructive: false,
        on_select: on_select.into(),
        test_id: None,
    }
}

impl RowAction {
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    pub fn icon_only(mut self) -> Self {
        self.icon_only = true;
        self
    }

    pub fn test_id(mut self, id: impl Into<String>) -> Self {
        self.test_id = Some(id.into());
        self
    }

    pub fn into_icon_button(self) -> IconButton {
        let ink = if self.destructive {
            Ink::Destructive
        } else {
            Ink::Secondary
        };
        icon_button(self.icon.unwrap_or(IconName::Ellipsis), self.label)
            .control_size(ControlSize::Small)
            .color(ink)
            .on_click(self.on_select)
            .when_some(self.test_id, IconButton::test_id)
    }

    fn cell(
        self,
        ink: Ink,
        labelled: bool,
        chosen: impl Fn() + 'static,
        focused: impl Fn(bool) + Clone + 'static,
    ) -> Div {
        let (on_select, blurred) = (self.on_select, focused.clone());
        let name = self.label.clone();
        let icon = self.icon.map(|icon| Icon::new(icon, ink));
        let label = labelled.then(|| view! { <text label no_wrap>{self.label.clone()}</text> });
        let cell = view! {
            <div flex flex_none items_center justify_center gap=Space::X1 border=1.0
                 border_color=Color::TRANSPARENT text_color=ink test_id?=self.test_id
                 on_focus={move |_| focused(true)} on_blur={move |_| blurred(false)}>
                {icon}
                {label}
            </div>
        };
        focus_ring(cell)
            .role(AccessRole::Button)
            .access_label(name)
            .on_activate(move || {
                on_select.call();
                chosen();
            })
    }

    fn chip(self, focused: impl Fn(bool) + Clone + 'static) -> AnyView {
        let ink = if self.destructive {
            Ink::Destructive
        } else {
            Ink::Text
        };
        let square = self.icon_only && self.icon.is_some();
        let label = self.label.clone();
        let chip = self
            .cell(ink, !square, || {}, focused)
            .h(tokens::ICON_BUTTON_SIZE)
            .rounded(tokens::Radius::Inner)
            .hover(|style| style.bg(Ground::SurfaceHover));
        if square {
            chip.w(tokens::ICON_BUTTON_SIZE).tooltip(label).into_any()
        } else {
            chip.px(Space::X2).into_any()
        }
    }

    fn block(self, chosen: impl Fn() + 'static, focused: impl Fn(bool) + Clone + 'static) -> Div {
        let fill = if self.destructive {
            Ground::Destructive
        } else {
            Ground::Accent
        };
        self.cell(Ink::Text, true, chosen, focused)
            .px(Space::X4)
            .bg(fill)
    }
}

#[component]
pub fn quick_list() -> Div {
    let spot = Spot::new();
    let glide = LayoutTransition::new(Pace::QuickMove)
        .size()
        .trailing(Pace::QuickLayout);
    let indicator = spot.follower(|| false).layout_transition(glide);
    view! {
        <div relative flex col>
            {indicator.rounded(tokens::Radius::Control).bg(Ground::AccentTint).pass_through()}
        </div>
    }
    .provide(spot)
}

pub struct ListRow {
    depth: usize,
    selection: Prop<SelectionState>,
    on_click: Callback,
    actions: Vec<RowAction>,
    leading: Option<AnyView>,
    detail: Option<String>,
    trailing: Option<AnyView>,
    chevron: bool,
    role: Option<AccessRole>,
    focus: FocusPolicy,
    style: StyleDelta,
    children: Vec<AnyView>,
}

#[derive(Clone, Copy)]
pub(crate) struct Grouped;

#[component]
pub fn list_row() -> ListRow {
    ListRow {
        depth: 0,
        selection: Prop::Static(SelectionState::None),
        on_click: Callback::default(),
        actions: Vec::new(),
        leading: None,
        detail: None,
        trailing: None,
        chevron: false,
        role: None,
        focus: FocusPolicy::Tab,
        style: StyleDelta::default(),
        children: Vec::new(),
    }
}

impl ListRow {
    pub fn role(mut self, role: AccessRole) -> Self {
        self.role = Some(role);
        self
    }

    pub fn focus_policy(mut self, focus: FocusPolicy) -> Self {
        self.focus = focus;
        self
    }

    pub fn action(mut self, action: RowAction) -> Self {
        self.actions.push(action);
        self
    }

    pub fn trailing(mut self, trailing: impl View) -> Self {
        self.trailing = Some(trailing.into_any());
        self
    }

    pub fn depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }

    pub fn selection<T>(mut self, selection: impl IntoProp<SelectionState, T>) -> Self {
        self.selection = selection.into_prop();
        self
    }

    pub fn on_click(mut self, on_click: impl Into<Callback>) -> Self {
        self.on_click = on_click.into();
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn chevron(mut self) -> Self {
        self.chevron = true;
        self
    }

    pub fn leading(self, leading: impl View) -> Self {
        self.media(view! {
            <div flex flex_none justify_end w=tokens::ICON_SIZE>
                <div flex flex_none justify_center min_w=tokens::ICON_SIZE>{leading}</div>
            </div>
        })
    }

    pub fn media(mut self, media: impl View) -> Self {
        self.leading = Some(media.into_any());
        self
    }
}

impl Slotted for ListRow {
    fn slots(&mut self) -> &mut Vec<AnyView> {
        &mut self.children
    }
}

impl DelegateStyle for ListRow {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl View for ListRow {
    fn build(mut self, cx: &mut BuildCx<'_>) {
        let selection = self.selection.memo();
        let spot = use_context::<Spot>();
        let shown = selection
            .clone()
            .map(|state| !matches!(state, SelectionState::None | SelectionState::Disabled));
        let follows = move |state| spot.is_some() && state == SelectionState::Ancestor;
        let background = selection.clone().map(move |state| match state {
            state if follows(state) => Fill::default(),
            state => Theme::selection_style(state).background.unwrap_or_default(),
        });
        let foreground = selection
            .clone()
            .map(|state| Theme::selection_style(state).foreground);
        let tracked = selection.clone().map(follows);
        let enabled = selection.map(|state| state != SelectionState::Disabled);
        let grouped = use_context::<Grouped>().is_some();
        let extra = if self.detail.is_some() {
            DETAIL_HEIGHT
        } else {
            0.0
        };
        let base = ControlSize::of(InputKind::Pointer).metrics().0 + extra;
        let tall = ControlSize::of(InputKind::Touch).metrics().0 + extra;
        let (inset, gap) = if grouped {
            (Space::X3.px(), Space::X3)
        } else {
            (tokens::ROW_INSET, Space::X2)
        };
        let body = match self.detail {
            Some(detail) => vec![
                view! {
                    <div flex col flex_1 min_w=0.0>
                        <div flex items_center gap=Space::X2>{self.children}</div>
                        <text small muted no_wrap>{detail}</text>
                    </div>
                }
                .into_any(),
            ],
            None => self.children,
        };
        let pointer = self.chevron.then(|| {
            Icon::new(IconName::ChevronRight, Ink::Muted)
                .size(tokens::ICON_SIZE_SMALL)
                .into_any()
        });
        let trailing = match (self.trailing, pointer) {
            (Some(trailing), Some(pointer)) => Some(
                view! { <div flex items_center gap=Space::X1>{trailing}{pointer}</div> }.into_any(),
            ),
            (trailing, pointer) => trailing.or(pointer),
        };
        let root = view! {
            <div flex items_center min_h=base pl={inset + indent(self.depth)} pr={inset} gap=gap
                 rounded=tokens::Radius::Control text_color=foreground>
                {self.leading}
                {body}
            </div>
        }
        .touch(move |style| style.min_h(tall))
        .hover(|style| style.bg(Ground::SurfaceHover))
        .selected(|style| style.bg(background.clone()))
        .is_selected(shown.clone())
        .enabled(enabled)
        .when_some(self.role, Div::role)
        .when_some(spot, |root, spot| spot.track(root, move || tracked.get()));
        let root = rippled_on(root, &self.style, tokens::Radius::Control)
            .when_some(self.style.test_id.take(), Div::test_id)
            .when_some(self.style.access_label.take(), Div::access_label);
        let resting = |trailing: AnyView| view! { <div flex flex_none items_center ml=auto()>{trailing}</div> };
        let root = if self.actions.is_empty() {
            activate(
                root.children(trailing.map(resting)),
                self.on_click,
                self.focus,
            )
        } else if is_touch() {
            swiped(
                root.children(trailing.map(resting)),
                self.actions,
                self.on_click,
            )
        } else {
            hovered(root, trailing, self.actions, self.on_click, self.focus)
        };
        self.style.apply(root).build(cx);
    }
}

fn hovered(
    root: Div,
    trailing: Option<AnyView>,
    actions: Vec<RowAction>,
    on_click: Callback,
    focus: FocusPolicy,
) -> Div {
    let (over, within) = (signal(false), signal(0u32));
    let focused = move |on: bool| {
        within.update(|count| *count = count.saturating_add_signed(if on { 1 } else { -1 }));
    };
    let revealed = move || over.get() || within.get() > 0;
    let chips = actions.into_iter().map(|action| action.chip(focused));
    let tray = view! {
        <div flex flex_none items_center gap=Space::X1 opacity={move || if revealed() { 1.0 } else { 0.0 }}
             transition=Pace::Move>
            {..chips}
        </div>
    };
    let edge = match trailing {
        Some(trailing) => view! {
            <div relative flex flex_none items_center justify_end ml=auto()>
                <div flex items_center opacity={move || if revealed() { 0.0 } else { 1.0 }} transition=Pace::Move>
                    {trailing}
                </div>
                {tray.absolute().right(0.0).top(0.0).bottom(0.0).pl(Space::X1).bg(Fill::Inherit)}
            </div>
        },
        None => tray.ml(auto()),
    };
    activate(root, on_click, focus)
        .on_hover(move |inside| over.set(inside))
        .child(edge)
}

fn swiped(root: Div, actions: Vec<RowAction>, on_click: Callback) -> Div {
    let (x, origin, tray) = (motion(0.0), Cell::new(0.0), anchor());
    let revealed = Cell::new(false);
    let rest = move |open: bool| {
        let to = if open { -tray.size().width } else { 0.0 };
        x.animate_to(to, Pace::Gesture);
    };
    let blocks = actions
        .into_iter()
        .map(|action| action.block(move || rest(false), rest));
    let strip = view! {
        <div absolute left=pct(100.0) top=0.0 bottom=0.0 flex anchor=tray>{..blocks}</div>
    };
    let row = root
        .relative()
        .translate_x(x)
        .drag_axis(DragAxis::Horizontal)
        .on_drag(move |event| {
            let width = tray.size().width;
            let threshold = -width / 2.0;
            let reveal = |offset| {
                if offset < threshold && !revealed.replace(true) {
                    haptic::threshold();
                }
            };
            match event.phase {
                DragPhase::Start => {
                    origin.set(x.get());
                    revealed.set(origin.get() < threshold);
                }
                DragPhase::Move => {
                    let to = origin.get() + event.translation.x;
                    reveal(to);
                    let past = (-width - to).max(0.0);
                    x.set(to.clamp(-width, 0.0) - past * SWIPE_RESISTANCE);
                }
                DragPhase::Cancel => x.set(origin.get()),
                DragPhase::End => {
                    let projected = x.get() + event.velocity.x * SWIPE_PROJECTION;
                    reveal(projected);
                    let to = if projected < threshold { -width } else { 0.0 };
                    x.fling_to(to, event.velocity.x, Timing::from(Pace::Gesture));
                }
            }
        })
        .on_activate(move || {
            if x.get() < 0.0 {
                rest(false);
            } else {
                on_click.call();
            }
        })
        .child(strip);
    view! { <div relative overflow_hidden>{row}</div> }
}

const DETAIL_HEIGHT: f32 = 12.0;
const SWIPE_RESISTANCE: f32 = 0.2;
const SWIPE_PROJECTION: f32 = 0.2;

pub struct Backdrop {
    open: Rc<dyn Fn() -> bool>,
    poured: bool,
    align_top: bool,
    anchor_below: Option<Anchor>,
    dismiss_outside: bool,
    on_dismiss: Callback,
    test_id: Option<Prop<String>>,
    access_label: Option<String>,
    content: Rc<dyn Fn() -> AnyView>,
}

#[component]
pub fn backdrop<T: View>(
    open: impl Fn() -> bool + 'static,
    children: impl Fn() -> T + 'static,
) -> Backdrop {
    Backdrop {
        open: Rc::new(open),
        poured: false,
        align_top: false,
        anchor_below: None,
        dismiss_outside: true,
        on_dismiss: Callback::default(),
        test_id: None,
        access_label: None,
        content: Rc::new(move || children().into_any()),
    }
}

impl Backdrop {
    pub fn align_top(mut self) -> Self {
        self.align_top = true;
        self
    }

    pub fn anchor_below(mut self, anchor: Anchor) -> Self {
        self.anchor_below = Some(anchor);
        self
    }

    pub fn dismiss_outside(mut self, allow: bool) -> Self {
        self.dismiss_outside = allow;
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Into<Callback>) -> Self {
        self.on_dismiss = on_dismiss.into();
        self
    }

    pub fn test_id<T>(mut self, id: impl IntoProp<String, T>) -> Self {
        self.test_id = Some(id.into_prop());
        self
    }

    pub fn access_label(mut self, label: impl Into<String>) -> Self {
        self.access_label = Some(label.into());
        self
    }
}

impl View for Backdrop {
    fn build(self, cx: &mut BuildCx<'_>) {
        let Backdrop {
            open,
            poured,
            align_top,
            anchor_below,
            dismiss_outside,
            on_dismiss,
            test_id,
            access_label,
            content,
        } = self;
        let scrim = move || {
            let content = content.clone();
            let panel = move || {
                let panel = view! {
                    <div flex col min_h=0.0 max_h=pct(100.0) max_w=pct(100.0)
                         on_pointer_down=PointerEvent::stop_propagation>
                        {content()}
                    </div>
                };
                match anchor_below {
                    Some(anchor) => AnchoredOverlay::beside(anchor).place(panel),
                    None => panel,
                }
            };
            let root = view! {
                <div flex col modal_focus_scope autofocus tab_index=-1 test_id?={test_id.clone()}
                     when:role=(access_label.is_some(), AccessRole::Dialog) access_label?={access_label.clone()}/>
            };
            let root = if anchor_below.is_some() {
                root
            } else {
                let root = root.items_center().p(Space::X4).material(Material::Deep);
                if align_top {
                    root.justify_start().pt(tokens::MODAL_TOP_OFFSET)
                } else {
                    root.justify_center()
                }
            };
            let root = if dismiss_outside {
                dismiss_layer(root, move || on_dismiss.call())
            } else {
                root.absolute()
                    .inset(0.0)
                    .on_pointer_down(PointerEvent::stop_propagation)
                    .on_key_down(move |event| {
                        if event.key == Key::Escape {
                            on_dismiss.call();
                            event.stop_propagation();
                        }
                    })
            };
            let entrance = if poured { Pose::new() } else { POPPED };
            root.child(
                show(|| true, panel)
                    .enter(entrance, Pace::Enter)
                    .exit(entrance, Pace::Exit),
            )
        };
        floating(move || open(), FADED, scrim).build(cx);
    }
}

fn modal_width(size: ModalSize) -> Length {
    px(match size {
        ModalSize::Compact => tokens::MODAL_WIDTH_COMPACT,
        ModalSize::Medium => tokens::MODAL_WIDTH,
        ModalSize::Wide => tokens::MODAL_WIDTH_WIDE,
    })
}

pub struct Modal {
    open: Signal<bool>,
    title: String,
    hint: Option<String>,
    size: ModalSize,
    height: Option<Length>,
    align_top: bool,
    content: Rc<dyn Fn() -> AnyView>,
    style: StyleDelta,
}

#[component]
pub fn modal<T: View>(
    open: Signal<bool>,
    #[prop(into)] title: String,
    children: impl Fn() -> T + 'static,
) -> Modal {
    Modal {
        open,
        title,
        hint: None,
        size: ModalSize::default(),
        height: None,
        align_top: false,
        content: Rc::new(move || children().into_any()),
        style: StyleDelta::default(),
    }
}

impl Modal {
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn modal_size(mut self, size: ModalSize) -> Self {
        self.size = size;
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = Some(height.into());
        self
    }

    pub fn align_top(mut self) -> Self {
        self.align_top = true;
        self
    }

    fn sheet(self: Rc<Self>) -> impl View {
        let presenter = Presenter {
            detents: vec![Detent::Large],
            style: self.style.clone(),
            ..Presenter::new(self.open)
        };
        presenter.present(move || {
            let hint = self.hint.clone();
            view! {
                <div flex col flex_1 min_h=0.0 gap=Space::X2 px=Space::X4 pb=Space::X4>
                    <text heading primary>{self.title.clone()}</text>
                    {hint.map(|hint| view! { <muted_text>{hint}</muted_text> })}
                    <div flex col flex_1 min_h=0.0>{(self.content)()}</div>
                </div>
            }
            .into_any()
        })
    }

    fn dialog(self: Rc<Self>) -> Backdrop {
        let (open, align_top) = (self.open, self.align_top);
        let backdrop_id = self.style.test_id.part("backdrop");
        let panel = move || {
            let hint = self.hint.clone();
            let body = view! {
                <div flex col flex_1 gap=Space::X2 p=Space::X4 min_h=0.0 overflow_hidden>
                    <text heading primary>{self.title.clone()}</text>
                    {hint.map(|hint| view! { <muted_text>{hint}</muted_text> })}
                    <div flex col min_h=0.0>{(self.content)()}</div>
                </div>
            };
            let surface = div()
                .material(Material::Foam)
                .rounded(tokens::Radius::Window)
                .elevation(Elevation::Overlay);
            let panel = poured(Stream::LARGE, surface, || None, body)
                .role(AccessRole::Dialog)
                .access_label(self.title.clone())
                .w(modal_width(self.size))
                .max_w(pct(100.0))
                .when_some(self.height, Div::h);
            self.style.clone().apply(panel)
        };
        Backdrop {
            poured: true,
            align_top,
            ..backdrop(move || open.get(), panel)
                .on_dismiss(move || open.set(false))
                .when_some(backdrop_id, Backdrop::test_id)
        }
    }
}

impl DelegateStyle for Modal {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl View for Modal {
    fn build(self, cx: &mut BuildCx<'_>) {
        let compact = Container::overlay_host().is_compact();
        let modal = Rc::new(self);
        dynamic(move || {
            if compact.get() {
                modal.clone().sheet().into_any()
            } else {
                modal.clone().dialog().into_any()
            }
        })
        .build(cx);
    }
}

#[component]
pub fn empty_state(
    icon: IconName,
    #[prop(into)] title: String,
    #[prop(into)] detail: String,
) -> Div {
    view! {
        <div flex col items_center justify_center p=Space::X4 gap=Space::X2>
            <div flex flex_none items_center justify_center size=tokens::BAR_HEIGHT material=Material::Mist>
                {Icon::new(icon, Ink::Secondary)}
            </div>
            <text title primary>{title}</text>
            <muted_text>{detail}</muted_text>
        </div>
    }
}

#[component]
pub fn notification(#[prop(into)] message: String, tone: NoticeTone, title: Option<String>) -> Div {
    let fg = move || Theme::notice_style(tone).foreground;
    let titled = title.is_some();
    view! {
        <div flex gap=Space::X2 p=Space::X2 rounded=tokens::Radius::Control
             when:items_start=titled when:items_center={!titled}
             bg={move || Theme::notice_style(tone).background.unwrap_or_default()}>
            {Icon::new(tone_icon(tone), fg)}
            <div flex col flex_1 min_w=0.0>
                {title.map(|title| view! { <text label color=fg>{title}</text> })}
                <text body color=fg>{message}</text>
            </div>
        </div>
    }
}

fn actuated(
    root: Div,
    disabled: Prop<bool>,
    busy: Prop<bool>,
    confirm: Option<Hold>,
    action: Callback,
    focus: FocusPolicy,
) -> Div {
    let faded = if matches!(busy, Prop::Static(false)) {
        Prop::Static(tokens::DISABLED_OPACITY)
    } else {
        disabled
            .clone()
            .map(|off| if off { tokens::DISABLED_OPACITY } else { 1.0 })
    };
    let enabled = match (disabled, busy) {
        (Prop::Static(disabled), Prop::Static(busy)) => Prop::Static(!disabled && !busy),
        (disabled, busy) => Prop::Dynamic(Rc::new(move || !disabled.get() && !busy.get())),
    };
    let root = focus_ring(root)
        .active(|style| style.scale(tokens::PRESS_SCALE))
        .disabled(|style| style.opacity(faded.map(MotionProp::Value)))
        .enabled(enabled)
        .transition(Pace::Press);
    match confirm {
        Some(hold) => confirming(root, hold, action, focus),
        None => activate(root, action, focus),
    }
}

pub(crate) fn variant_fill(
    variant: ButtonVariant,
    interaction: InteractionState,
    selected: bool,
) -> Fill {
    let look = |interaction, selected| {
        let state = ControlState::new(interaction).selected(selected);
        Theme::control_style(variant, state).background
    };
    match (
        look(interaction, selected),
        look(InteractionState::Rest, false),
    ) {
        (Some(Fill::Ground(top)), Some(Fill::Ground(base))) if top != base => Fill::Over(top, base),
        (Some(fill), _) | (None, Some(fill)) => fill,
        (None, None) => Fill::default(),
    }
}

pub fn activate(root: Div, action: Callback, focus: FocusPolicy) -> Div {
    if action.is_set() {
        root.on_activate(move || action.call()).focus_policy(focus)
    } else {
        root
    }
}
