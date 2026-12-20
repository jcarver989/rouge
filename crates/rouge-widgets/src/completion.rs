use crate::emoji::{CustomEmoji, code, supported};
use crate::picker::PickerItem;
use rouge_core::editor::ATOM_CHAR;
use rouge_reactive::Memo;
use std::ops::Range;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CompletionKind {
    Text,
    Mention,
    Shortcode,
}

#[derive(Clone)]
pub struct Trigger {
    pub(crate) character: char,
    pub(crate) kind: CompletionKind,
    at_start: bool,
    pub(crate) empty: String,
    pub(crate) items: Rc<dyn Fn() -> Vec<PickerItem>>,
}

impl Trigger {
    pub fn new(character: char, items: impl Fn() -> Vec<PickerItem> + 'static) -> Self {
        Self {
            character,
            kind: CompletionKind::Text,
            at_start: false,
            empty: "No matches".to_owned(),
            items: Rc::new(items),
        }
    }

    pub fn shortcodes(character: char, items: impl Fn() -> Vec<PickerItem> + 'static) -> Self {
        Self {
            kind: CompletionKind::Shortcode,
            ..Self::new(character, items)
        }
    }

    pub fn emoji() -> Self {
        Self::shortcodes(':', || {
            emojis::iter()
                .filter(|emoji| supported(emoji))
                .map(|emoji| {
                    let codes: Vec<_> = emoji.shortcodes().collect();
                    PickerItem::new(emoji.as_str(), format!(":{}:", code(emoji)))
                        .prefix(emoji.as_str())
                        .keywords(codes.join(" "))
                })
                .collect()
        })
        .empty("No emoji found")
    }

    #[must_use]
    pub fn prepend(mut self, extra: impl Fn() -> Vec<PickerItem> + 'static) -> Self {
        let base = self.items;
        self.items = Rc::new(move || {
            let mut items = extra();
            items.extend(base());
            items
        });
        self
    }

    #[must_use]
    pub fn custom_emoji(self, custom: Memo<Vec<CustomEmoji>>) -> Self {
        self.prepend(move || {
            custom.with(|custom| {
                custom
                    .iter()
                    .map(|emoji| {
                        let shortcode = format!(":{}:", emoji.name);
                        PickerItem::new(shortcode.clone(), shortcode).picture(emoji.image)
                    })
                    .collect()
            })
        })
    }

    pub fn mentions(character: char, items: impl Fn() -> Vec<PickerItem> + 'static) -> Self {
        Self {
            kind: CompletionKind::Mention,
            ..Self::new(character, items)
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) trigger: usize,
    pub(crate) range: Range<usize>,
}

impl Token {
    pub(crate) fn at(text: &str, cursor: usize, triggers: &[Trigger]) -> Option<Self> {
        let before = text.get(..cursor)?;
        let start = before
            .char_indices()
            .rev()
            .find(|(_, character)| character.is_whitespace() || *character == ATOM_CHAR)
            .map_or(0, |(space, character)| space + character.len_utf8());
        let first = before[start..].chars().next()?;
        let trigger = triggers
            .iter()
            .position(|trigger| trigger.character == first && (!trigger.at_start || start == 0))?;
        Some(Self {
            trigger,
            range: start..cursor,
        })
    }
}
