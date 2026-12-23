use crate::emoji::search::{self, EmojiSearch};
use crate::emoji::{CustomEmoji, Entry, supported};
use crate::picker::PickerItem;
use rouge_reactive::{Callback, Memo, Signal, memo, signal};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CompletionKind {
    Text,
    Mention,
    Shortcode,
}

#[derive(Clone)]
pub struct Trigger {
    pub(crate) character: Option<char>,
    pub(crate) kind: CompletionKind,
    pub(crate) at_start: bool,
    pub(crate) empty: String,
    pub(crate) items: Rc<dyn Fn(Memo<String>) -> Vec<PickerItem>>,
    pub(crate) ranked: bool,
    pub(crate) on_pick: Callback<(String,)>,
}

impl Trigger {
    pub fn new(character: char, items: impl Fn() -> Vec<PickerItem> + 'static) -> Self {
        Self {
            character: Some(character),
            kind: CompletionKind::Text,
            at_start: false,
            empty: "No matches".to_owned(),
            items: Rc::new(move |_| items()),
            ranked: false,
            on_pick: Callback::default(),
        }
    }

    pub fn shortcodes(character: char, items: impl Fn() -> Vec<PickerItem> + 'static) -> Self {
        Self {
            kind: CompletionKind::Shortcode,
            ..Self::new(character, items)
        }
    }

    pub fn emoji() -> Self {
        Self::emoji_with(memo(Vec::new), signal(Vec::new()), |_| {})
    }

    pub fn emoji_with(
        custom: Memo<Vec<CustomEmoji>>,
        frequent: Signal<Vec<(String, u32)>>,
        on_pick: impl Into<Callback<(String,)>>,
    ) -> Self {
        let search = EmojiSearch::new(emojis::iter().filter(|emoji| supported(emoji)));
        let items = move |query: Memo<String>| {
            let term = search::normalize(&query.get());
            custom
                .with(|custom| {
                    frequent.with_untracked(|history| search.find(&term, custom, history))
                })
                .into_iter()
                .map(Entry::completion)
                .collect()
        };
        Self {
            character: Some(':'),
            kind: CompletionKind::Shortcode,
            at_start: false,
            empty: "No emoji found".into(),
            items: Rc::new(items),
            ranked: true,
            on_pick: on_pick.into(),
        }
    }

    pub fn mentions(character: char, items: impl Fn() -> Vec<PickerItem> + 'static) -> Self {
        Self {
            kind: CompletionKind::Mention,
            ..Self::new(character, items)
        }
    }

    pub fn word_mentions(items: impl Fn(&str) -> Vec<PickerItem> + 'static) -> Self {
        Self {
            character: None,
            kind: CompletionKind::Mention,
            at_start: false,
            empty: String::new(),
            items: Rc::new(move |query| query.with(|word| items(word))),
            ranked: true,
            on_pick: Callback::default(),
        }
    }

    pub fn at_start(mut self) -> Self {
        self.at_start = true;
        self
    }

    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }
}
