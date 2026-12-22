use super::{CustomEmoji, Entry, MAX_RESULTS};
use emojis::Emoji;
use nucleo_matcher::pattern::{
    AtomKind::Fuzzy, CaseMatching::Ignore, Normalization::Smart, Pattern,
};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use std::cmp::Reverse;
use std::iter::once;

pub(super) struct EmojiSearch(Vec<(&'static Emoji, String)>);

pub(super) fn normalize(query: &str) -> String {
    query.trim().trim_matches(':').trim().to_lowercase()
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum MatchKind {
    Prefix,
    WordBoundary,
    Substring,
    Fuzzy(Reverse<u32>),
}

impl EmojiSearch {
    pub(super) fn new(emoji: impl Iterator<Item = &'static Emoji>) -> Self {
        Self(emoji.map(|e| (e, e.name().to_lowercase())).collect())
    }

    pub(super) fn find(&self, term: &str, custom: &[CustomEmoji]) -> Vec<Entry> {
        let pattern = Pattern::new(term, Ignore, Smart, Fuzzy);
        let (mut matcher, mut buf) = (Matcher::new(Config::DEFAULT), Vec::new());
        let mut rank = |key: &str| {
            let boundary =
                |(i, _): (usize, &str)| key[..i].ends_with(|c: char| !c.is_alphanumeric());
            let kind = match key.find(term) {
                Some(0) => MatchKind::Prefix,
                Some(_) if key.match_indices(term).any(boundary) => MatchKind::WordBoundary,
                Some(_) => MatchKind::Substring,
                None => MatchKind::Fuzzy(Reverse(
                    pattern.score(Utf32Str::new(key, &mut buf), &mut matcher)?,
                )),
            };
            Some((kind, key.chars().count()))
        };
        let mut matches = Vec::new();
        for (emoji, name) in &self.0 {
            let keys = emoji.shortcodes().chain(once(name.as_str()));
            if let Some(best) = keys.filter_map(&mut rank).min() {
                matches.push((best, Entry::Standard(emoji)));
            }
        }
        for emoji in custom {
            if let Some(best) = rank(&emoji.name.to_lowercase()) {
                matches.push((best, Entry::Custom(emoji.clone())));
            }
        }
        matches.sort_by(|a, b| a.0.cmp(&b.0));
        matches.truncate(MAX_RESULTS);
        matches.into_iter().map(|(_, entry)| entry).collect()
    }
}
