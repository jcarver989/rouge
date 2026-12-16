use super::super::{GlyphImage, GlyphKey, PositionedGlyph, ShapeCache, TextSystem};
use parley::Line;
use std::ops::Range;
use std::rc::Rc;

pub(in crate::text) type Renderer =
    Option<Box<dyn Fn(&'static str, f32, f32) -> Option<GlyphImage>>>;
pub(in crate::text) type Ranges = Rc<[(Range<usize>, &'static str)]>;
pub(in crate::text) type Sequence = Option<&'static str>;
pub(in crate::text) type Glyph = (Sequence, f32);

impl TextSystem {
    pub fn set_emoji_renderer(
        &mut self,
        render: impl Fn(&'static str, f32, f32) -> Option<GlyphImage> + 'static,
    ) {
        self.emoji_renderer = Some(Box::new(render));
        self.cache = ShapeCache::default();
    }
}

pub(in crate::text) fn rasterize(
    renderer: &Renderer,
    glyph: &PositionedGlyph<'_>,
    key: &GlyphKey,
) -> Option<GlyphImage> {
    let sequence = key.emoji?;
    let (_, advance) = glyph.emoji;
    let size = f32::from_bits(key.size_bits);
    renderer.as_ref()?(sequence, size, advance * size / glyph.font_size)
}

pub(in crate::text) fn retain(ranges: Vec<(Range<usize>, &'static str)>) -> Ranges {
    ranges.into()
}

pub(in crate::text) fn key(glyph: &Glyph) -> Sequence {
    glyph.0
}

pub(in crate::text) fn glyphs(
    line: &Line<'_, u16>,
    sequences: &[(Range<usize>, &'static str)],
) -> impl FnMut(f32) -> Glyph {
    let mut emoji = (!sequences.is_empty()).then(|| {
        line.runs()
            .flat_map(|run| run.visual_clusters())
            .flat_map(|cluster| {
                let range = cluster.text_range();
                let count = cluster.glyphs().count();
                let index = sequences.partition_point(|(r, _)| r.start < range.start);
                let sequence = sequences
                    .get(index)
                    .filter(|(r, _)| count == 1 && *r == range)
                    .map(|(_, sequence)| *sequence);
                std::iter::repeat_n(sequence, count)
            })
    });
    move |advance| (emoji.as_mut().and_then(Iterator::next).flatten(), advance)
}
