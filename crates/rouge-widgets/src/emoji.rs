use crate::components::{ControlSize, icon_button, muted_text};
use crate::icon::IconName;
use crate::picker::fuzzy_filter;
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
use rouge_reactive::{
    Callback, Memo, ReadSignal, Selector, Signal, effect, memo, selector, signal, untrack,
};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

pub(crate) fn supported(emoji: &Emoji) -> bool {
    emoji.emoji_version() <= EmojiVersion::new(17, 0)
}

/// An emoji that an application adds to the standard ones. Picking it gives `:name:`. A cell reads `image` when it
/// shows, so an application can load the image then.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct CustomEmoji {
    pub name: String,
    pub image: Memo<Option<ImageSource>>,
}

#[derive(Clone, PartialEq)]
enum Entry {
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
            Self::Standard(emoji) => code(emoji),
            Self::Custom(emoji) => &emoji.name,
        }
    }

    fn face(&self, size: f32) -> AnyView {
        match self {
            Self::Standard(emoji) => glyph(emoji.as_str(), size),
            Self::Custom(emoji) => {
                let CustomEmoji { name, image } = emoji.clone();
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
    #[prop(default)] frequent: Vec<&'static str>,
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
    let frequent: Vec<_> = frequent
        .into_iter()
        .filter_map(emojis::get_by_shortcode)
        .filter(|emoji| supported(emoji))
        .map(Entry::Standard)
        .collect();
    let sections: Rc<[_]> = (!frequent.is_empty())
        .then_some(("Frequently used", IconName::Timer, frequent))
        .into_iter()
        .chain(Group::iter().map(|group| {
            let (name, icon) = heading(group);
            let emoji = group.emojis().filter(available).map(Entry::Standard);
            (name, icon, emoji.collect())
        }))
        .collect();
    let everything: Rc<[_]> = emojis::iter()
        .filter(available)
        .map(|emoji| {
            let codes: Vec<_> = emoji.shortcodes().collect();
            (emoji, format!("{} {}", codes.join(" "), emoji.name()))
        })
        .collect();
    let added = move || custom.map_or_else(Vec::new, |custom| custom.get());
    let (query, category, highlighted) = (signal(String::new()), signal(0usize), signal(0usize));
    let searching = move || !query.with(|query| query.trim().is_empty());
    let shown = {
        let sections = sections.clone();
        memo(move || {
            let added = added();
            if !searching() {
                return match sections.get(category.get()) {
                    Some((name, _, emoji)) => (*name, emoji.clone()),
                    None => (CUSTOM, added.into_iter().map(Entry::Custom).collect()),
                };
            }
            let mut matches = Vec::new();
            let keys = everything.iter().map(|(_, key)| key);
            let keys: Vec<_> = keys.chain(added.iter().map(|emoji| &emoji.name)).collect();
            query.with(|query| fuzzy_filter(query, keys.into_iter(), &mut matches));
            let found = matches.into_iter().take(MAX_RESULTS);
            let found = found.map(|index| match everything.get(index) {
                Some((emoji, _)) => Entry::Standard(emoji),
                None => Entry::Custom(added[index - everything.len()].clone()),
            });
            ("Results", found.collect())
        })
    };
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
    let keys = move |key: &Key| grid.step(key, searching());
    let active = selector(move || (!searching()).then(|| category.get()));
    let tabs = sections.iter().map(|(name, icon, _)| (*name, *icon));
    let tabs = tabs.chain(custom.map(|_| (CUSTOM, IconName::Image)));
    let tabs = tabs.enumerate().map(|(index, (name, icon))| {
        icon_button(icon, name.to_owned())
            .control_size(ControlSize::Small)
            .selected(active.is(Some(index)))
            .focus_policy(FocusPolicy::None)
            .on_click(move || {
                query.set(String::new());
                category.set(index);
                grid.reset();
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
        <div flex col gap=Space::X2 w=width p=Space::X3 test_id?=id.clone()
             on_key_down={move |event| {
                 if keys(&event.key) {
                     event.stop_propagation();
                 }
             }}>
            <search_field value=query autofocus placeholder="Search emoji" test_id?={id.part("search")}
                 on_key_down={move |event: &KeyEvent| {
                     if keys(&event.key) {
                         event.stop_propagation();
                     }
                 }}
                 on_submit={move |_: String| {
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
    fn rows(self) -> usize {
        self.shown.with(|(_, emoji)| emoji.len().div_ceil(COLUMNS))
    }

    fn row(self, row: usize) -> Vec<Entry> {
        self.shown.with(|(_, emoji)| row_of(emoji, row).to_vec())
    }

    fn row_revision(self, row: usize) -> u64 {
        let mut hasher = DefaultHasher::new();
        for emoji in self.row(row) {
            match emoji {
                Entry::Standard(emoji) => emoji.as_str().hash(&mut hasher),
                Entry::Custom(emoji) => emoji.hash(&mut hasher),
            }
        }
        hasher.finish()
    }

    fn step(self, key: &Key, searching: bool) -> bool {
        let Some(last) = self.shown.with(|(_, emoji)| emoji.len().checked_sub(1)) else {
            return false;
        };
        let at = self.highlighted.get_untracked().min(last);
        let Some(next) = next_highlight(key, at, last, searching) else {
            return false;
        };
        self.highlighted.set(next);
        self.scroll.reveal_row(next / COLUMNS, 0.0);
        true
    }

    fn reset(self) {
        self.highlighted.set(0);
        self.scroll.scroll_to(Point::ZERO);
    }
}

fn next_highlight(key: &Key, at: usize, last: usize, searching: bool) -> Option<usize> {
    match key {
        Key::ArrowDown => Some((at + COLUMNS).min(last)),
        Key::ArrowUp => Some(at.saturating_sub(COLUMNS)),
        Key::ArrowRight if !searching => Some((at + 1).min(last)),
        Key::ArrowLeft if !searching => Some(at.saturating_sub(1)),
        _ => None,
    }
}

fn row_of(emoji: &[Entry], row: usize) -> &[Entry] {
    let start = (row * COLUMNS).min(emoji.len());
    &emoji[start..(start + COLUMNS).min(emoji.len())]
}

fn emoji_grid(grid: Grid, test_id: Option<Prop<String>>) -> impl View {
    let name = move || grid.shown.with(|(name, _)| *name);
    view! {
        <div flex col gap=Space::X1>
            <show when={move || grid.rows() > 0} otherwise={move || no_results(name())}>
                <text caption muted>{name}</text>
            </show>
            <virtual_list rows={(move || grid.rows()).revised(move |row| grid.row_revision(row))}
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
    let cells = untrack(|| grid.row(row))
        .into_iter()
        .enumerate()
        .map(|(column, emoji)| {
            let id = test_id.part(emoji.code());
            grid_cell(grid, row * COLUMNS + column, emoji).when_some(id, Div::test_id)
        });
    view! { <div flex w=GRID_WIDTH h=CELL>{..cells}</div> }
}

fn grid_cell(grid: Grid, position: usize, emoji: Entry) -> Div {
    cell(&emoji, grid.selected.is(position))
        .on_hover(move |inside| {
            if inside {
                grid.highlighted.set(position);
            }
        })
        .on_activate(move || grid.on_pick.call(emoji.value()))
}

pub(crate) fn code(emoji: &Emoji) -> &str {
    emoji.shortcode().unwrap_or(emoji.name())
}

fn cell(emoji: &Entry, highlighted: ReadSignal<bool>) -> Div {
    view! {
        <div flex flex_none items_center justify_center size=CELL rounded=Radius::Inner
             border=1.0 border_color=Color::TRANSPARENT role=AccessRole::Button
             access_label={format!(":{}:", emoji.code())}
             bg={move || if highlighted.get() { Fill::Ground(Ground::Accent) } else { Fill::default() }}>
            {emoji.face(EMOJI_SIZE)}
        </div>
    }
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
