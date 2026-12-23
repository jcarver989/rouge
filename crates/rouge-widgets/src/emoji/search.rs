use super::{CustomEmoji, Entry, MAX_RESULTS};
use emojis::Emoji;
use nucleo_matcher::pattern::{
    AtomKind::Fuzzy, CaseMatching::Ignore, Normalization::Smart, Pattern,
};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use std::cmp::Reverse;

const FREQUENCY: &str = include_str!("frequency.txt");

pub(crate) struct EmojiSearch(Vec<(&'static Emoji, String)>);

pub(crate) fn normalize(query: &str) -> String {
    query.trim().trim_matches(':').trim().to_lowercase()
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum MatchKind {
    Exact,
    Personal(usize),
    Popular(usize),
    Prefix,
    NamePrefix,
    WordBoundary,
    Substring,
    Fuzzy(Reverse<u32>),
}

impl EmojiSearch {
    pub(crate) fn new(emoji: impl Iterator<Item = &'static Emoji>) -> Self {
        Self(emoji.map(|e| (e, e.name().to_lowercase())).collect())
    }

    pub(crate) fn find(
        &self,
        term: &str,
        custom: &[CustomEmoji],
        frequent: &[(String, u32)],
    ) -> Vec<Entry> {
        if term.is_empty() {
            return custom
                .iter()
                .cloned()
                .map(Entry::Custom)
                .chain(self.0.iter().map(|(emoji, _)| Entry::Standard(emoji)))
                .take(MAX_RESULTS)
                .collect();
        }
        let short = matches!(term.chars().count(), 2 | 3);
        let prefix = |id: &str| {
            if !short {
                return MatchKind::Prefix;
            }
            if let Some(index) = frequent
                .iter()
                .position(|(key, count)| key == id && *count >= 2)
            {
                return MatchKind::Personal(index);
            }
            FREQUENCY
                .lines()
                .position(|line| line.split_whitespace().any(|glyph| glyph == id))
                .map_or(MatchKind::Prefix, MatchKind::Popular)
        };
        let pattern = Pattern::new(term, Ignore, Smart, Fuzzy);
        let (mut matcher, mut buf) = (Matcher::new(Config::DEFAULT), Vec::new());
        let mut rank = |key: &str, id: Option<&str>| {
            let boundary =
                |(i, _): (usize, &str)| key[..i].ends_with(|c: char| !c.is_alphanumeric());
            let kind = match key.find(term) {
                Some(0) if key == term => MatchKind::Exact,
                Some(0) => id.map_or(MatchKind::NamePrefix, prefix),
                Some(_) if key.match_indices(term).any(boundary) => MatchKind::WordBoundary,
                Some(_) => MatchKind::Substring,
                None => MatchKind::Fuzzy(Reverse(
                    pattern.score(Utf32Str::new(key, &mut buf), &mut matcher)?,
                )),
            };
            Some((kind, key.chars().count()))
        };
        let mut results = Vec::new();
        for (emoji, name) in &self.0 {
            let name = rank(name, None);
            let keys = emoji
                .shortcodes()
                .filter_map(|key| rank(key, Some(emoji.as_str())));
            if let Some(best) = keys.chain(name).min() {
                results.push((best, Entry::Standard(emoji)));
            }
        }
        for emoji in custom {
            if let Some(best) = rank(&emoji.name.to_lowercase(), Some(&emoji.id)) {
                results.push((best, Entry::Custom(emoji.clone())));
            }
        }
        results.sort_by(|a, b| a.0.cmp(&b.0));
        results.truncate(MAX_RESULTS);
        results.into_iter().map(|(_, entry)| entry).collect()
    }
}
