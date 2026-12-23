mod fuzzy;
mod state;

use crate::avatar::{AvatarSize, avatar};
use crate::badge::badge;
use crate::progress::spinner;
use crate::{
    components::{ListRow, list_row, muted_text, scope_bar},
    icon::{Icon, IconName},
    material::{Material, MaterialExt},
    tokens::{self, Space},
    typography::UiStyles,
    util::{Slotted, Spot, TestId},
};
pub use fuzzy::fuzzy_filter;
use fuzzy::fuzzy_ranges;
use rouge_core::access::Role as AccessRole;
use rouge_core::{
    AnyView, Apply, BuildCx, Color, DelegateStyle, Div, ImageSource, IntoProp, Key, Length, Prop,
    ScrollHandle, Scrollable, SpanStyle, StyleDelta, Styled, Text, View, VirtualItems,
    VirtualSource, component, div, dynamic, each, editable, image, pct, px, scroll, show, text,
    view, virtual_list, virtual_list_handle,
};
use rouge_core::{Ground, Ink};
use rouge_reactive::{Callback, Memo, Signal, batch, effect, memo, signal};
use rouge_theme::{NoticeTone, SelectionState};
use state::{PickerRow, PickerState};
use std::mem::replace;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PickerMarker {
    Dot(Color),
    Pending,
    Halo(Ink),
    Diamond(Ink),
    Busy,
}

impl View for PickerMarker {
    fn build(self, cx: &mut BuildCx<'_>) {
        match self {
            PickerMarker::Dot(color) => view! { <div size=MARKER_SIZE rounded=tokens::Radius::Full bg=color/> },
            PickerMarker::Pending => view! {
                <div size=MARKER_SIZE rounded=tokens::Radius::Full border=1.0 border_color=Ink::Muted/>
            },
            PickerMarker::Halo(ink) => view! {
                <div relative size=MARKER_SIZE>
                    <div absolute inset={-HALO} rounded=tokens::Radius::Full bg=ink opacity=HALO_OPACITY/>
                    <div size_full rounded=tokens::Radius::Full bg=ink/>
                </div>
            },
            PickerMarker::Diamond(ink) => view! { <div size=MARKER_SIZE bg=ink rotate=45.0/> },
            PickerMarker::Busy => view! { <div flex>{spinner().size(tokens::ICON_SIZE_SMALL)}</div> },
        }
        .build(cx);
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PickerItem {
    id: String,
    label: String,
    marker: Option<PickerMarker>,
    icon: Option<IconName>,
    avatar: Option<String>,
    picture: Option<Memo<Option<ImageSource>>>,
    group: Option<String>,
    prefix: Option<String>,
    context: Option<String>,
    subtitle: Option<String>,
    details: Vec<String>,
    badge: Option<(String, NoticeTone)>,
    keywords: Option<String>,
    emphasis: Emphasis,
    branch: bool,
    disabled: bool,
    checked: bool,
    search: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Emphasis {
    #[default]
    Normal,
    Strong,
    Quiet,
}

impl PickerItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            ..Self::default()
        }
        .indexed()
    }

    pub const fn marker(mut self, marker: PickerMarker) -> Self {
        self.marker = Some(marker);
        self
    }

    pub const fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn avatar(mut self, identity: impl Into<String>) -> Self {
        self.avatar = Some(identity.into());
        self
    }

    pub fn picture(mut self, picture: Memo<Option<ImageSource>>) -> Self {
        self.picture = Some(picture);
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self.indexed()
    }

    pub fn context(mut self, context: impl Into<String>) -> Self {
        self.context = Some(context.into());
        self.indexed()
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self.indexed()
    }

    pub fn badge(mut self, label: impl Into<String>, tone: NoticeTone) -> Self {
        self.badge = Some((label.into(), tone));
        self
    }

    pub const fn strong(mut self) -> Self {
        self.emphasis = Emphasis::Strong;
        self
    }

    pub const fn quiet(mut self) -> Self {
        self.emphasis = Emphasis::Quiet;
        self
    }

    pub const fn branch(mut self, branch: bool) -> Self {
        self.branch = branch;
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.details.push(detail.into());
        self.indexed()
    }

