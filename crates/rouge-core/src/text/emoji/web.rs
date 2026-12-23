use super::super::{GlyphImage, GlyphKey, PositionedGlyph, ShapeCache, TextSystem};
use parley::{Cluster, Layout, Line};
use rouge_editor::ATOM_CHAR;
use rustc_hash::FxHashMap;
use std::ops::Range;
use swash::text::{Category, Codepoint};
use unicode_segmentation::UnicodeSegmentation;

type EmojiFn = dyn Fn(&'static str, f32, f32) -> Option<GlyphImage>;
type SymbolFn<T> = dyn Fn(&str, f32) -> Option<T>;

#[derive(Default)]
pub(in crate::text) struct Renderer {
    pub(super) emoji: Option<Box<EmojiFn>>,
    measure: Option<Box<SymbolFn<f32>>>,
    symbol: Option<Box<SymbolFn<GlyphImage>>>,
}

pub(in crate::text) type Ranges = FxHashMap<Range<usize>, Glyph>;
pub(in crate::text) type Sequence = Option<&'static str>;

#[derive(Clone, Copy, Default)]
pub(in crate::text) struct Glyph {
    sequence: Sequence,
    pub(in crate::text) symbol: Option<char>,
    advance: f32,
}

impl TextSystem {
    pub fn set_emoji_renderer(
        &mut self,
        render: impl Fn(&'static str, f32, f32) -> Option<GlyphImage> + 'static,
    ) {
        self.canvas_renderer.emoji = Some(Box::new(render));
        self.cache = ShapeCache::default();
    }

    pub fn set_symbol_renderer(
        &mut self,
        measure: impl Fn(&str, f32) -> Option<f32> + 'static,
        render: impl Fn(&str, f32) -> Option<GlyphImage> + 'static,
    ) {
        self.canvas_renderer.measure = Some(Box::new(measure));
        self.canvas_renderer.symbol = Some(Box::new(render));
        self.cache = ShapeCache::default();
    }
}

fn symbol(grapheme: &str) -> Option<char> {
    let ch = grapheme.parse::<char>().ok()?;
    if ch.is_ascii() || ch == ATOM_CHAR {
        return None;
    }
    matches!(
        ch.category(),
        Category::CurrencySymbol
            | Category::MathSymbol
            | Category::OtherSymbol
            | Category::ModifierSymbol
    )
    .then_some(ch)
}

pub(in crate::text) fn retain(emoji: &[(Range<usize>, &'static str)]) -> Ranges {
    let mut ranges = Ranges::default();
    for (range, sequence) in emoji {
        ranges.entry(range.clone()).or_default().sequence = Some(sequence);
    }
    ranges
}

impl Renderer {
    pub(in crate::text) fn symbol_spacing(
        &self,
        text: &str,
        layout: &mut Layout<u16>,
        ranges: &mut Ranges,
    ) -> Vec<(Range<usize>, f32)> {
        let Some(measure) = &self.measure else {
            return Vec::new();
        };
        if text.is_ascii() {
            return Vec::new();
        }
        text.grapheme_indices(true)
            .filter_map(|(start, grapheme)| {
                let ch = symbol(grapheme)?;
                let range = start..start + grapheme.len();
                if ranges.contains_key(&range) {
                    return None;
                }
                if layout.is_empty() {
                    layout.break_all_lines(None);
                }
                let cluster = Cluster::from_byte_index(layout, start)?;
                if cluster.text_range() != range || !cluster.glyphs().map(|g| g.id).eq([0]) {
                    return None;
                }
                let width = measure(grapheme, cluster.run().font_size())
                    .filter(|w| w.is_finite() && *w > 0.0)?;
                ranges.entry(range.clone()).or_default().symbol = Some(ch);
                Some((range, width - cluster.advance()))
            })
            .collect()
    }
}

pub(in crate::text) fn rasterize(
    renderer: &Renderer,
    glyph: &PositionedGlyph<'_>,
    key: &GlyphKey,
) -> Option<GlyphImage> {
    let size = f32::from_bits(key.size_bits);
    if let Some(ch) = key.symbol {
        return renderer.symbol.as_ref()?(ch.encode_utf8(&mut [0; 4]), size);
    }
    renderer.emoji.as_ref()?(
        key.emoji?,
        size,
        glyph.emoji.advance * size / glyph.font_size,
    )
}

pub(in crate::text) fn key(glyph: &Glyph) -> Sequence {
    glyph.sequence
}

pub(in crate::text) fn glyphs(line: &Line<'_, u16>, ranges: &Ranges) -> impl FnMut(f32) -> Glyph {
    let mut glyphs = (!ranges.is_empty()).then(|| {
        line.runs()
            .flat_map(|run| run.visual_clusters())
            .flat_map(|cluster| {
                let count = cluster.glyphs().count();
                let glyph = ranges.get(&cluster.text_range()).filter(|_| count == 1);
                std::iter::repeat_n(glyph.copied().unwrap_or_default(), count)
            })
    });
    move |advance| Glyph {
        advance,
        ..glyphs.as_mut().and_then(Iterator::next).unwrap_or_default()
    }
}
