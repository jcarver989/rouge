use crate::animation::PoseProp;
use crate::length::Length;
use crate::motion::MotionProp;
use crate::prop::{IntoProp, Prop};
use crate::text::{TextStyle, TextWrap};
use crate::theme::{Fill, Ink};
use crate::tree::Interaction;
use rouge_reactive::untrack;
use rouge_render::{Color, Corners, Point};
use std::borrow::Cow;
use std::fmt::{Display as FmtDisplay, Formatter, Result as FmtResult};
use std::mem::{discriminant, replace, take};
use std::rc::Rc;
use taffy::style_helpers::{evenly_sized_tracks, line, span};
use taffy::{
    AlignItems, AlignSelf, Display, FlexDirection, FlexWrap, GridPlacement, JustifyContent,
    Overflow, Point as Axes, Position, Style as Layout,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Dirty {
    #[default]
    None,
    Composite,
    Paint,
    Layout,
}

impl FmtDisplay for Dirty {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(match self {
            Dirty::None => "nothing",
            Dirty::Composite => "composite",
            Dirty::Paint => "paint",
            Dirty::Layout => "layout",
        })
    }
}

impl Dirty {
    pub(crate) fn needs_layout(self) -> bool {
        self == Dirty::Layout
    }

    pub(crate) fn needs_paint(self) -> bool {
        self >= Dirty::Paint
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxShadow {
    pub offset: Point,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}

impl BoxShadow {
    pub const fn new(offset_x: f32, offset_y: f32, blur: f32, color: Color) -> Self {
        BoxShadow {
            offset: Point::new(offset_x, offset_y),
            blur,
            spread: 0.0,
            color,
        }
    }

    pub const fn spread(mut self, spread: f32) -> Self {
        self.spread = spread;
        self
    }

    pub const fn sm() -> Self {
        BoxShadow::new(0.0, 1.0, 3.0, Color::new(0.0, 0.0, 0.0, 0.18))
    }

    pub const fn md() -> Self {
        BoxShadow::new(0.0, 4.0, 12.0, Color::new(0.0, 0.0, 0.0, 0.22))
    }

    pub const fn lg() -> Self {
        BoxShadow::new(0.0, 12.0, 32.0, Color::new(0.0, 0.0, 0.0, 0.28))
    }
}

macro_rules! length_slots {
    ($($name:ident: $slot:ident => $($field:ident).+;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Slot { $($slot,)* }

        impl Slot {
            fn set(self, layout: &mut Layout, length: Length) -> bool {
                match self {
                    $(Self::$slot => set(&mut layout.$($field).+, length.into()),)*
                }
            }
        }

        macro_rules! single_lengths {
            () => { lengths! { $($name: $slot;)* } };
        }
    };
}

length_slots! {
    w: Width => size.width;
    h: Height => size.height;
    min_w: MinWidth => min_size.width;
    min_h: MinHeight => min_size.height;
    max_w: MaxWidth => max_size.width;
    max_h: MaxHeight => max_size.height;
    flex_basis: Basis => flex_basis;
    gap_x: GapX => gap.width;
    gap_y: GapY => gap.height;
    pt: PaddingTop => padding.top;
    pr: PaddingRight => padding.right;
    pb: PaddingBottom => padding.bottom;
    pl: PaddingLeft => padding.left;
    mt: MarginTop => margin.top;
    mr: MarginRight => margin.right;
    mb: MarginBottom => margin.bottom;
    ml: MarginLeft => margin.left;
    top: Top => inset.top;
    right: Right => inset.right;
    bottom: Bottom => inset.bottom;
    left: Left => inset.left;
    border_t: BorderTop => border.top;
    border_r: BorderRight => border.right;
    border_b: BorderBottom => border.bottom;
    border_l: BorderLeft => border.left;
}

#[derive(Clone, Debug, PartialEq)]
pub enum Declaration {
    Display(Display),
    FlexDirection(FlexDirection),
    FlexWrap(FlexWrap),
    FlexGrow(f32),
    FlexShrink(f32),
    AlignItems(AlignItems),
    AlignSelf(AlignSelf),
    JustifyContent(JustifyContent),
    Position(Position),
    Overflow(Overflow),
    AspectRatio(f32),
    GridColumns(u16),
    ColumnSpan(u16),
    ColumnStart(u16),
    Length(&'static [Slot], Length),
    TextColor(Ink),
    TextSize(f32),
    Font(Cow<'static, str>),
    FontWeight(f32),
    Italic(bool),
    Strikethrough(bool),
    LineHeight(f32),
    Background(Fill),
    Ground(Fill),
    BorderColor(Ink),
    Rounded(Corners),
    Shadows(Rc<[BoxShadow]>),
    Invisible(bool),
    Pose(PoseProp, MotionProp),
}

impl Declaration {
    pub(crate) fn overlaps(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Length(a, _), Self::Length(b, _)) => a.iter().any(|slot| b.contains(slot)),
            (Self::Pose(a, _), Self::Pose(b, _)) => a == b,
            _ => discriminant(self) == discriminant(other),
        }
    }
}

pub(crate) const REST: [f32; 5] = [
    PoseProp::ALL[0].layer().initial(),
    PoseProp::ALL[1].layer().initial(),
    PoseProp::ALL[2].layer().initial(),
    PoseProp::ALL[3].layer().initial(),
    PoseProp::ALL[4].layer().initial(),
];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Style {
    pub text: TextProperties,
    pub background: Option<Fill>,
    pub ground: Option<Fill>,
    pub border_color: Ink,
    pub corner_radii: Corners,
    pub shadows: Rc<[BoxShadow]>,
    pub invisible: bool,
    pub hidden: bool,
    pub clips: bool,
    pub pose: [f32; 5],
}

impl Default for Style {
    fn default() -> Self {
        Style {
            text: TextProperties::default(),
            background: None,
            ground: None,
            border_color: Ink::Color(Color::BLACK),
            corner_radii: Corners::ZERO,
            shadows: Rc::new([]),
            invisible: false,
            hidden: false,
            clips: false,
            pose: REST,
        }
    }
}

impl Style {
    pub(crate) fn apply<'a>(
        &mut self,
        declaration: &Declaration,
        layout: impl FnOnce() -> &'a mut Layout,
    ) -> bool {
        match *declaration {
            Declaration::Display(display) => {
                self.hidden = display == Display::None;
                return set(&mut layout().display, display);
            }
            Declaration::Overflow(overflow) => {
                self.clips = overflow != Overflow::Visible;
                return set(
                    &mut layout().overflow,
                    Axes {
                        x: overflow,
                        y: overflow,
                    },
                );
            }
            Declaration::FlexDirection(direction) => {
                return set(&mut layout().flex_direction, direction);
            }
            Declaration::FlexWrap(wrap) => return set(&mut layout().flex_wrap, wrap),
            Declaration::FlexGrow(grow) => return set(&mut layout().flex_grow, grow),
            Declaration::FlexShrink(shrink) => return set(&mut layout().flex_shrink, shrink),
            Declaration::AlignItems(align) => return set(&mut layout().align_items, align),
            Declaration::AlignSelf(align) => return set(&mut layout().align_self, Some(align)),
            Declaration::JustifyContent(justify) => {
                return set(&mut layout().justify_content, justify);
            }
            Declaration::Position(position) => return set(&mut layout().position, position),
            Declaration::AspectRatio(ratio) => return set(&mut layout().aspect_ratio, Some(ratio)),
            Declaration::GridColumns(count) => {
                return set(
                    &mut layout().grid_template_columns,
                    evenly_sized_tracks(count),
                );
            }
            Declaration::ColumnSpan(count) => {
                return set(&mut layout().grid_column.end, span(count));
            }
            Declaration::ColumnStart(column) => {
                let start = i16::try_from(column)
                    .ok()
                    .filter(|column| *column > 0)
                    .map_or(GridPlacement::Auto, line);
                return set(&mut layout().grid_column.start, start);
            }
            Declaration::Length(slots, length) => {
                let layout = layout();
                return slots
                    .iter()
                    .fold(false, |changed, slot| slot.set(layout, length) | changed);
            }
            Declaration::TextColor(color) => self.text.color = Some(color),
            Declaration::TextSize(size) => self.text.size = Some(size),
            Declaration::Font(ref font) => self.text.family = Some(font.clone()),
            Declaration::FontWeight(weight) => self.text.weight = Some(weight),
            Declaration::Italic(italic) => self.text.italic = Some(italic),
            Declaration::Strikethrough(struck) => self.text.strikethrough = Some(struck),
            Declaration::LineHeight(height) => self.text.line_height = Some(height),
            Declaration::Background(fill) => self.background = Some(fill),
            Declaration::Ground(fill) => self.ground = Some(fill),
            Declaration::BorderColor(color) => self.border_color = color,
            Declaration::Rounded(radii) => self.corner_radii = radii,
            Declaration::Shadows(ref shadows) => self.shadows = Rc::clone(shadows),
            Declaration::Invisible(invisible) => self.invisible = invisible,
            Declaration::Pose(prop, MotionProp::Value(value)) => self.pose[prop as usize] = value,
            Declaration::Pose(..) => (),
        }
        false
    }

    pub(crate) fn rests(&self) -> bool {
        self.pose == REST || self.transparent()
    }

    pub(crate) fn transparent(&self) -> bool {
        self.pose[PoseProp::Opacity as usize] == 0.0
    }

    pub(crate) fn grounding(&self) -> Option<Fill> {
        self.ground.or(self.background)
    }

    pub(crate) fn changes(&self, old: &Self, flat: bool) -> Dirty {
        if self.border_color != old.border_color
            || self.shadows != old.shadows
            || self.invisible != old.invisible
            || self.background.is_some() != old.background.is_some()
            || (flat && self.transparent() != old.transparent())
        {
            Dirty::Paint
        } else if self.background != old.background
            || self.corner_radii != old.corner_radii
            || self.hidden != old.hidden
            || self.clips != old.clips
        {
            if flat { Dirty::Paint } else { Dirty::Composite }
        } else {
            Dirty::None
        }
    }
}

fn set<T: PartialEq>(field: &mut T, value: T) -> bool {
    replace(field, value) != *field
}

pub(crate) fn base_layout() -> Layout {
    Layout {
        display: Display::Block,
        ..Layout::default()
    }
}

macro_rules! text_properties {
    ($($field:ident: $ty:ty),* $(,)?) => {
        #[derive(Clone, Debug, Default, PartialEq)]
        pub(crate) struct TextProperties {
            pub color: Option<Ink>,
            $(pub $field: Option<$ty>,)*
        }

        impl TextProperties {
            pub(crate) fn inherit(&mut self, parent: &Self) {
                self.color = self.color.or(parent.color);
                $(if self.$field.is_none() { self.$field.clone_from(&parent.$field); })*
            }

            pub(crate) fn apply(&self, style: &mut TextStyle) {
                let defaults = TextStyle::default();
                $(style.$field = self.$field.clone().unwrap_or(defaults.$field);)*
            }
        }
    };
}

text_properties! {
    size: f32,
    family: Cow<'static, str>,
    weight: f32,
    italic: bool,
    strikethrough: bool,
    line_height: f32,
}

macro_rules! props {
    ($($name:ident($ty:ty) => $declaration:expr;)*) => {$(
        fn $name<T>(self, value: impl IntoProp<$ty, T>) -> Self {
            self.declare(value.into_prop().map($declaration))
        }
    )*};
}

macro_rules! lengths {
    ($($name:ident: $($slot:ident),+;)*) => {
        props! { $($name(Length) => |length| Declaration::Length(&[$(Slot::$slot),+], length);)* }
    };
}

macro_rules! variants {
    ($($name:ident => $state:path;)*) => {$(
        fn $name(self, f: impl FnOnce(StyleDelta) -> StyleDelta) -> Self {
            self.restyle($state.into(), f(StyleDelta::default()))
        }
    )*};
}

macro_rules! flags {
    ($($name:ident => $($declaration:expr),+;)*) => {$(
        fn $name(self) -> Self {
            self$(.declare(Prop::Static($declaration)))+
        }
    )*};
}

pub trait DelegateStyle {
    fn style_target(&mut self) -> &mut (impl Styled + Default);
}

impl<T: DelegateStyle> Styled for T {
    fn declare(mut self, declaration: Prop<Declaration>) -> Self {
        let target = self.style_target();
        *target = take(target).declare(declaration);
        self
    }

    fn restyle(mut self, state: StyleState, delta: StyleDelta) -> Self {
        let target = self.style_target();
        *target = take(target).restyle(state, delta);
        self
    }

    fn test_id<U>(mut self, id: impl IntoProp<String, U>) -> Self {
        let target = self.style_target();
        *target = take(target).test_id(id);
        self
    }

    fn access_label<U>(mut self, label: impl IntoProp<String, U>) -> Self {
        let target = self.style_target();
        *target = take(target).access_label(label);
        self
    }
}

pub trait Styled: Sized {
    fn declare(self, declaration: Prop<Declaration>) -> Self;

    #[must_use]
    fn restyle(self, state: StyleState, delta: StyleDelta) -> Self;

    fn test_id<T>(self, id: impl IntoProp<String, T>) -> Self;

    fn access_label<T>(self, label: impl IntoProp<String, T>) -> Self;

    variants! {
        hover => Interaction::Hover;
        active => Interaction::Active;
        selected => Interaction::Selected;
        checked => Interaction::Checked;
        focus => Interaction::Focus;
        focus_visible => Interaction::FocusVisible;
        disabled => Interaction::Disabled;
        compact => StyleState::Compact;
        touch => StyleState::Touch;
        pointer => StyleState::Pointer;
    }

    fn group_hover(
        self,
        name: impl Into<String>,
        f: impl FnOnce(StyleDelta) -> StyleDelta,
    ) -> Self {
        self.restyle(
            StyleState::GroupHover(name.into()),
            f(StyleDelta::default()),
        )
    }

    flags! {
        hidden => Declaration::Display(Display::None);
        flex => Declaration::Display(Display::Flex);
        block => Declaration::Display(Display::Block);
        grid => Declaration::Display(Display::Grid);
        row => Declaration::FlexDirection(FlexDirection::Row);
        col => Declaration::FlexDirection(FlexDirection::Column);
        flex_wrap => Declaration::FlexWrap(FlexWrap::Wrap);
        flex_1 => Declaration::Length(&[Slot::Basis], Length::Fraction(0.0)),
            Declaration::FlexGrow(1.0),
            Declaration::FlexShrink(1.0);
        flex_none => Declaration::FlexGrow(0.0), Declaration::FlexShrink(0.0);
        items_start => Declaration::AlignItems(AlignItems::FLEX_START);
        items_center => Declaration::AlignItems(AlignItems::CENTER);
        items_end => Declaration::AlignItems(AlignItems::FLEX_END);
        items_stretch => Declaration::AlignItems(AlignItems::STRETCH);
        items_baseline => Declaration::AlignItems(AlignItems::BASELINE);
        justify_start => Declaration::JustifyContent(JustifyContent::FLEX_START);
        justify_center => Declaration::JustifyContent(JustifyContent::CENTER);
        justify_end => Declaration::JustifyContent(JustifyContent::FLEX_END);
        justify_between => Declaration::JustifyContent(JustifyContent::SPACE_BETWEEN);
        justify_around => Declaration::JustifyContent(JustifyContent::SPACE_AROUND);
        justify_evenly => Declaration::JustifyContent(JustifyContent::SPACE_EVENLY);
        self_start => Declaration::AlignSelf(AlignSelf::FLEX_START);
        self_center => Declaration::AlignSelf(AlignSelf::CENTER);
        self_end => Declaration::AlignSelf(AlignSelf::FLEX_END);
        self_stretch => Declaration::AlignSelf(AlignSelf::STRETCH);
        absolute => Declaration::Position(Position::Absolute);
        relative => Declaration::Position(Position::Relative);
        overflow_hidden => Declaration::Overflow(Overflow::Hidden);
        invisible => Declaration::Invisible(true);
        visible => Declaration::Invisible(false);
        w_full => Declaration::Length(&[Slot::Width], Length::Fraction(1.0));
        h_full => Declaration::Length(&[Slot::Height], Length::Fraction(1.0));
        size_full => Declaration::Length(&[Slot::Width, Slot::Height], Length::Fraction(1.0));
        italic => Declaration::Italic(true);
    }

    fn typography(self, typography: impl Into<Typography>) -> Self {
        let typography = typography.into();
        let styled = self
            .text_size(typography.size)
            .line_height(typography.line_height)
            .font_weight(typography.weight);
        match typography.font {
            Some(font) => styled.font(font),
            None => styled,
        }
    }

    props! {
        text_color(Ink) => Declaration::TextColor;
        text_size(f32) => Declaration::TextSize;
        font(Cow<'static, str>) => Declaration::Font;
        font_weight(f32) => Declaration::FontWeight;
        line_height(f32) => Declaration::LineHeight;
        strikethrough(bool) => Declaration::Strikethrough;
        aspect_ratio(f32) => Declaration::AspectRatio;
        grid_cols(u16) => Declaration::GridColumns;
        col_span(u16) => Declaration::ColumnSpan;
        col_start(u16) => Declaration::ColumnStart;
        flex_grow(f32) => Declaration::FlexGrow;
        flex_shrink(f32) => Declaration::FlexShrink;
        border_color(Ink) => Declaration::BorderColor;
        bg(Fill) => Declaration::Background;
        ground(Fill) => Declaration::Ground;
        rounded(Corners) => Declaration::Rounded;
        shadow(BoxShadow) => |shadow| Declaration::Shadows(Rc::new([shadow]));
        shadows(Vec<BoxShadow>) => |shadows: Vec<BoxShadow>| Declaration::Shadows(shadows.into());
        opacity(MotionProp) => |value| Declaration::Pose(PoseProp::Opacity, value);
        scale(MotionProp) => |value| Declaration::Pose(PoseProp::Scale, value);
        rotate(MotionProp) => |value| Declaration::Pose(PoseProp::Rotate, value);
        translate_x(MotionProp) => |value| Declaration::Pose(PoseProp::TranslateX, value);
        translate_y(MotionProp) => |value| Declaration::Pose(PoseProp::TranslateY, value);
    }

    fn translate(self, x: f32, y: f32) -> Self {
        self.translate_x(x).translate_y(y)
    }

    single_lengths!();
    lengths! {
        size: Width, Height;
        gap: GapX, GapY;
        px: PaddingLeft, PaddingRight;
        py: PaddingTop, PaddingBottom;
        mx: MarginLeft, MarginRight;
        my: MarginTop, MarginBottom;
        p: PaddingTop, PaddingRight, PaddingBottom, PaddingLeft;
        m: MarginTop, MarginRight, MarginBottom, MarginLeft;
        inset: Top, Right, Bottom, Left;
        border: BorderTop, BorderRight, BorderBottom, BorderLeft;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StyleState {
    Interaction(Interaction),
    GroupHover(String),
    Compact,
    Touch,
    Pointer,
}

impl From<Interaction> for StyleState {
    fn from(interaction: Interaction) -> Self {
        StyleState::Interaction(interaction)
    }
}

#[derive(Clone, Default)]
pub struct StyleDelta {
    pub(crate) declarations: Vec<Prop<Declaration>>,
    pub(crate) states: Vec<(StyleState, StyleDelta)>,
    pub test_id: Option<Prop<String>>,
    pub access_label: Option<Prop<String>>,
}

impl Styled for StyleDelta {
    fn declare(mut self, declaration: Prop<Declaration>) -> Self {
        self.declarations.push(declaration);
        self
    }

    fn restyle(mut self, state: StyleState, delta: StyleDelta) -> Self {
        self.states.push((state, delta));
        self
    }

    fn test_id<T>(mut self, id: impl IntoProp<String, T>) -> Self {
        self.test_id = Some(id.into_prop());
        self
    }

    fn access_label<T>(mut self, label: impl IntoProp<String, T>) -> Self {
        self.access_label = Some(label.into_prop());
        self
    }
}

impl StyleDelta {
    pub fn corners(&self) -> Option<Prop<Corners>> {
        self.declarations
            .iter()
            .rev()
            .find_map(|declaration| match declaration {
                Prop::Static(Declaration::Rounded(corners)) => Some(Prop::Static(*corners)),
                Prop::Static(_) => None,
                Prop::Dynamic(compute) => {
                    let Declaration::Rounded(_) = untrack(|| compute()) else {
                        return None;
                    };
                    let compute = compute.clone();
                    Some(Prop::Dynamic(Rc::new(move || match compute() {
                        Declaration::Rounded(corners) => corners,
                        _ => Corners::default(),
                    })))
                }
            })
    }

    pub fn apply<T: Styled>(self, target: T) -> T {
        let target = self.declarations.into_iter().fold(target, Styled::declare);
        let target = self
            .states
            .into_iter()
            .fold(target, |target, (state, delta)| {
                target.restyle(state, delta)
            });
        let target = match self.test_id {
            Some(id) => target.test_id(id),
            None => target,
        };
        match self.access_label {
            Some(label) => target.access_label(label),
            None => target,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typography {
    pub font: Option<&'static str>,
    pub size: f32,
    pub line_height: f32,
    pub weight: f32,
}

impl Typography {
    pub fn text_style(self) -> TextStyle {
        let defaults = TextStyle::default();
        TextStyle {
            family: self.font.map_or(defaults.family.clone(), Into::into),
            size: self.size,
            weight: self.weight,
            line_height: self.line_height,
            wrap: TextWrap::NoWrap,
            ..defaults
        }
    }
}