    pub fn keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = Some(keywords.into());
        self.indexed()
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub const fn is_branch(&self) -> bool {
        self.branch
    }

    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    fn indexed(mut self) -> Self {
        self.search.clear();
        let parts = [
            self.prefix.as_ref(),
            Some(&self.label),
            self.context.as_ref(),
            self.subtitle.as_ref(),
        ]
        .into_iter()
        .flatten()
        .chain(&self.details)
        .chain(self.keywords.as_ref());
        for (index, part) in parts.enumerate() {
            if index > 0 {
                self.search.push(' ');
            }
            self.search.push_str(part);
        }
        self
    }
}

pub struct PickerList {
    items: Vec<PickerItem>,
    highlighted: Prop<Option<usize>>,
    empty: Option<String>,
    scroll: Option<ScrollHandle>,
    on_choose: Callback<(usize,)>,
    on_hover: Callback<(usize,)>,
    style: StyleDelta,
}

#[component]
pub fn picker_list(items: Vec<PickerItem>) -> PickerList {
    PickerList {
        items,
        highlighted: Prop::Static(None),
        empty: None,
        scroll: None,
        on_choose: Callback::default(),
        on_hover: Callback::default(),
        style: StyleDelta::default(),
    }
}

impl PickerList {
    pub fn highlighted<T>(mut self, highlighted: impl IntoProp<Option<usize>, T>) -> Self {
        self.highlighted = highlighted.into_prop();
        self
    }

    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = Some(empty.into());
        self
    }

    pub fn on_choose(mut self, on_choose: impl Into<Callback<(usize,)>>) -> Self {
        self.on_choose = on_choose.into();
        self
    }

    pub fn on_hover(mut self, on_hover: impl Into<Callback<(usize,)>>) -> Self {
        self.on_hover = on_hover.into();
        self
    }
}

