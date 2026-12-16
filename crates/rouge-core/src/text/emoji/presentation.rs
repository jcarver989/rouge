use super::{TextSystem, enabled};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

pub(in crate::text) fn ranges(
    system: &mut TextSystem,
    text: &str,
) -> Vec<(Range<usize>, &'static str)> {
    if text.is_ascii() || !enabled(system) {
        return Vec::new();
    }
    text.grapheme_indices(true)
        .filter_map(|(start, cluster)| {
            if cluster.is_ascii() {
                return None;
            }
            let sequence = emojis::get(cluster)?.as_str();
            (sequence == cluster).then_some((start..start + cluster.len(), sequence))
        })
        .collect()
}
