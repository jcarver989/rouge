pub(crate) mod search;

use self::search::EmojiSearch;

use crate::components::{ControlSize, icon_button, muted_text};
use crate::icon::IconName;
use crate::picker::PickerItem;
use crate::progress::separator;
use crate::search_field::search_field;
use crate::tokens::{CARD_WIDTH, GROUP_HEIGHT, ICON_SIZE_LARGE, Radius, Space, UNIT};
use crate::typography::UiStyles;
use crate::util::TestId;
use emojis::{Emoji, EmojiVersion, Group};
use rouge_core::access::Role as AccessRole;
use rouge_core::{
    AnyView, Apply, Color, Div, Fill, FocusPolicy, Ground, ImageSource, Ink, Key, KeyEvent, Point,
    Prop, Styled, View, VirtualListHandle, VirtualSource, component, div, dynamic, px, show, text,
    view, virtual_list, virtual_list_handle,
};
use rouge_reactive::{Callback, Memo, Selector, Signal, effect, memo, selector, signal, untrack};
use std::hash::{DefaultHasher, Hash, Hasher};

pub(crate) fn supported(emoji: &&Emoji) -> bool {
    emoji.emoji_version() <= EmojiVersion::new(17, 0)
}

/// An emoji that an application adds to the standard ones. Picking it gives `:name:`. A cell reads `image` when it
/// shows, so an application can load the image then.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct CustomEmoji {
    pub id: String,
    pub name: String,
    pub image: Memo<Option<ImageSource>>,
}

#[derive(Clone, PartialEq, Hash)]
pub(crate) enum Entry {
    Standard(&'static Emoji),
    Custom(CustomEmoji),
}

impl Entry {
    fn value(&self) -> String {
        match self {
            Self::Standard(emoji) => emoji.as_str().to_owned(),
            Self::Custom(emoji) => format!(":{}:", emoji.name),
        }
    }

    fn code(&self) -> &str {
        match self {
            Self::Standard(emoji) => emoji.shortcode().unwrap_or_else(|| emoji.name()),
            Self::Custom(emoji) => &emoji.name,
        }
    }

    pub(crate) fn completion(self) -> PickerItem {
        let item = PickerItem::new(self.value(), format!(":{}:", self.code()));
        match self {
            Self::Standard(emoji) => item.prefix(emoji.as_str()),
            Self::Custom(emoji) => item.picture(emoji.image),
        }
    }