impl DelegateStyle for PickerList {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl Scrollable for PickerList {
    fn scroll_handle(mut self, handle: ScrollHandle) -> Self {
        self.scroll = Some(handle);
        self
    }
}

impl View for PickerList {
    fn build(self, cx: &mut BuildCx<'_>) {
        let PickerList {
            items,
            highlighted,
            empty,
            scroll: state,
            on_choose,
            on_hover,
            style,
        } = self;
        let spot = Spot::new();
        let (pointed, snap) = pointer_led({
            let highlighted = highlighted.clone();
            move || highlighted.get()
        });
        let list = if items.is_empty() {
            view! { <div><muted_text>{empty.unwrap_or_else(|| "No results".into())}</muted_text></div> }
        } else {
            let columns = Columns::new(&items);
            let state = PickerState::new(items).unfiltered();
            let rows = state.rows().into_iter().map(|row| {
                let index = row.index();
                let highlighted = highlighted.clone();
                entry(
                    row,
                    &state.options()[index],
                    &columns,
                    None,
                    move || highlighted.get() == Some(index),
                    spot,
                    Callback::from(move || on_choose.call(index)),
                    Callback::from(move || {
                        pointed.set(Some(index));
                        on_hover.call(index);
                    }),
                )
            });
            view! { <div relative flex col>{spotlight(spot, snap)}{..rows}</div> }
        };
        let root = view! {
            <scroll max_h=px(tokens::PICKER_LIST_HEIGHT) scroll_handle?=state>
                {list}
            </scroll>
        };
        style.apply(root).build(cx);
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Columns {
    shared_mark: Option<bool>,
    avatar: bool,
    checked: bool,
    branch: bool,
    prefix: Option<String>,
}

impl Columns {
    fn new(items: &[PickerItem]) -> Self {
        let has_mark = items.iter().any(|item| item.marker.is_some());
        let apart = items.iter().any(|item| {
            item.marker.is_some()
                && (item.icon.is_some() || item.avatar.is_some() || item.picture.is_some())
        });
        Self {
            shared_mark: has_mark.then_some(!apart),
            avatar: items.iter().any(|item| item.avatar.is_some()),
            checked: items.iter().any(|item| item.checked),
            branch: items.iter().any(|item| item.branch),
            prefix: items
                .iter()
                .filter_map(|item| item.prefix.as_ref())
                .max_by_key(|prefix| prefix.chars().count())
                .cloned(),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn entry(
    row: PickerRow,
    item: &PickerItem,
    columns: &Columns,
    query: Option<Memo<String>>,
    highlighted: impl Fn() -> bool + 'static,
    spot: Spot,
    choose: Callback,
    hover: Callback,
) -> AnyView {
    if let PickerRow::Group(_) = row {
        return header(item.group.clone().unwrap_or_default()).into_any();
    }
    let disabled = item.disabled;
    let state = if disabled {
        SelectionState::Disabled
    } else {
        SelectionState::None
    };
    let on = memo(highlighted);
    spot.track(view! { <div/> }, move || on.get())
        .on_pointer_move(move |_| {
            if !disabled {
                hover.call();
            }
        })
        .selected(|style| style.ground(Ground::Accent))
        .is_selected(move || on.get())
        .child(
            item_row(item, columns, state, query, choose)
                .hover(|style| style.bg(Color::TRANSPARENT)),
        )
        .into_any()
}

fn pointer_led(
    highlight: impl Fn() -> Option<usize> + Clone + 'static,
) -> (Signal<Option<usize>>, impl Fn() -> bool + 'static) {
    let pointed = signal(None::<usize>);
    let current = highlight.clone();
    effect(move || {
        if current() != pointed.get_untracked() {
            pointed.set(None);
        }
    });
    let snap = move || {
        pointed
            .get()
            .is_some_and(|index| highlight() == Some(index))
    };
    (pointed, snap)
}

fn spotlight(spot: Spot, snap: impl Fn() -> bool + 'static) -> Div {
    let highlight = spot
        .follower(snap)
        .test_id("picker-highlight")
        .material(Material::Pigment)
        .rounded(tokens::Radius::Control);
    view! { <div absolute inset=0.0 pass_through>{highlight}</div> }
}

pub(crate) fn keyed_rows(
    items: Memo<Vec<PickerItem>>,
    row: impl Fn(Memo<(PickerItem, Columns)>) -> AnyView + 'static,
) -> impl View {
    let entries = move || {
        let state = PickerState::new(items.get()).unfiltered();
        let columns = Columns::new(state.options());
        state
            .rows()
            .into_iter()
            .map(|entry| {
                let item = &state.options()[entry.index()];
                (
                    matches!(entry, PickerRow::Group(_)),
                    item.clone(),
                    columns.clone(),
                )
            })
            .collect::<Vec<_>>()
    };
    each(
        entries,
        |(group, item, _)| (*group, item.id.clone()),
        move |entry| {
            if entry.with_untracked(|(group, ..)| *group) {
                return dynamic(move || {
                    header(entry.with(|(_, item, _)| item.group.clone().unwrap_or_default()))
                })
                .into_any();
            }
            row(entry.select(|(_, item, columns)| (item.clone(), columns.clone())))
        },
    )
}

pub(crate) fn enabled_ids(items: Vec<PickerItem>) -> Vec<String> {
    let state = PickerState::new(items).unfiltered();
    state
        .rows()
        .into_iter()
        .filter_map(|row| match row {
            PickerRow::Option(i) if !state.options()[i].disabled => {
                Some(state.options()[i].id.clone())
            }
            _ => None,
        })
        .collect()
}

fn header(title: String) -> impl View {
    view! { <div px=Space::X2 pt=Space::X2><text caption muted>{title}</text></div> }
}

fn matched(line: Text, value: String, query: Option<Memo<String>>) -> Text {
    let style = SpanStyle {
        weight: Some(MATCH_WEIGHT),
        ..SpanStyle::default()
    };
    line.when_some(query, |line, query| {
        line.spans(move || {
            query
                .with(|query| fuzzy_ranges(query, &value))
                .into_iter()
                .map(|range| (range, style.clone()))
                .collect::<Vec<_>>()
        })
    })
}

pub(crate) fn item_row<T>(
    item: &PickerItem,
    columns: &Columns,
    state: impl IntoProp<SelectionState, T>,
    query: Option<Memo<String>>,
    on_click: Callback,
) -> ListRow {
    let slot = |size: f32| view! { <div flex flex_none size=size items_center justify_center/> };
    let text_part = |part: &str, value: &str, line: Text| {
        view! { <div test_id={format!("{}-{part}", item.id)}>{matched(line, value.to_owned(), query)}</div> }
    };
    let picture = item.picture.filter(|_| item.avatar.is_none());
    let prefix = columns.prefix.as_deref().filter(|_| picture.is_none() || item.prefix.is_some()).map(|widest| {
        let code = |value: &str| view! { <text code color=Ink::Muted no_wrap>{value.to_owned()}</text> };
        view! {
            <div relative flex_none>
                <div opacity=0.0 pass_through>{code(widest)}</div>
                {item.prefix.as_deref().map(|value| view! { <div absolute left=0.0 top=0.0>{code(value)}</div> })}
            </div>
        }
    });
    let subtitle = item.subtitle.as_deref().map(|s| {
        text_part(
            "subtitle",
            s,
            view! { <text small color=Ink::Muted no_wrap>{s.to_owned()}</text> },
        )
    });
    let context = item.context.as_deref().map(|c| {
        text_part(
            "context",
            c,
            view! { <text small color=Ink::Muted no_wrap>{c.to_owned()}</text> },
        )
        .flex_1()
        .min_w(0.0)
        .overflow_hidden()
    });
    let weight = if item.emphasis == Emphasis::Strong {
        MATCH_WEIGHT
    } else {
        LABEL_WEIGHT
    };
    let label = text_part(
        "label",
        &item.label,
        view! { <text body weight=weight no_wrap>{item.label.clone()}</text> }
            .when(item.emphasis == Emphasis::Quiet, |t| t.color(Ink::Muted)),
    );
    let line = match context {
        Some(context) => {
            view! { <div flex items_baseline gap=Space::X2>{label.flex_none()}{context}</div> }
        }
        None => label,
    };
    let tag = item.badge.clone().map(|(label, tone)| {
        view! { <div test_id={format!("{}-badge", item.id)} flex flex_none>{badge(label, tone)}</div> }
    });
    let pointer = columns.branch.then(|| {
        let icon = item
            .branch
            .then(|| Icon::new(IconName::ChevronRight, Ink::Muted).size(tokens::ICON_SIZE_SMALL));
        slot(tokens::ICON_SIZE)
            .when_some(
                item.branch.then(|| format!("{}-branch", item.id)),
                Div::test_id,
            )
            .child(icon)
    });
    let details = (!item.details.is_empty()).then(|| {
        let details = item
            .details
            .iter()
            .map(|d| view! { <text caption color=Ink::Muted no_wrap>{d.clone()}</text> });
        view! { <div flex items_center gap=Space::X2>{..details}</div> }
    });
    let symbol = item
        .avatar
        .clone()
        .map(|id| {
            let label = item.label.clone();
            let face = move || {
                avatar(label.clone())
                    .identity(id.clone())
                    .avatar_size(AvatarSize::XSmall)
            };
            match (item.picture, item.icon) {
                (Some(picture), Some(icon)) => dynamic(move || match picture.get() {
                    Some(source) => face().image(source).into_any(),
                    None => Icon::new(icon, Ink::Secondary).into_any(),
                })
                .into_any(),
                (Some(picture), None) => face().picture(picture).into_any(),
                _ => face().into_any(),
            }
        })
        .or_else(|| {
            picture.map(|picture| {
                slot(tokens::ICON_SIZE)
                    .child(dynamic(move || {
                        picture
                            .get()
                            .map(|source| image(source).size(tokens::ICON_SIZE))
                    }))
                    .into_any()
            })
        })
        .or_else(|| {
            item.icon
                .map(|icon| Icon::new(icon, Ink::Secondary).into_any())
        });
    let wide = if columns.avatar {
        AvatarSize::XSmall.px()
    } else {
        tokens::ICON_SIZE
    };
    let sign = |size| slot(size).test_id(format!("{}-marker", item.id));
    let (marker, leading) = if columns.shared_mark == Some(true) {
        (
            None,
            Some(
                sign(wide)
                    .child(item.marker.map(View::into_any).or(symbol))
                    .into_any(),
            ),
        )
    } else {
        (
            (columns.shared_mark == Some(false))
                .then(|| sign(tokens::ICON_SIZE).child(item.marker)),
            if columns.avatar {
                Some(slot(wide).child(symbol).into_any())
            } else {
                symbol
            },
        )
    };
    let check = columns.checked.then(|| {
        slot(tokens::ICON_SIZE)
            .test_id(format!("{}-check", item.id))
            .child(
                item.checked
                    .then(|| Icon::new(IconName::Check, Ink::Accent).size(12.0)),
            )
    });
    view! {
        <list_row test_id={item.id.clone()} role=AccessRole::ListBoxOption on_click=on_click selection=state>
            {marker}
            {leading}
            {prefix}
            <div flex col flex_1 min_w=0.0 overflow_hidden when:py=(subtitle.is_some(), Space::X1.px())>
                {line}
                {subtitle}
            </div>
            {details}
            {tag}
            {check}
            {pointer}
        </list_row>
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchPickerEvent {
    Query(String),
    Highlighted(usize),
    Chose(usize),
    Dismissed,
}

#[derive(Clone)]
pub struct Preview(Rc<dyn Fn(usize) -> AnyView>);

impl<T: Fn(usize) -> AnyView + 'static> From<T> for Preview {
    fn from(render: T) -> Self {
        Self(Rc::new(render))
    }
}

#[derive(Clone, Copy)]
pub struct SearchPickerHandle {
    model: Signal<PickerState>,
    revision: Signal<u64>,
    query: Signal<String>,
    emit: Callback<(SearchPickerEvent,)>,
}

impl SearchPickerHandle {
    pub fn new(items: Vec<PickerItem>, emit: impl Fn(SearchPickerEvent) + 'static) -> Self {
        Self {
            model: signal(PickerState::new(items)),
            revision: signal(0),
            query: signal(String::new()),
            emit: emit.into(),
        }
    }

    pub fn unfiltered(self) -> Self {
        self.configure(PickerState::unfiltered)
    }

    pub fn max_matches(self, limit: usize) -> Self {
        self.configure(|model| model.limit(limit))
    }

    pub fn highlighted(self, index: usize) -> Self {
        self.model.update(|model| {
            model.highlight(index);
        });
        self
    }

    pub fn set_items(&self, items: Vec<PickerItem>) {
        let filtered = self.model.with_untracked(|model| model.filtered);
        self.set_items_with_filter(items, filtered);
    }

    pub(crate) fn set_items_with_filter(&self, items: Vec<PickerItem>, filtered: bool) {
        batch(|| {
            self.model.update(|model| {
                model.filtered = filtered;
                model.set_options(items);
            });
            self.revision.update(|revision| *revision += 1);
        });
    }

    pub fn query(&self) -> Signal<String> {
        self.query
    }

    pub fn move_highlight(&self, by: isize) {
        self.update(|model| {
            model.move_by(by);
        });
    }

    pub fn highlight(&self, index: usize) {
        self.update(|model| {
            model.highlight(index);
        });
    }

    pub fn current(&self) -> Option<usize> {
        self.model.with_untracked(PickerState::highlighted)
    }

    pub fn choose(&self) {
        if let Some(index) = self.current() {
            self.emit.call(SearchPickerEvent::Chose(index));
        }
    }

    pub fn dismiss(&self) {
        self.emit.call(SearchPickerEvent::Dismissed);
    }

    fn update(&self, f: impl FnOnce(&mut PickerState)) {
        let before = self.model.with_untracked(PickerState::highlighted);
        self.model.update(f);
        if let Some(after) = self
            .model
            .with_untracked(PickerState::highlighted)
            .filter(|after| Some(*after) != before)
        {
            self.emit.call(SearchPickerEvent::Highlighted(after));
        }
    }

    fn configure(self, f: impl FnOnce(PickerState) -> PickerState) -> Self {
        self.model
            .update(|model| *model = f(replace(model, PickerState::new(Vec::new()))));
        self
    }
}

pub struct SearchPicker {
    handle: SearchPickerHandle,
    searchable: Option<String>,
    passive: bool,
    title: Option<String>,
    footer: Option<AnyView>,
    empty: Option<String>,
    max_list_height: Option<Length>,
    preview: Option<Preview>,
    status: Option<Signal<Option<String>>>,
    spotlight: bool,
    scopes: Option<(Signal<usize>, Vec<String>)>,
    accessory: Option<AnyView>,
    material: Material,
    style: StyleDelta,
}

#[component]
pub fn search_picker(handle: SearchPickerHandle) -> SearchPicker {
    SearchPicker {
        handle,
        searchable: None,
        passive: false,
        title: None,
        footer: None,
        empty: None,
        max_list_height: None,
        preview: None,
        status: None,
        spotlight: false,
        scopes: None,
        accessory: None,
        material: Material::default(),
        style: StyleDelta::default(),
    }
}

impl SearchPicker {
    pub fn searchable(mut self, hint: impl Into<String>) -> Self {
        self.searchable = Some(hint.into());
        self
    }

    pub fn passive(mut self) -> Self {
        self.passive = true;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn footer(mut self, footer: impl View) -> Self {
        self.footer = Some(footer.into_any());
        self
    }

    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = Some(empty.into());
        self
    }

    pub fn max_list_height(mut self, height: impl Into<Length>) -> Self {
        self.max_list_height = Some(height.into());
        self
    }

    pub fn preview(mut self, preview: impl Into<Preview>) -> Self {
        self.preview = Some(preview.into());
        self
    }

    pub fn status(mut self, status: Signal<Option<String>>) -> Self {
        self.status = Some(status);
        self
    }

    pub fn material(mut self, material: Material) -> Self {
        self.material = material;
        self
    }

    pub fn spotlight(mut self) -> Self {
        self.spotlight = true;
        self
    }

    pub fn scopes<T: Into<String>>(
        mut self,
        selected: Signal<usize>,
        labels: impl IntoIterator<Item = T>,
    ) -> Self {
        self.scopes = Some((selected, labels.into_iter().map(Into::into).collect()));
        self
    }

    pub fn accessory(mut self, accessory: impl View) -> Self {
        self.accessory = Some(accessory.into_any());
        self
    }
}

impl DelegateStyle for SearchPicker {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl View for SearchPicker {
    fn build(self, cx: &mut BuildCx<'_>) {
        let (handle, spotlight, id) = (self.handle, self.spotlight, self.style.test_id.clone());
        let cycle = self.scopes.as_ref().map(|(s, l)| (*s, l.len().max(1)));
        let segments = self
            .scopes
            .map(|(s, l)| scope_bar(s, &l, id.part("scopes")).flex_1());
        let narrowing = (segments.is_some() || self.accessory.is_some()).then(
            || view! { <div flex items_center gap=Space::X2>{segments}{self.accessory}</div> },
        );
        let width = if spotlight {
            tokens::PICKER_SPOTLIGHT_WIDTH
        } else {
            tokens::PICKER_WIDTH
        };
        let (query, model) = (handle.query, handle.model);
        effect(move || {
            let next = query.get();
            if !model.with_untracked(|model| model.query() == next) {
                handle.emit.call(SearchPickerEvent::Query(next.clone()));
                handle.update(|model| model.set_query(next));
            }
        });
        let highlight = memo(move || model.with(PickerState::highlighted));
        let entries = memo(move || model.with(PickerState::rows));
        let focus_root = self.searchable.is_none() && !self.passive;
        let list = results(
            handle,
            entries,
            highlight,
            self.empty.unwrap_or_else(|| "No matching items".into()),
            self.max_list_height
                .unwrap_or(px(tokens::PICKER_LIST_HEIGHT)),
        );
        let status = self.status.unwrap_or_else(|| signal(None));
        let list = match self.preview {
            Some(preview) => view! { <with_preview id?=id.part("preview") highlight preview>{list}</with_preview> }.into_any(),
            None => list.into_any(),
        };
        let root = view! {
            <div flex col min_h=0.0 w=px(width) max_w=pct(100.0) gap=Space::X2 p=Space::X2
                 when:autofocus=focus_root when:tab_index=(focus_root, -1)
                 material=self.material rounded=tokens::Radius::Window
                 on_key_down={move |event| {
                     match event.key {
                         Key::ArrowUp => handle.move_highlight(-1),
                         Key::ArrowDown => handle.move_highlight(1),
                         Key::Character(ref typed) if event.modifiers.ctrl && matches!(typed.as_str(), "j" | "n") => {
                             handle.move_highlight(1);
                         }
                         Key::Character(ref typed) if event.modifiers.ctrl && matches!(typed.as_str(), "k" | "p") => {
                             handle.move_highlight(-1);
                         }
                         Key::PageUp => handle.move_highlight(-8),
                         Key::PageDown => handle.move_highlight(8),
                         Key::Enter => handle.choose(),
                         Key::Escape => handle.dismiss(),
                         Key::Tab => match cycle {
                             Some((selected, count)) => {
                                 let step = if event.modifiers.shift { count - 1 } else { 1 };
                                 selected.update(|at| *at = (*at + step) % count);
                             }
                             None => return,
                         },
                         _ => return,
                     }
                     event.stop_propagation();
                 }}>
                {self.title.map(|title| view! { <text title primary>{title}</text> })}
                {self.searchable.map(|hint| view! { <query_input hint handle spotlight/> })}
                {narrowing}
                {list}
                <show when={move || status.with(Option::is_some)}>
                    <text caption color=Ink::Warning>{move || status.get().unwrap_or_default()}</text>
                </show>
                {self.footer}
            </div>
        };
        self.style.apply(root).build(cx);
    }
}

#[component]
fn with_preview(
    id: Option<Prop<String>>,
    children: impl View,
    highlight: Memo<Option<usize>>,
    preview: Preview,
) -> impl View {
    view! {
        <div flex row flex_1 min_h=0.0>
            <div flex_none w=tokens::PICKER_PREVIEW_LIST_WIDTH max_w=pct(50.0) min_h=0.0 pr=Space::X2 border_r=1.0
                 border_color=Ink::BorderSubtle flex col>
                {children}
            </div>
            <div test_id?=id flex_1 min_w=0.0 min_h=0.0 flex col>
                <dynamic>{highlight.get().map(|index| (preview.0)(index))}</dynamic>
            </div>
        </div>
    }
}

#[component]
fn query_input(hint: String, handle: SearchPickerHandle, spotlight: bool) -> impl View {
    let field = view! {
        <editable value=handle.query test_id="picker-query" access_label={hint.clone()} autofocus color=Ink::Text w_full
                  placeholder=(hint, Ink::Muted) on_submit={move |_| handle.choose()}/>
    };
    let (field, height, icon) = if spotlight {
        (
            field.heading().font_weight(LABEL_WEIGHT),
            SPOTLIGHT_QUERY_HEIGHT,
            Some(Icon::new(IconName::Search, Ink::Muted).size(tokens::ICON_SIZE_LARGE)),
        )
    } else {
        (field.body(), tokens::GROUP_HEIGHT, None)
    };
    view! {
        <div h=height px=Space::X2 flex items_center gap=Space::X3
             when:border_b=(spotlight, 1.0) border_color=Ink::BorderSubtle
             when:material=(!spotlight, Material::Shore) when:rounded=(!spotlight, tokens::Radius::Inner)>
            {icon}
            {field}
        </div>
    }
}

fn results(
    handle: SearchPickerHandle,
    entries: Memo<Vec<PickerRow>>,
    highlight: Memo<Option<usize>>,
    empty: String,
    list_height: Length,
) -> impl View {
    let (model, revision) = (handle.model, handle.revision);
    let columns = memo(move || model.with(|model| Columns::new(model.options())));
    let query = memo(move || model.with(|model| model.query().to_owned()));
    let list = virtual_list_handle();
    let spot = Spot::new();
    let (pointed, snap) = pointer_led(move || highlight.get());
    effect(move || {
        let target = highlight.get();
        let row = entries.with(|rows| {
            rows.iter()
                .position(|row| Some(*row) == target.map(PickerRow::Option))
        });
        if let Some(row) = row {
            list.reveal_row(row, 0.0);
        }
    });
    let rows = view! {
        <virtual_list rows={entries.keyed_by(|row| *row).revised(move |_| revision.get())}
             row_height=tokens::ROW_HEIGHT let:position
             measure_rows underlay=spotlight(spot, snap) handle=list max_h=list_height>
            {
                let row = entries.with_untracked(|rows| rows[position]);
                let index = row.index();
                let choose = Callback::from(move || {
                    handle.highlight(index);
                    handle.choose();
                });
                let hover = Callback::from(move || {
                    pointed.set(Some(index));
                    handle.highlight(index);
                });
                let highlighted = move || highlight.get() == Some(index);
                columns.with_untracked(|columns| {
                    model.with_untracked(|model| {
                        let item = &model.options()[index];
                        entry(row, item, columns, Some(query), highlighted, spot, choose, hover)
                    })
                })
            }
        </virtual_list>
    };
    view! {
        <div test_id="picker-results" flex col min_h=0.0>
            <show when={move || entries.with(Vec::is_empty)}><muted_text>{empty.clone()}</muted_text></show>
            {rows}
        </div>
    }
}

const MARKER_SIZE: f32 = 8.0;
const HALO: f32 = 4.0;
const HALO_OPACITY: f32 = 0.24;
const MATCH_WEIGHT: f32 = 600.0;
const LABEL_WEIGHT: f32 = 400.0;
const SPOTLIGHT_QUERY_HEIGHT: f32 = 48.0;
