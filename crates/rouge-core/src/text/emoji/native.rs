use super::super::{GlyphImage, GlyphKey, PositionedGlyph};
use parley::Line;
use std::ops::Range;

pub(in crate::text) type Renderer = ();
pub(in crate::text) type Ranges = [(Range<usize>, &'static str); 0];
pub(in crate::text) type Sequence = ();
pub(in crate::text) type Glyph = ();

#[expect(clippy::trivially_copy_pass_by_ref)]
pub(in crate::text) fn rasterize(
    _: &Renderer,
    _: &PositionedGlyph<'_>,
    _: &GlyphKey,
) -> Option<GlyphImage> {
    None
}

pub(in crate::text) fn retain(_: Vec<(Range<usize>, &'static str)>) -> Ranges {
    []
}

#[expect(clippy::trivially_copy_pass_by_ref)]
pub(in crate::text) fn key(_: &Glyph) -> Sequence {}

pub(in crate::text) fn glyphs(
    _: &Line<'_, u16>,
    _: &[(Range<usize>, &'static str)],
) -> impl FnMut(f32) -> Glyph {
    |_| ()
}
