use nucleo_matcher::{
    Config, Matcher, Utf32Str,
    pattern::{CaseMatching, Normalization, Pattern},
};
use std::cmp::Reverse;
use std::ops::Range;

pub fn fuzzy_filter<T: AsRef<str>>(
    query: &str,
    keys: impl ExactSizeIterator<Item = T>,
    output: &mut Vec<usize>,
) {
    output.clear();
    if query.trim().is_empty() {
        output.extend(0..keys.len());
        return;
    }
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);
    let mut haystack = Vec::new();
    let mut scored: Vec<(u32, usize)> = keys
        .enumerate()
        .filter_map(|(index, key)| {
            let score = pattern.score(Utf32Str::new(key.as_ref(), &mut haystack), &mut matcher)?;
            Some((score, index))
        })
        .collect();
    scored.sort_by_key(|&(score, _)| Reverse(score));
    output.extend(scored.into_iter().map(|(_, index)| index));
}

pub(super) fn fuzzy_ranges(query: &str, text: &str) -> Vec<Range<usize>> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    let (mut matcher, mut buf, mut found) = (Matcher::new(Config::DEFAULT), Vec::new(), Vec::new());
    let utf32 = Utf32Str::new(text, &mut buf);
    for atom in &Pattern::parse(query, CaseMatching::Smart, Normalization::Smart).atoms {
        atom.indices(utf32, &mut matcher, &mut found);
    }
    found.sort_unstable();
    found.dedup();
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for (ci, (start, ch)) in text.char_indices().enumerate() {
        if found.binary_search(&(ci as u32)).is_ok() {
            let end = start + ch.len_utf8();
            match ranges.last_mut() {
                Some(last) if last.end == start => last.end = end,
                _ => ranges.push(start..end),
            }
        }
    }
    ranges
}