    fn face(&self, size: f32) -> AnyView {
        match self {
            Self::Standard(emoji) => glyph(emoji.as_str(), size),
            Self::Custom(emoji) => {
                let CustomEmoji { name, image, .. } = emoji.clone();
                dynamic(move || custom_emoji_face(&name, image.get(), size)).into_any()
            }
        }
    }
}

fn glyph(emoji: &str, size: f32) -> AnyView {
    text(emoji.to_owned())
        .text_size(size)
        .line_height(1.0)
        .no_wrap()
        .into_any()
}

/// The image of a custom emoji, or `:name:` while it has none.
pub fn custom_emoji_face(name: &str, image: Option<ImageSource>, size: f32) -> AnyView {
    match image {
        Some(source) => rouge_core::image(source).size(size).into_any(),
        None => text(format!(":{name}:"))
            .small()
            .no_wrap()
            .max_w(px(size * 6.0))
            .overflow_hidden()
            .into_any(),
    }
}

#[component]
pub fn emoji_picker(
    #[prop(into)] on_pick: Callback<(String,)>,
    #[prop(default)] frequent: Vec<(String, u32)>,
    custom: Option<Memo<Vec<CustomEmoji>>>,
    #[prop(default)] shortcodes_only: bool,
    footer: Option<AnyView>,
    #[prop(into)] test_id: Option<String>,
) -> Div {
    let id = test_id.map(Prop::Static);
    let width = if custom.is_some() {
        CARD_WIDTH + Space::X2.px()
    } else {
        CARD_WIDTH
    };
    let available =
        move |emoji: &&Emoji| supported(emoji) && (!shortcodes_only || emoji.shortcode().is_some());
    let added = custom.unwrap_or_else(|| memo(Vec::new));
    let history = frequent.clone();
    let favorites = memo(move || {
        added.with(|custom| {
            let resolve = |(id, _): &(String, u32)| {
                if let Some(emoji) = emojis::get(id).filter(available) {
                    return Some(Entry::Standard(emoji));
                }
                custom
                    .iter()
                    .find(|e| &e.id == id)
                    .cloned()
                    .map(Entry::Custom)
            };
            history
                .iter()
                .filter_map(resolve)
                .take(COLUMNS * 3)
                .collect::<Vec<_>>()
        })
    });
    let mut sections = Vec::new();
    if !favorites.with_untracked(Vec::is_empty) {
        sections.push((("Frequently used", IconName::Timer), favorites));
    }
    for group in Group::iter() {
        let entries = move || {
            group
                .emojis()
                .filter(available)
                .map(Entry::Standard)
                .collect()
        };
        sections.push((heading(group), memo(entries)));
    }
    if custom.is_some() {
        let entries = move || added.get().into_iter().map(Entry::Custom).collect();
        sections.push(((CUSTOM, IconName::Image), memo(entries)));
    }
    let query = signal(String::new());
    let category = signal(sections[0]);
    let highlighted = signal(0usize);
    let term = memo(move || query.with(|query| search::normalize(query)));
    let searching = move || !term.with(String::is_empty);
    let search = EmojiSearch::new(emojis::iter().filter(available));
    let shown = memo(move || {
        let term = term.get();
        if term.is_empty() {
            let ((name, _), entries) = category.get();
            return (name, entries.get());
        }
        let matches = added.with(|custom| search.find(&term, custom, &frequent));
        ("Results", matches)
    });
    effect(move || {
        query.with(|_| ());
        highlighted.set(0);
    });
    let current = memo(move || shown.with(|(_, emoji)| emoji.get(highlighted.get()).cloned()));
    let grid = Grid {
        shown,
        highlighted,
        selected: selector(move || highlighted.get()),
        scroll: virtual_list_handle(),
        on_pick,
    };
    let keys = move |event: &KeyEvent| grid.step(event, searching());
    let active = selector(move || (!searching()).then(|| category.get().1));
    let tabs = sections.into_iter().map(|section| {
        let ((name, icon), _) = section;
        icon_button(icon, name.to_owned())
            .control_size(ControlSize::Small)
            .selected(active.is(Some(section.1)))
            .focus_policy(FocusPolicy::None)
            .on_click(move || {
                query.set(String::new());
                category.set(section);
                highlighted.set(0);
                grid.scroll.scroll_to(Point::ZERO);
            })
    });
    let preview = dynamic(move || {
        current.get().map(|emoji| {
            view! {
                <div flex items_center gap=Space::X2 h=GROUP_HEIGHT min_w=0.0 overflow_hidden>
                    {emoji.face(PREVIEW_EMOJI)}
                    <text small secondary no_wrap>{format!(":{}:", emoji.code())}</text>
                </div>
            }
        })
    });
    view! {
        <div flex col gap=Space::X2 w=width p=Space::X3 test_id?=id.clone() on_key_down=keys>
            <search_field value=query autofocus placeholder="Search emoji" test_id?={id.part("search")}
                 on_key_down=keys on_submit={move |_: String| {
                     if let Some(emoji) = current.get_untracked() {
                         grid.on_pick.call(emoji.value());
                     }
                 }}/>
            <div flex justify_between>{..tabs}</div>
            {emoji_grid(grid, id)}
            {separator().border_color(Ink::BorderSubtle)}
            <div flex items_center justify_between gap=Space::X1>
                {preview}
                {footer}
            </div>
        </div>
    }
}

#[derive(Clone, Copy)]
struct Grid {
    shown: Memo<(&'static str, Vec<Entry>)>,
    highlighted: Signal<usize>,
    selected: Selector<usize>,
    scroll: VirtualListHandle,
    on_pick: Callback<(String,)>,
}

impl Grid {
    fn with_row<T>(self, row: usize, f: impl FnOnce(&[Entry]) -> T) -> T {
        self.shown
            .with(|(_, items)| f(items.chunks(COLUMNS).nth(row).unwrap_or_default()))
    }

    fn row_revision(self, row: usize) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.with_row(row, |items| items.hash(&mut hasher));
        hasher.finish()
    }

    fn step(self, event: &KeyEvent, searching: bool) {
        let Some(last) = self.shown.with(|(_, emoji)| emoji.len().checked_sub(1)) else {
            return;
        };
        let at = self.highlighted.get_untracked().min(last);
        let next = match event.key {
            Key::ArrowDown => (at + COLUMNS).min(last),
            Key::ArrowUp => at.saturating_sub(COLUMNS),
            Key::ArrowRight if !searching => (at + 1).min(last),
            Key::ArrowLeft if !searching => at.saturating_sub(1),
            _ => return,
        };
        self.highlighted.set(next);
        self.scroll.reveal_row(next / COLUMNS, 0.0);
        event.stop_propagation();
    }
}

fn emoji_grid(grid: Grid, test_id: Option<Prop<String>>) -> impl View {
    let rows = move || grid.shown.with(|(_, items)| items.len().div_ceil(COLUMNS));
    let name = move || grid.shown.with(|(name, _)| *name);
    view! {
        <div flex col gap=Space::X1>
            <show when={move || rows() > 0} otherwise={move || no_results(name())}>
                <text caption muted>{name}</text>
            </show>
            <virtual_list rows={rows.revised(move |row| grid.row_revision(row))}
                 row_height=CELL let:row handle=grid.scroll overscan=OVERSCAN
                 w=GRID_WIDTH max_h=px(GRID_HEIGHT)>
                {grid_row(grid, row, test_id.clone())}
            </virtual_list>
        </div>
    }
}

fn no_results(category: &str) -> Div {
    let message = if category == CUSTOM {
        "No custom emoji yet"
    } else {
        "No emoji found"
    };
    view! { <div p=Space::X2><muted_text>{message}</muted_text></div> }
}

fn grid_row(grid: Grid, row: usize, test_id: Option<Prop<String>>) -> Div {
    let cells = untrack(|| grid.with_row(row, <[Entry]>::to_vec))
        .into_iter()
        .enumerate()
        .map(|(column, emoji)| {
            let id = test_id.part(emoji.code());
            grid_cell(grid, row * COLUMNS + column, emoji).when_some(id, Div::test_id)
        });
    view! { <div flex w=GRID_WIDTH h=CELL>{..cells}</div> }
}

fn grid_cell(grid: Grid, position: usize, emoji: Entry) -> Div {
    let highlighted = grid.selected.is(position);
    view! {
        <div flex flex_none items_center justify_center size=CELL rounded=Radius::Inner
             border=1.0 border_color=Color::TRANSPARENT role=AccessRole::Button
             access_label={format!(":{}:", emoji.code())}
             bg={move || if highlighted.get() { Fill::Ground(Ground::Accent) } else { Fill::default() }}>
            {emoji.face(EMOJI_SIZE)}
        </div>
    }
    .on_hover(move |inside| {
        if inside {
            grid.highlighted.set(position);
        }
    })
    .on_activate(move || grid.on_pick.call(emoji.value()))
}

const fn heading(group: Group) -> (&'static str, IconName) {
    match group {
        Group::SmileysAndEmotion => ("Smileys & emotion", IconName::Smile),
        Group::PeopleAndBody => ("People & body", IconName::Users),
        Group::AnimalsAndNature => ("Animals & nature", IconName::Leaf),
        Group::FoodAndDrink => ("Food & drink", IconName::Coffee),
        Group::TravelAndPlaces => ("Travel & places", IconName::Plane),
        Group::Activities => ("Activities", IconName::Trophy),
        Group::Objects => ("Objects", IconName::Lightbulb),
        Group::Symbols => ("Symbols", IconName::Heart),
        Group::Flags => ("Flags", IconName::Flag),
    }
}

const CUSTOM: &str = "Custom emoji";
const COLUMNS: usize = 8;
const CELL: f32 = GROUP_HEIGHT;
const GRID_WIDTH: f32 = CELL * COLUMNS as f32;
const EMOJI_SIZE: f32 = ICON_SIZE_LARGE;
const PREVIEW_EMOJI: f32 = Space::X6.px();
const GRID_HEIGHT: f32 = 60.0 * UNIT;
const MAX_RESULTS: usize = COLUMNS * 12;
const OVERSCAN: usize = 2;
