use crate::atlas::PerFormat;
pub(crate) mod blur;
mod cache;
mod damage;
mod records;

use crate::effect::{EffectDraw, same_source};
use crate::gpu::{PipelineDesc, begin_pass, create_pipeline};
use crate::scene::{BatchTexture, DrawList, DrawLists, Instance, ListKey};
use crate::surface::{AlphaMode, BufferRef, Origin, SurfaceId, Surfaces};
use crate::{
    Affine, AtlasUploads, AtlasWrite, Color, Corners, Gpu, ImageData, ImageFormat, Point, Rect,
};
use blur::{
    BlurGeometry, BlurKind, BlurPass, Kernel, MAX_BLUR_LEVELS, SCRATCH_PADDING, Source, fit,
    scratch_dims,
};
use cache::{
    BackdropTarget, CachedImage, GROUP_TEXTURE_STEP, GroupTarget, Images, Instances, QUADS, Stamp,
    Target, Textures, write_region,
};
use damage::{DIRECT_DAMAGE, Damage, DamageKey};
use records::{
    DrawRecord, EffectRecord, Layer, Mapping, PAGE_BYTES, Record, Records, RegionRecord,
    records_buffer, texel_bounds, texels,
};
use rustc_hash::{FxHashMap, FxHasher};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::collections::hash_map::Entry;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::hash::{Hash, Hasher};
use std::mem::{replace, take};
use std::ops::Range;
use std::ptr;
use std::rc::Rc;
use wgpu::{
    BindGroup, BindGroupLayout, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType,
    BlendState, Buffer, BufferBindingType, BufferSize, Color as ClearColor, CommandEncoder,
    CommandEncoderDescriptor, Device, FilterMode, LoadOp, PipelineLayout, PipelineLayoutDescriptor,
    PollType, Queue, RenderPass, RenderPipeline, SamplerBindingType, SamplerDescriptor,
    ShaderModule, ShaderModuleDescriptor, ShaderSource, ShaderStages, TextureFormat,
    TextureSampleType, TextureUsages, TextureView, TextureViewDescriptor, TextureViewDimension,
    VertexBufferLayout, VertexStepMode,
};

const COMMON_WGSL: &str = include_str!("shaders/common.wgsl");
const PRIMITIVE_WGSL: &str = include_str!("shaders/primitive.wgsl");
const EFFECT_WGSL: &str = include_str!("shaders/effect.wgsl");
const FULLSCREEN_WGSL: &str = include_str!("shaders/fullscreen.wgsl");
const UNBOUNDED_MARGIN: f32 = 1.0e9;
const IDLE_SECONDS: f64 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
    pub scale: f32,
}

impl Viewport {
    pub const fn new(width: u32, height: u32, scale: f32) -> Self {
        Viewport {
            width,
            height,
            scale,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub transform: Affine,
    pub opacity: f32,
    pub scissor: Option<Rect>,
    pub offset: Option<(i32, i32)>,
    pub fill: [f32; 4],
    pub radii: Corners,
}

impl Default for Node {
    fn default() -> Self {
        Node {
            transform: Affine::IDENTITY,
            opacity: 1.0,
            scissor: None,
            offset: None,
            fill: [0.0; 4],
            radii: Corners::ZERO,
        }
    }
}

impl Node {
    fn shift(&self) -> Point {
        let (x, y) = self.offset.unwrap_or_default();
        Point::new(x as f32, y as f32)
    }

    fn hash_into<T: Hasher>(&self, hasher: &mut T) {
        let Affine { a, b, c, d, tx, ty } = self.transform;
        [a, b, c, d, tx, ty, self.opacity]
            .map(f32::to_bits)
            .hash(hasher);
        self.scissor
            .map(|rect| rect.to_array().map(f32::to_bits))
            .hash(hasher);
        self.offset.hash(hasher);
        self.fill.map(f32::to_bits).hash(hasher);
        self.radii.to_array().map(f32::to_bits).hash(hasher);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerDraw {
    pub node: u32,
    pub list: Option<ListKey>,
    pub backdrop: Option<u32>,
}

impl LayerDraw {
    pub fn new(node: u32, list: ListKey) -> Self {
        LayerDraw {
            node,
            list: Some(list),
            backdrop: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group {
    pub node: u32,
    pub key: u64,
    pub effect: Option<u32>,
    pub len: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceDraw {
    pub node: u32,
    pub id: SurfaceId,
    pub bounds: Rect,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Draw(LayerDraw),
    Group(Group),
    Surface(SurfaceDraw),
}

#[derive(Clone, Copy)]
pub struct Scene<'a> {
    pub nodes: &'a [Node],
    pub effects: &'a [EffectDraw],
    pub commands: &'a [Command],
    pub lists: &'a DrawLists,
}

#[derive(Clone, Copy)]
struct Summary {
    fingerprint: u64,
    extent: Rect,
}

struct Content {
    bounds: Rect,
    signature: u64,
}

impl<'a> Scene<'a> {
    fn node(&self, index: u32) -> Option<&'a Node> {
        self.nodes.get(index as usize)
    }

    fn effect(&self, index: Option<u32>) -> Option<&'a EffectDraw> {
        self.effects.get(index? as usize)
    }

    fn next(&self, index: usize) -> usize {
        match &self.commands[index] {
            Command::Group(group) => index + 1 + group.len as usize,
            Command::Draw(_) | Command::Surface(_) => index + 1,
        }
    }

    fn direct(&self, index: usize) -> bool {
        let Command::Group(group) = &self.commands[index] else {
            return false;
        };
        self.node(group.node)
            .is_none_or(|node| node.offset.is_none())
    }

    fn summary(&self, index: usize, scale: f32, surfaces: &Surfaces) -> Option<Summary> {
        match &self.commands[index] {
            Command::Draw(draw) => self.draw_summary(draw, scale),
            Command::Surface(draw) => self.surface_summary(draw, scale, surfaces),
            Command::Group(group) => {
                let content = self.content(index, scale, surfaces)?;
                if self.direct(index) {
                    return Some(Summary {
                        fingerprint: content.signature,
                        extent: content.bounds,
                    });
                }
                self.group_summary(group, &content, scale)
            }
        }
    }

    fn draw_summary(&self, draw: &LayerDraw, scale: f32) -> Option<Summary> {
        let node = self.node(draw.node).filter(|node| node.opacity > 0.0)?;
        let list = draw.list.and_then(|key| self.lists.get(key));
        let backdrop = self.effect(draw.backdrop);
        let drawn = list
            .and_then(DrawList::extent)
            .map(|extent| device_rect(&node.transform, &extent, scale).inflate(1.0));
        let behind = backdrop.map(|backdrop| {
            let reach = backdrop.bounds.inflate(backdrop.effect.margin());
            device_rect(&node.transform, &reach, scale)
        });
        let reach = match (drawn, behind) {
            (Some(drawn), Some(behind)) => drawn.union(&behind),
            (drawn, behind) => drawn.or(behind)?,
        };
        let extent = within(reach, node.scissor)?;
        let mut hasher = FxHasher::default();
        (0u8, list.map(|list| (list.id(), list.revision()))).hash(&mut hasher);
        node.hash_into(&mut hasher);
        hash_effect(backdrop, &mut hasher);
        Some(Summary {
            fingerprint: hasher.finish(),
            extent,
        })
    }

    fn surface_summary(
        &self,
        draw: &SurfaceDraw,
        scale: f32,
        surfaces: &Surfaces,
    ) -> Option<Summary> {
        let node = self.node(draw.node).filter(|node| node.opacity > 0.0)?;
        let reach = device_rect(&node.transform, &draw.bounds, scale).inflate(1.0);
        let extent = within(reach, node.scissor)?;
        let mut hasher = FxHasher::default();
        (2u8, draw.id, surfaces.frame(draw.id)).hash(&mut hasher);
        draw.bounds.to_array().map(f32::to_bits).hash(&mut hasher);
        node.hash_into(&mut hasher);
        Some(Summary {
            fingerprint: hasher.finish(),
            extent,
        })
    }

    fn content(&self, index: usize, scale: f32, surfaces: &Surfaces) -> Option<Content> {
        let mut hasher = FxHasher::default();
        scale.to_bits().hash(&mut hasher);
        let mut bounds: Option<Rect> = None;
        let (mut child, end) = (index + 1, self.next(index));
        while child < end {
            if let Some(summary) = self.summary(child, scale, surfaces) {
                summary.fingerprint.hash(&mut hasher);
                bounds = Some(bounds.map_or(summary.extent, |known| known.union(&summary.extent)));
            }
            child = self.next(child);
        }
        Some(Content {
            bounds: bounds?,
            signature: hasher.finish(),
        })
    }

    fn group_summary(&self, group: &Group, content: &Content, scale: f32) -> Option<Summary> {
        let node = self.node(group.node).filter(|node| node.opacity > 0.0)?;
        let effect = self.effect(group.effect);
        let spread = effect.map_or(0.0, |effect| {
            let blur = Kernel::new(effect.effect.content_blur() * scale);
            effect.effect.margin() * scale + blur.reach()
        });
        let reach = content.bounds.translate(node.shift()).inflate(spread);
        let extent = within(reach, node.scissor)?;
        let mut hasher = FxHasher::default();
        (1u8, group.key, content.signature).hash(&mut hasher);
        content
            .bounds
            .to_array()
            .map(f32::to_bits)
            .hash(&mut hasher);
        node.hash_into(&mut hasher);
        hash_effect(effect, &mut hasher);
        Some(Summary {
            fingerprint: hasher.finish(),
            extent,
        })
    }
}

fn within(reach: Rect, scissor: Option<Rect>) -> Option<Rect> {
    let reach = scissor.map_or(reach, |scissor| scissor.intersect(&reach));
    (!reach.is_empty()).then_some(reach)
}

fn hash_effect<T: Hasher>(effect: Option<&EffectDraw>, hasher: &mut T) {
    effect.is_some().hash(hasher);
    if let Some(effect) = effect {
        let wgsl = effect.effect.wgsl();
        (wgsl.as_ptr().addr(), wgsl.len(), effect.effect.inputs()).hash(hasher);
        effect.effect.values().map(f32::to_bits).hash(hasher);
        effect
            .corner_radii
            .to_array()
            .map(f32::to_bits)
            .hash(hasher);
        effect.bounds.to_array().map(f32::to_bits).hash(hasher);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderStats {
    pub instance_bytes_uploaded: u64,
    pub damaged: u64,
    pub presented: u32,
    pub draw_calls: u32,
    pub layers: u32,
    pub backdrop_passes: u32,
    pub backdrop_blurs: u32,
    pub backdrops_reused: u32,
    pub groups: u32,
    pub group_passes: u32,
    pub content_blurs: u32,
    pub image_bytes_uploaded: u64,
    pub atlas_bytes_uploaded: u64,
    pub images: u32,
    pub surfaces: u32,
    pub pipelines_created: u32,
    pub direct: u32,
    pub emitted: u32,
}

impl RenderStats {
    pub fn counters(&self) -> [(&'static str, u64); 18] {
        [
            ("instance_bytes_uploaded", self.instance_bytes_uploaded),
            ("damaged", self.damaged),
            ("presented", u64::from(self.presented)),
            ("draw_calls", u64::from(self.draw_calls)),
            ("layers", u64::from(self.layers)),
            ("backdrop_passes", u64::from(self.backdrop_passes)),
            ("backdrop_blurs", u64::from(self.backdrop_blurs)),
            ("backdrops_reused", u64::from(self.backdrops_reused)),
            ("groups", u64::from(self.groups)),
            ("group_passes", u64::from(self.group_passes)),
            ("content_blurs", u64::from(self.content_blurs)),
            ("image_bytes_uploaded", self.image_bytes_uploaded),
            ("atlas_bytes_uploaded", self.atlas_bytes_uploaded),
            ("images", u64::from(self.images)),
            ("surfaces", u64::from(self.surfaces)),
            ("pipelines_created", u64::from(self.pipelines_created)),
            ("direct", u64::from(self.direct)),
            ("emitted", u64::from(self.emitted)),
        ]
    }
}

impl Display for RenderStats {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write_counters(f, self.counters())
    }
}

pub fn write_counters<T: Display>(
    f: &mut Formatter<'_>,
    counters: impl IntoIterator<Item = (T, u64)>,
) -> FmtResult {
    let mut busy = counters.into_iter().filter(|(_, count)| *count > 0);
    let Some((name, count)) = busy.next() else {
        return write!(f, "none");
    };
    write!(f, "{name} {count}")?;
    busy.try_for_each(|(name, count)| write!(f, ", {name} {count}"))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderMemory {
    pub scene: u64,
    pub groups: u64,
    pub group_blurs: u64,
    pub backdrops: u64,
    pub scratch: u64,
    pub atlas: u64,
    pub images: u64,
    pub instances: u64,
    pub records: u64,
}

impl RenderMemory {
    pub fn total(&self) -> u64 {
        let textures = self.scene + self.groups + self.group_blurs + self.backdrops;
        textures + self.scratch + self.atlas + self.images + self.instances + self.records
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trim {
    Expired(f64),
    LowMemory,
}

type Scissor = [u32; 4];
type SurfaceKey = (SurfaceId, BufferRef);

#[derive(Clone, Copy, PartialEq)]
struct Area {
    origin: (i32, i32),
    size: (u32, u32),
}

impl Area {
    fn scissor(&self, rect: Option<Rect>) -> Option<Scissor> {
        let Some(rect) = rect else {
            return Some([0, 0, self.size.0, self.size.1]);
        };
        let snap = |v: f32| {
            const SUBPIXELS: f32 = 256.0;
            (v + (0.5 + 0.5 / SUBPIXELS)).floor()
        };
        let Area { origin, size } = self.within(&rect, snap, snap)?;
        Some([
            (origin.0 - self.origin.0) as u32,
            (origin.1 - self.origin.1) as u32,
            size.0,
            size.1,
        ])
    }

    fn shifted(&self, (x, y): (i32, i32)) -> Area {
        Area {
            origin: (self.origin.0 - x, self.origin.1 - y),
            size: self.size,
        }
    }

    fn cover(&self, rect: &Rect) -> Option<Area> {
        self.within(rect, f32::floor, f32::ceil)
    }

    fn within(&self, rect: &Rect, low: fn(f32) -> f32, high: fn(f32) -> f32) -> Option<Area> {
        let max = rect.max();
        let span = |min: f32, max: f32, origin: i32, size: u32| {
            let (start, end) = (origin as f32, origin as f32 + size as f32);
            let lo = low(min).clamp(start, end) as i32;
            let hi = high(max).clamp(start, end) as i32;
            (lo, hi.saturating_sub(lo).max(0) as u32)
        };
        let (x, width) = span(rect.origin.x, max.x, self.origin.0, self.size.0);
        let (y, height) = span(rect.origin.y, max.y, self.origin.1, self.size.1);
        (width > 0 && height > 0).then_some(Area {
            origin: (x, y),
            size: (width, height),
        })
    }

    fn rect(&self) -> Rect {
        Rect::new(
            self.origin.0 as f32,
            self.origin.1 as f32,
            self.size.0 as f32,
            self.size.1 as f32,
        )
    }

    fn surface(&self) -> [f32; 4] {
        [
            self.size.0 as f32,
            self.size.1 as f32,
            self.origin.0 as f32,
            self.origin.1 as f32,
        ]
    }
}

#[derive(Clone, Copy)]
enum Attachment {
    Scene,
    Backdrop(usize),
    Clean(usize),
    Group(u64),
    GroupBlur(u64),
    Scratch(u32),
}

#[derive(Clone, Copy)]
enum Sampled {
    Nothing,
    Atlas(ImageFormat),
    Image(u64),
    Group { key: u64, blurred: bool },
    Surface(SurfaceKey),
}

impl Sampled {
    fn quad(self) -> bool {
        matches!(self, Sampled::Group { .. } | Sampled::Surface(_))
    }
}

struct DrawBatch {
    texture: Sampled,
    instances: Range<u32>,
}

enum Step {
    Draw {
        record: Record,
        scissor: Scissor,
        batches: Range<u32>,
    },
    Effect {
        pipeline: u32,
        record: Record,
        content: Sampled,
        backdrop: Option<usize>,
        scissor: Scissor,
    },
    Snapshot(Range<u32>),
}

enum Pass {
    Raster { key: u64, steps: Range<u32> },
    Blur(Range<u32>),
}

#[derive(Default)]
struct Plan {
    records: Records,
    pending: Vec<Step>,
    steps: Vec<Step>,
    passes: Vec<Pass>,
    reads: Vec<Read>,
    snapshots: Vec<BlurPass>,
    blurs: Vec<BlurPass>,
    batches: Vec<DrawBatch>,
    quads: Vec<Instance>,
    since: Vec<Rect>,
    fold: Option<[f32; 4]>,
    scale: f32,
    viewport: Rect,
    scratch: (u32, u32),
}

impl Plan {
    fn begin(&mut self, scale: f32, area: Area) {
        self.records.bytes.clear();
        self.pending.clear();
        self.steps.clear();
        self.passes.clear();
        self.reads.clear();
        self.snapshots.clear();
        self.blurs.clear();
        self.batches.clear();
        self.quads.clear();
        self.since.clear();
        self.fold = None;
        self.scale = scale;
        self.viewport = area.rect();
        let pad = |kept: u32, extent: u32| {
            let needed = (extent + SCRATCH_PADDING).next_multiple_of(GROUP_TEXTURE_STEP);
            fit(kept, needed, SCRATCH_PADDING)
        };
        self.scratch = (
            pad(self.scratch.0, area.size.0),
            pad(self.scratch.1, area.size.1),
        );
    }

    fn blurs(&self) -> bool {
        let blurred = |pass: &BlurPass| !matches!(pass.kind, BlurKind::Copy);
        self.snapshots.iter().any(blurred) || self.blurs.iter().any(blurred)
    }

    fn screen(&self) -> Source {
        Source {
            origin: (0.0, 0.0),
            dims: (
                self.viewport.size.width as u32,
                self.viewport.size.height as u32,
            ),
            valid: self.viewport,
            zero_outside: false,
        }
    }
}

struct Read {
    index: usize,
    geometry: BlurGeometry,
    kernel: Kernel,
    region: Rect,
}

#[derive(Clone, Copy, PartialEq)]
struct Reads {
    region: Rect,
    reach: f32,
}

struct Behind {
    base: u64,
    drawn: Vec<Drawn>,
    reads: Option<Reads>,
    open: Option<usize>,
    backdrops: usize,
}

#[derive(Clone, Copy)]
struct Drawn {
    fingerprint: u64,
    extent: Rect,
    reads: Option<Reads>,
}

struct Placed<'a> {
    draw: &'a EffectDraw,
    transform: Affine,
    opacity: f32,
    scissor: Scissor,
    content: Sampled,
    quad: Rect,
    mapping: Mapping,
    margin: f32,
}

struct Destination<'a> {
    view: &'a TextureView,
    clear: Clear<'a>,
}

enum Clear<'a> {
    All(ClearColor),
    Within(&'a [Scissor], Record),
}

enum Canvas {
    Empty,
    Direct,
    Retained { scene: Target, large: bool },
}

impl Canvas {
    fn scene(&self) -> Option<&Target> {
        match self {
            Canvas::Empty | Canvas::Direct => None,
            Canvas::Retained { scene, .. } => Some(scene),
        }
    }
}

enum Redraw {
    Unchanged,
    Full,
    Partial(Vec<Scissor>),
}

impl Redraw {
    fn pixels(&self, area: Area) -> u64 {
        let pixels = |size: (u32, u32)| u64::from(size.0) * u64::from(size.1);
        match self {
            Redraw::Unchanged => 0,
            Redraw::Full => pixels(area.size),
            Redraw::Partial(clips) => clips.iter().map(|clip| pixels((clip[2], clip[3]))).sum(),
        }
    }

    fn covers(&self, area: Area, region: &Rect) -> bool {
        match self {
            Redraw::Unchanged => false,
            Redraw::Full => true,
            Redraw::Partial(clips) => area.cover(region).is_some_and(|Area { origin, size }| {
                let (x, y) = (origin.0 as u32, origin.1 as u32);
                clips.iter().any(|clip| {
                    clip[0] <= x
                        && clip[1] <= y
                        && clip[0] + clip[2] >= x + size.0
                        && clip[1] + clip[3] >= y + size.1
                })
            }),
        }
    }
}

#[derive(Default)]
struct Bound<'a> {
    pipeline: Option<&'a RenderPipeline>,
    groups: [Option<&'a BindGroup>; 3],
    page: Option<u32>,
    scissor: Option<Scissor>,
    instances: bool,
}

impl<'a> Bound<'a> {
    fn pipeline(&mut self, pass: &mut RenderPass<'_>, pipeline: &'a RenderPipeline) {
        if rebind(&mut self.pipeline, pipeline) {
            pass.set_pipeline(pipeline);
        }
    }

    fn group(&mut self, pass: &mut RenderPass<'_>, index: u32, group: &'a BindGroup) {
        if rebind(&mut self.groups[index as usize], group) {
            pass.set_bind_group(index, group, &[]);
        }
    }

    fn page(&mut self, pass: &mut RenderPass<'_>, records: &BindGroup, page: u32) {
        if self.page.replace(page) != Some(page) {
            pass.set_bind_group(1, records, &[page]);
        }
    }

    fn scissor(&mut self, pass: &mut RenderPass<'_>, scissor: Scissor) {
        if self.scissor.replace(scissor) != Some(scissor) {
            pass.set_scissor_rect(scissor[0], scissor[1], scissor[2], scissor[3]);
        }
    }
}

fn clipped(scissor: Scissor, clips: Option<&[Scissor]>) -> impl Iterator<Item = Scissor> + '_ {
    let all = clips.is_none().then_some(scissor);
    let each = clips.into_iter().flatten().filter_map(move |clip| {
        let (x, y) = (scissor[0].max(clip[0]), scissor[1].max(clip[1]));
        let right = (scissor[0] + scissor[2]).min(clip[0] + clip[2]);
        let bottom = (scissor[1] + scissor[3]).min(clip[1] + clip[3]);
        (right > x && bottom > y).then(|| [x, y, right - x, bottom - y])
    });
    all.into_iter().chain(each)
}

fn rebind<'a, T>(slot: &mut Option<&'a T>, value: &'a T) -> bool {
    let changed = !slot.is_some_and(|bound| ptr::eq(bound, value));
    *slot = Some(value);
    changed
}

/// Everything a renderer needs that depends only on the device and the surface
/// format: bind group layouts, the sampler, the standard pipelines, and the
/// shader pipelines compiled for each [`ShaderEffect`](crate::ShaderEffect).
///
/// Every window of the same format shares one of these, so opening a second
/// window costs no shader compilation. The compositor owns the cache and the
/// windows borrow it, so nothing here needs locking.
pub struct Pipelines {
    textures: Textures,
    records_layout: BindGroupLayout,
    effect_layout: PipelineLayout,
    primitive: RenderPipeline,
    fullscreen: [RenderPipeline; 3],
    fill: RenderPipeline,
    blank: Target,
    effects: RefCell<Vec<(&'static str, Rc<RenderPipeline>)>>,
    warming: RefCell<VecDeque<&'static str>>,
}

impl Pipelines {
    pub fn format(&self) -> TextureFormat {
        self.textures.format
    }

    fn find_effect(&self, wgsl: &str) -> Option<u32> {
        let effects = self.effects.borrow();
        let index = effects.iter().position(|(key, _)| same_source(key, wgsl))?;
        Some(index as u32)
    }

    fn build_effect(&self, device: &Device, wgsl: &'static str) -> u32 {
        let source = format!("{EFFECT_WGSL}\n{wgsl}");
        let module = shader_module(device, "rouge effect", &source);
        let pipeline = create_pipeline(
            device,
            &PipelineDesc {
                layout: &self.effect_layout,
                module: &module,
                vertex: "vs_main",
                fragment: "fs_main",
                format: self.textures.format,
                blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                buffers: &[],
            },
        );
        let mut effects = self.effects.borrow_mut();
        let index = effects.len() as u32;
        effects.push((wgsl, Rc::new(pipeline)));
        index
    }

    fn warm_next(&self, device: &Device) -> bool {
        while let Some(wgsl) = self.warming.borrow_mut().pop_front() {
            if !wgsl.is_empty() && self.find_effect(wgsl).is_none() {
                self.build_effect(device, wgsl);
                return true;
            }
        }
        false
    }

    fn is_warming(&self) -> bool {
        !self.warming.borrow().is_empty()
    }
}

pub struct Renderer {
    device: Device,
    queue: Queue,
    pipelines: Rc<Pipelines>,
    records: Buffer,
    records_group: BindGroup,
    instances: Instances,
    groups: FxHashMap<u64, GroupTarget>,
    backdrops: Vec<BackdropTarget>,
    canvas: Canvas,
    scratch: [Option<Target>; MAX_BLUR_LEVELS as usize],
    atlas: PerFormat<Option<Target>>,
    atlas_uploaded: u64,
    images: Images,
    surface_binds: FxHashMap<SurfaceKey, BindGroup>,
    plan: Plan,
    damage: Option<Damage>,
    frame: Stamp,
    touched: usize,
    expiry: Option<f64>,
    stats: RenderStats,
}

impl Pipelines {
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Self {
        let device = &gpu.device;
        let records_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("rouge records layout"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX_FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: BufferSize::new(PAGE_BYTES as u64),
                },
                count: None,
            }],
        });
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("rouge texture layout"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("rouge sampler"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let pipeline_layout = |groups: &[Option<&BindGroupLayout>]| {
            device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some("rouge pipeline layout"),
                bind_group_layouts: groups,
                immediate_size: 0,
            })
        };
        let base_layout = pipeline_layout(&[Some(&layout), Some(&records_layout)]);
        let effect_layout = pipeline_layout(&[Some(&layout), Some(&records_layout), Some(&layout)]);
        let blend = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let primitive_module = shader_module(device, "rouge primitive", PRIMITIVE_WGSL);
        let primitive = create_pipeline(
            device,
            &PipelineDesc {
                layout: &base_layout,
                module: &primitive_module,
                vertex: "vs_main",
                fragment: "fs_main",
                format,
                blend,
                buffers: &[Some(VertexBufferLayout {
                    array_stride: Instance::SIZE,
                    step_mode: VertexStepMode::Instance,
                    attributes: &Instance::ATTRIBUTES,
                })],
            },
        );
        let fullscreen_module = shader_module(device, "rouge fullscreen", FULLSCREEN_WGSL);
        let fullscreen = |fragment| {
            create_pipeline(
                device,
                &PipelineDesc {
                    layout: &base_layout,
                    module: &fullscreen_module,
                    vertex: "vs_main",
                    fragment,
                    format,
                    blend: None,
                    buffers: &[],
                },
            )
        };
        let textures = Textures {
            layout,
            sampler,
            format,
        };
        let blank = textures.offscreen(device, "rouge blank", (1, 1));
        Pipelines {
            textures,
            records_layout,
            effect_layout,
            primitive,
            fill: fullscreen("fs_fill"),
            fullscreen: ["fs_blit", "fs_down", "fs_up"].map(fullscreen),
            blank,
            effects: RefCell::new(Vec::new()),
            warming: RefCell::new(gpu.warmup.shaders.iter().copied().collect()),
        }
    }
}

impl Renderer {
    /// Builds a renderer with pipelines of its own. Prefer
    /// [`Renderer::sharing`] when a process opens more than one window.
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Self {
        Renderer::sharing(gpu, Rc::new(Pipelines::new(gpu, format)))
    }

    pub fn sharing(gpu: &Gpu, pipelines: Rc<Pipelines>) -> Self {
        let (device, queue) = (&gpu.device, &gpu.queue);
        let (records, records_group) =
            records_buffer(device, &pipelines.records_layout, PAGE_BYTES as u64);
        Renderer {
            device: device.clone(),
            queue: queue.clone(),
            pipelines,
            records,
            records_group,
            instances: Instances::new(device),
            groups: FxHashMap::default(),
            backdrops: Vec::new(),
            canvas: Canvas::Empty,
            scratch: Default::default(),
            atlas: PerFormat::default(),
            atlas_uploaded: 0,
            images: Images::default(),
            surface_binds: FxHashMap::default(),
            plan: Plan::default(),
            damage: None,
            frame: Stamp::default(),
            touched: 0,
            expiry: None,
            stats: RenderStats::default(),
        }
    }

    pub fn stats(&self) -> RenderStats {
        self.stats
    }

    pub fn pipelines(&self) -> &Rc<Pipelines> {
        &self.pipelines
    }

    pub fn format(&self) -> TextureFormat {
        self.pipelines.textures.format
    }

    pub fn memory(&self) -> RenderMemory {
        let sum = |targets: &mut dyn Iterator<Item = &Option<Target>>| -> u64 {
            targets.flatten().map(Target::bytes).sum()
        };
        RenderMemory {
            scene: self.canvas.scene().map_or(0, Target::bytes),
            groups: sum(&mut self.groups.values().map(|group| &group.target)),
            group_blurs: sum(&mut self.groups.values().map(|group| &group.blurred)),
            backdrops: sum(&mut (self.backdrops.iter())
                .flat_map(|backdrop| [&backdrop.target, &backdrop.clean])),
            scratch: sum(&mut self.scratch.iter()),
            atlas: sum(&mut self.atlas.iter()),
            images: self.images.bytes,
            instances: self.instances.buffer.size(),
            records: self.records.size(),
        }
    }

    pub fn next_expiry(&self) -> Option<f64> {
        self.expiry
    }

    pub fn release_lists(&mut self, lists: &[u64]) {
        self.instances.release(lists);
    }

    pub fn trim(&mut self, trim: Trim) {
        let poll = match trim {
            Trim::Expired(now) => {
                self.expire(now);
                PollType::Poll
            }
            Trim::LowMemory => {
                self.release();
                PollType::wait_indefinitely()
            }
        };
        let _ = self.device.poll(poll);
    }

    fn expire(&mut self, now: f64) {
        let current = self.frame.frame;
        let stale = |used: Stamp| used.frame < current && used.expires() <= now;
        self.groups.retain(|_, group| !stale(group.used));
        self.images.expire(stale);
        self.instances.expire(stale);
        (self.backdrops.iter_mut())
            .filter(|backdrop| stale(backdrop.copied))
            .for_each(|backdrop| backdrop.clean = None);
        let groups = self.groups.values().map(|group| group.used);
        let images = self.images.cached.values().map(|image| image.used);
        let slots = self.instances.slots.values().map(|slot| slot.used);
        let copies = self.copies().map(|backdrop| backdrop.copied);
        let waiting = groups.chain(images).chain(slots).chain(copies);
        self.expiry = waiting
            .filter(|used| used.frame < current)
            .map(Stamp::expires)
            .reduce(f64::min);
    }

    fn copies(&self) -> impl Iterator<Item = &BackdropTarget> {
        (self.backdrops.iter()).filter(|backdrop| backdrop.clean.is_some())
    }

    fn release(&mut self) {
        self.groups.clear();
        self.backdrops.clear();
        self.scratch = Default::default();
        self.canvas = Canvas::Empty;
        self.damage = None;
        let current = self.frame.frame;
        self.images.expire(|used| used.frame < current);
        self.instances.clear(&self.device);
        (self.records, self.records_group) = records_buffer(
            &self.device,
            &self.pipelines.records_layout,
            PAGE_BYTES as u64,
        );
        self.surface_binds.clear();
        self.expiry = None;
    }

    fn sync_image(&mut self, image: &ImageData) {
        if let Some(cached) = self.images.cached.get_mut(&image.id()) {
            self.touched += usize::from(cached.used.frame != self.frame.frame);
            cached.used = self.frame;
            return;
        }
        self.touched += 1;
        let size = (image.width(), image.height());
        let target = self.sampled("rouge image", size, image.format());
        write_region(&self.queue, &target.texture, (0, 0), image);
        self.stats.image_bytes_uploaded += image.byte_len();
        self.images.bytes += image.byte_len();
        self.images.cached.insert(
            image.id(),
            CachedImage {
                target,
                bytes: image.byte_len(),
                used: self.frame,
            },
        );
    }

    pub fn upload_atlas(&mut self, uploads: &AtlasUploads) {
        if uploads.cleared {
            self.atlas = PerFormat::default();
        }
        for AtlasWrite { rect, image } in &uploads.writes {
            let format = rect.format;
            if self.atlas.get(format).is_none() {
                let sheet = self.sampled("rouge atlas", uploads.size(format), format);
                *self.atlas.get_mut(format) = Some(sheet);
            }
            if let Some(sheet) = self.atlas.get(format) {
                write_region(&self.queue, &sheet.texture, (rect.x, rect.y), image);
                self.atlas_uploaded += image.byte_len();
            }
        }
    }

    fn sampled(&self, label: &str, size: (u32, u32), format: ImageFormat) -> Target {
        let format = match format {
            ImageFormat::Rgba8 => TextureFormat::Rgba8Unorm,
            ImageFormat::Alpha8 => TextureFormat::R8Unorm,
        };
        (self.pipelines.textures).target(&self.device, label, size, format, TextureUsages::COPY_DST)
    }

    fn sync_list(&mut self, list: &DrawList) -> u32 {
        let slot = self.instances.slots.get(&list.id());
        self.touched += usize::from(slot.is_none_or(|slot| slot.used.frame != self.frame.frame));
        let (start, uploaded) = self
            .instances
            .sync(&self.device, &self.queue, list, self.frame);
        self.stats.instance_bytes_uploaded += uploaded;
        start
    }

    fn sync_quads(&mut self, plan: &mut Plan) {
        if plan.quads.is_empty() {
            return;
        }
        let slot = self.instances.slots.get(&QUADS);
        self.touched += usize::from(slot.is_none_or(|slot| slot.used.frame != self.frame.frame));
        let (start, uploaded) =
            self.instances
                .sync_quads(&self.device, &self.queue, &plan.quads, self.frame);
        self.stats.instance_bytes_uploaded += uploaded;
        for batch in plan.batches.iter_mut().filter(|batch| batch.texture.quad()) {
            batch.instances = start + batch.instances.start..start + batch.instances.end;
        }
    }

    fn sync_scratch(&mut self, scratch: (u32, u32)) {
        for (level, slot) in (0..).zip(&mut self.scratch) {
            let dims = scratch_dims(scratch, level);
            self.pipelines
                .textures
                .ensure(&self.device, slot, "rouge blur scratch", dims);
        }
    }

    fn sync_records(&mut self, records: &Records) {
        let needed = records.bytes.len().next_multiple_of(PAGE_BYTES) as u64;
        if needed > self.records.size() {
            (self.records, self.records_group) = records_buffer(
                &self.device,
                &self.pipelines.records_layout,
                needed.next_power_of_two(),
            );
        }
        self.queue.write_buffer(&self.records, 0, &records.bytes);
    }

    pub fn warm_next(&mut self) -> bool {
        self.pipelines.warm_next(&self.device)
    }

    pub fn is_warming(&self) -> bool {
        self.pipelines.is_warming()
    }

    fn effect_pipeline(&mut self, wgsl: &'static str) -> u32 {
        if let Some(index) = self.pipelines.find_effect(wgsl) {
            return index;
        }
        self.stats.pipelines_created += 1;
        self.pipelines.build_effect(&self.device, wgsl)
    }

    fn plan_items(
        &mut self,
        scene: Scene<'_>,
        range: Range<usize>,
        area: Area,
        mut behind: Option<&mut Behind>,
        plan: &mut Plan,
        surfaces: &Surfaces,
    ) -> Range<u32> {
        let mark = plan.pending.len();
        let mut index = range.start;
        while index < range.end {
            if scene.direct(index) {
                index += 1;
                continue;
            }
            let shown = match &scene.commands[index] {
                Command::Draw(draw) => {
                    self.plan_layer(scene, draw, area, behind.as_deref_mut(), plan)
                }
                Command::Surface(draw) => self.plan_surface(scene, draw, area, plan, surfaces),
                Command::Group(_) => {
                    self.plan_group(scene, index, area, behind.as_deref_mut(), plan, surfaces)
                }
            };
            if let Some(behind) = behind.as_deref_mut() {
                let reads = behind.reads.take();
                if let Some(summary) = shown {
                    behind.drawn.push(Drawn {
                        fingerprint: summary.fingerprint,
                        extent: summary.extent,
                        reads,
                    });
                    plan.since.push(summary.extent);
                }
            }
            index = scene.next(index);
        }
        let start = plan.steps.len() as u32;
        let Plan { pending, steps, .. } = plan;
        steps.extend(pending.drain(mark..));
        start..steps.len() as u32
    }

    fn plan_layer(
        &mut self,
        scene: Scene<'_>,
        draw: &LayerDraw,
        area: Area,
        behind: Option<&mut Behind>,
        plan: &mut Plan,
    ) -> Option<Summary> {
        let summary = scene.draw_summary(draw, plan.scale)?;
        let node = scene.node(draw.node)?;
        let scissor = area.scissor(node.scissor)?;
        let list = draw.list.and_then(|key| scene.lists.get(key));
        let backdrop = scene.effect(draw.backdrop);
        let leading = behind
            .as_deref()
            .is_some_and(|behind| behind.drawn.is_empty());
        let fold = list
            .filter(|_| leading && scissor == area.scissor(None).unwrap_or_default())
            .filter(|_| backdrop.is_none() && opaque_layer(node))
            .and_then(DrawList::opaque_fill)
            .filter(|(rect, _)| {
                covers(
                    &device_rect(&node.transform, rect, plan.scale),
                    &area.rect(),
                )
            });
        if let Some(backdrop) = backdrop {
            let margin = backdrop.effect.margin();
            let placed = Placed {
                draw: backdrop,
                transform: node.transform,
                opacity: node.opacity,
                scissor,
                content: Sampled::Nothing,
                quad: device_rect(
                    &node.transform,
                    &backdrop.bounds.inflate(margin),
                    plan.scale,
                ),
                mapping: Mapping::default(),
                margin,
            };
            self.plan_effect(placed, area, behind, plan);
        }
        let extent = list
            .and_then(DrawList::extent)
            .map(|extent| device_rect(&node.transform, &extent, plan.scale).inflate(1.0));
        let bounded = match (node.scissor, extent) {
            (Some(scissor), Some(extent)) => Some(scissor.intersect(&extent)),
            (scissor, extent) => scissor.or(extent),
        };
        if let (Some(list), Some(scissor)) =
            (list.filter(|list| !list.is_empty()), area.scissor(bounded))
        {
            let start = self.sync_list(list);
            for batch in list.batches() {
                if let Some(BatchTexture::Image(image)) = &batch.texture {
                    self.sync_image(image);
                }
            }
            let record = plan.records.push(&DrawRecord {
                layer: Layer::new(&node.transform, node.opacity, area, plan.scale, node.radii),
                fill: node.fill,
            });
            let first = plan.batches.len() as u32;
            plan.batches
                .extend(list.batches().iter().map(|batch| DrawBatch {
                    texture: match &batch.texture {
                        None => Sampled::Nothing,
                        Some(BatchTexture::Atlas(format)) => Sampled::Atlas(*format),
                        Some(BatchTexture::Image(image)) => Sampled::Image(image.id()),
                    },
                    instances: start + batch.instances.start..start + batch.instances.end,
                }));
            if let Some((_, color)) = fold {
                plan.fold = Some(color);
                plan.batches[first as usize].instances.start += 1;
                if plan.batches[first as usize].instances.is_empty() {
                    plan.batches.remove(first as usize);
                }
            }
            if first < plan.batches.len() as u32 {
                plan.pending.push(Step::Draw {
                    record,
                    scissor,
                    batches: first..plan.batches.len() as u32,
                });
            }
        }
        Some(summary)
    }

    fn plan_surface(
        &mut self,
        scene: Scene<'_>,
        draw: &SurfaceDraw,
        area: Area,
        plan: &mut Plan,
        surfaces: &Surfaces,
    ) -> Option<Summary> {
        let summary = scene.surface_summary(draw, plan.scale, surfaces)?;
        let node = scene.node(draw.node)?;
        let scissor = area.scissor(node.scissor)?;
        let Some(latched) = surfaces.latched(draw.id) else {
            return Some(summary);
        };
        let key = (draw.id, latched.buffer);
        if let Entry::Vacant(entry) = self.surface_binds.entry(key) {
            let view = latched
                .texture
                .create_view(&TextureViewDescriptor::default());
            entry.insert(
                self.pipelines
                    .textures
                    .bind(&self.device, "rouge surface", &view),
            );
        }
        let dims = (latched.texture.width(), latched.texture.height());
        let region = latched.region;
        let origin = (region.origin.x, region.origin.y);
        let size = (region.size.width, region.size.height);
        let [x, y, width, height] = texels(origin, size, dims);
        let source = match latched.origin {
            Origin::TopLeft => [x, y, width, height],
            Origin::BottomLeft => [x, y + height, width, -height],
        };
        let opaque = latched.alpha == AlphaMode::Opaque;
        let instance = Instance::texture(draw.bounds, Rect::EVERYTHING, node.radii, source, opaque);
        let layer = Layer::new(
            &node.transform,
            node.opacity,
            area,
            plan.scale,
            Corners::ZERO,
        );
        Self::plan_quad(layer, scissor, Sampled::Surface(key), instance, plan);
        Some(summary)
    }

    fn plan_group_quad(
        opacity: f32,
        scissor: Scissor,
        content: Sampled,
        quad: Rect,
        mapping: Mapping,
        area: Area,
        plan: &mut Plan,
    ) {
        let [.., width, height] = mapping.bounds;
        let edge = |v: f32| (v - 0.5).ceil();
        let max = quad.max();
        let (left, top) = (edge(quad.origin.x), edge(quad.origin.y));
        let shown = Rect::new(left, top, edge(max.x) - left, edge(max.y) - top);
        let source = [0.0, 0.0, width, height];
        let instance = Instance::texture(mapping.region(), shown, Corners::ZERO, source, false);
        let layer = Layer::new(&Affine::IDENTITY, opacity, area, 1.0, Corners::ZERO);
        Self::plan_quad(layer, scissor, content, instance, plan);
    }

    fn plan_quad(
        layer: Layer,
        scissor: Scissor,
        texture: Sampled,
        instance: Instance,
        plan: &mut Plan,
    ) {
        let record = plan.records.push(&DrawRecord {
            layer,
            fill: [0.0; 4],
        });
        let index = plan.quads.len() as u32;
        plan.quads.push(instance);
        let batch = plan.batches.len() as u32;
        plan.batches.push(DrawBatch {
            texture,
            instances: index..index + 1,
        });
        plan.pending.push(Step::Draw {
            record,
            scissor,
            batches: batch..batch + 1,
        });
    }

    fn plan_group(
        &mut self,
        scene: Scene<'_>,
        index: usize,
        area: Area,
        behind: Option<&mut Behind>,
        plan: &mut Plan,
        surfaces: &Surfaces,
    ) -> Option<Summary> {
        let Command::Group(group) = &scene.commands[index] else {
            return None;
        };
        let content = scene.content(index, plan.scale, surfaces)?;
        let summary = scene.group_summary(group, &content, plan.scale)?;
        let node = scene.node(group.node)?;
        let cover = area.shifted(node.offset?).cover(&content.bounds)?;
        let scissor = area.scissor(node.scissor)?;
        let kept = (self.groups.get(&group.key))
            .and_then(|entry| entry.target.as_ref())
            .map_or((0, 0), Target::dims);
        let slack = 4 * GROUP_TEXTURE_STEP;
        let needed = (
            fit(
                kept.0,
                cover.size.0.next_multiple_of(GROUP_TEXTURE_STEP),
                slack,
            ),
            fit(
                kept.1,
                cover.size.1.next_multiple_of(GROUP_TEXTURE_STEP),
                slack,
            ),
        );
        let signature = content.signature;
        let (textures, device) = (&self.pipelines.textures, &self.device);
        let entry = self.groups.entry(group.key).or_insert_with(|| GroupTarget {
            target: None,
            blurred: None,
            blur: (0, 0),
            area: cover,
            signature,
            used: Stamp::default(),
        });
        let resized = textures.ensure(device, &mut entry.target, "rouge group", needed);
        let fresh = !resized && entry.signature == signature && entry.area == cover;
        entry.area = cover;
        entry.signature = signature;
        self.touched += usize::from(entry.used.frame != self.frame.frame);
        entry.used = self.frame;

        let effect = scene.effect(group.effect);
        let content_blur = effect.map_or(0.0, |effect| effect.effect.content_blur());
        let kernel = Kernel::new(content_blur * plan.scale);
        let source = Source {
            origin: (cover.origin.0 as f32, cover.origin.1 as f32),
            dims: needed,
            valid: cover.rect(),
            zero_outside: true,
        };
        let geometry = (kernel.levels > 0)
            .then(|| BlurGeometry::new(&source, cover.rect().inflate(kernel.reach()), kernel))
            .flatten();
        let mut mapping = Mapping::new(source.origin, cover.size, cover.size, needed);
        let mut reach = 0.0;
        let mut reblur = false;
        if let Some(geometry) = &geometry {
            let created = textures.ensure(
                device,
                &mut entry.blurred,
                "rouge group blur",
                geometry.dims,
            );
            reblur = !fresh || created || entry.blur != kernel.state();
            entry.blur = kernel.state();
            (mapping, reach) = (geometry.mapping, kernel.reach());
        } else {
            entry.blurred = None;
        }
        if !fresh {
            let inner = Area {
                origin: cover.origin,
                size: needed,
            };
            let range = index + 1..scene.next(index);
            let steps = self.plan_items(scene, range, inner, None, plan, surfaces);
            plan.passes.push(Pass::Raster {
                key: group.key,
                steps,
            });
        }
        if let Some(geometry) = geometry.as_ref().filter(|_| reblur) {
            let Plan {
                records,
                blurs,
                scratch,
                passes,
                ..
            } = plan;
            let slots = (
                Attachment::Group(group.key),
                Attachment::GroupBlur(group.key),
            );
            let range = geometry.passes(&source, kernel, slots, records, *scratch, blurs);
            passes.push(Pass::Blur(range));
        }
        let shift = node.shift();
        mapping.map[0] += shift.x;
        mapping.map[1] += shift.y;
        let sampled = Sampled::Group {
            key: group.key,
            blurred: geometry.is_some(),
        };
        let Some(draw) = effect.filter(|effect| !effect.effect.wgsl().is_empty()) else {
            let quad = cover.rect().translate(shift).inflate(reach);
            Self::plan_group_quad(node.opacity, scissor, sampled, quad, mapping, area, plan);
            return Some(summary);
        };
        let placed = Placed {
            draw,
            transform: node.transform,
            opacity: node.opacity,
            scissor,
            content: sampled,
            quad: cover
                .rect()
                .translate(shift)
                .inflate(draw.effect.margin() * plan.scale + reach),
            mapping,
            margin: UNBOUNDED_MARGIN,
        };
        self.plan_effect(placed, area, behind, plan);
        Some(summary)
    }

    fn plan_effect(
        &mut self,
        placed: Placed<'_>,
        area: Area,
        behind: Option<&mut Behind>,
        plan: &mut Plan,
    ) {
        let Placed {
            draw,
            transform,
            opacity,
            scissor,
            content,
            quad,
            mapping,
            margin,
        } = placed;
        let effect = draw.effect;
        let (wgsl, inputs) = (effect.wgsl(), effect.inputs());
        if inputs.backdrop() && behind.is_none() {
            if inputs.content() && content.quad() {
                Self::plan_group_quad(opacity, scissor, content, quad, mapping, area, plan);
            }
            return;
        }
        let Some(inverse) = transform.inverse() else {
            return;
        };
        let scale = plan.scale;
        let mut backdrop = None;
        let mut backdrop_map = Mapping::default();
        if let Some(behind) = behind.filter(|_| inputs.backdrop()) {
            let kernel = Kernel::new(effect.backdrop_blur() * scale);
            let reached = quad.inflate(kernel.reach()).intersect(&plan.viewport);
            let Some(geometry) = BlurGeometry::new(&plan.screen(), reached, kernel) else {
                return;
            };
            let region = geometry.rect().intersect(&plan.viewport);
            let stretch = transform
                .a
                .hypot(transform.b)
                .max(transform.c.hypot(transform.d));
            let slack = if kernel.levels == 0 {
                1.0
            } else {
                (4u32 << kernel.levels) as f32
            };
            let reach = effect
                .backdrop_reach()
                .map_or(f32::INFINITY, |reach| reach * scale * stretch + slack);
            behind.reads = Some(Reads { region, reach });
            let mut hasher = FxHasher::default();
            behind.base.hash(&mut hasher);
            for drawn in &behind.drawn {
                if !drawn.extent.intersect(&region).is_empty() {
                    drawn.fingerprint.hash(&mut hasher);
                }
            }
            (
                geometry.origin.0.to_bits(),
                geometry.origin.1.to_bits(),
                geometry.size,
                kernel.state(),
            )
                .hash(&mut hasher);
            let signature = hasher.finish();
            let index = behind.backdrops;
            behind.backdrops += 1;
            if self.backdrops.len() <= index {
                self.backdrops.push(BackdropTarget {
                    target: None,
                    clean: None,
                    copied: Stamp::default(),
                    signature,
                    covered: None,
                });
            }
            let existing = &mut self.backdrops[index];
            let created = self.pipelines.textures.ensure(
                &self.device,
                &mut existing.target,
                "rouge backdrop",
                geometry.dims,
            );
            let cached = !created && existing.signature == signature;
            existing.signature = signature;
            backdrop = Some(index);
            backdrop_map = geometry.mapping;
            if cached {
                self.stats.backdrops_reused += 1;
            } else {
                let Plan {
                    pending,
                    since,
                    reads,
                    ..
                } = plan;
                let read = reads.len() as u32;
                reads.push(Read {
                    index,
                    geometry,
                    kernel,
                    region,
                });
                let clear = !since
                    .iter()
                    .any(|drawn| !drawn.intersect(&region).is_empty());
                let open = behind.open.filter(|_| clear);
                if let Some(Step::Snapshot(reads)) = open.and_then(|open| pending.get_mut(open)) {
                    reads.end = read + 1;
                } else {
                    behind.open = Some(pending.len());
                    since.clear();
                    pending.push(Step::Snapshot(read..read + 1));
                }
            }
        }

        let record = plan.records.push(&EffectRecord {
            layer: Layer::new(&transform, opacity, area, scale, draw.corner_radii),
            rect: quad.to_array(),
            inverse: matrix(&inverse),
            bounds: draw.bounds.to_array(),
            content: mapping,
            backdrop: backdrop_map,
            margin: [margin, 0.0, 0.0, 0.0],
            params: effect.uniforms(),
        });
        let pipeline = self.effect_pipeline(wgsl);
        plan.pending.push(Step::Effect {
            pipeline,
            record,
            content,
            backdrop,
            scissor,
        });
    }

    fn plan_snapshots(
        &mut self,
        plan: &mut Plan,
        main: Range<u32>,
        area: Area,
        redraw: Redraw,
    ) -> Redraw {
        let widen = plan.reads.iter().any(|read| {
            self.backdrops[read.index].clean.is_none() && !redraw.covers(area, &read.region)
        });
        let screen = plan.screen();
        let Plan {
            steps,
            reads,
            records,
            snapshots,
            scratch,
            ..
        } = plan;
        for step in &mut steps[main.start as usize..main.end as usize] {
            let Step::Snapshot(range) = step else {
                continue;
            };
            let start = snapshots.len() as u32;
            for read in &reads[range.start as usize..range.end as usize] {
                let Read {
                    index,
                    ref geometry,
                    kernel,
                    region,
                } = *read;
                let covered = redraw.covers(area, &region);
                let backdrop = &mut self.backdrops[index];
                let last = replace(&mut backdrop.covered, covered.then_some(self.frame.frame));
                let (from, source) = if covered && last == Some(self.frame.frame - 1) {
                    backdrop.clean = None;
                    let within = Source {
                        valid: region,
                        ..screen
                    };
                    (Attachment::Scene, within)
                } else {
                    (self.pipelines.textures).ensure(
                        &self.device,
                        &mut backdrop.clean,
                        "rouge clean backdrop",
                        geometry.size,
                    );
                    backdrop.copied = self.frame;
                    self.touched += 1;
                    let size = (geometry.size.0 as f32, geometry.size.1 as f32);
                    let copy = RegionRecord {
                        rect: texels(geometry.origin, size, screen.dims),
                        bounds: texel_bounds(geometry.origin, size, screen.dims, 0.0),
                        options: [0.0; 4],
                    };
                    snapshots.push(BlurPass {
                        kind: BlurKind::Copy,
                        record: records.push(&copy),
                        size: geometry.size,
                        source: Attachment::Scene,
                        destination: Attachment::Clean(index),
                        kept: Some(geometry.origin),
                    });
                    let copied = Source {
                        origin: geometry.origin,
                        dims: geometry.size,
                        ..screen
                    };
                    (Attachment::Clean(index), copied)
                };
                let slots = (from, Attachment::Backdrop(index));
                geometry.passes(&source, kernel, slots, records, *scratch, snapshots);
            }
            *range = start..snapshots.len() as u32;
        }
        if widen { Redraw::Full } else { redraw }
    }

    fn attachment(&self, slot: Attachment) -> Option<&Target> {
        match slot {
            Attachment::Scene => self.canvas.scene(),
            Attachment::Backdrop(index) => self.backdrops.get(index)?.target.as_ref(),
            Attachment::Clean(index) => self.backdrops.get(index)?.clean.as_ref(),
            Attachment::Group(key) => self.groups.get(&key)?.target.as_ref(),
            Attachment::GroupBlur(key) => self.groups.get(&key)?.blurred.as_ref(),
            Attachment::Scratch(level) => self.scratch.get(level as usize)?.as_ref(),
        }
    }

    fn encode_blurs(
        &self,
        encoder: &mut CommandEncoder,
        passes: &[BlurPass],
        clips: Option<&[Scissor]>,
        stats: &mut RenderStats,
    ) {
        for pass in passes {
            stats.backdrop_blurs += u32::from(matches!(pass.source, Attachment::Scene));
            stats.content_blurs += u32::from(matches!(pass.source, Attachment::Group(_)));
            let source = self.attachment(pass.source);
            let destination = self.attachment(pass.destination);
            let (Some(source), Some(destination)) = (source, destination) else {
                continue;
            };
            let kept = pass.kept.zip(clips);
            let load = if kept.is_some() {
                LoadOp::Load
            } else {
                LoadOp::Clear(ClearColor::TRANSPARENT)
            };
            let mut render = begin_pass(encoder, &destination.view, load);
            render.set_viewport(0.0, 0.0, pass.size.0 as f32, pass.size.1 as f32, 0.0, 1.0);
            render.set_pipeline(&self.pipelines.fullscreen[pass.kind as usize]);
            render.set_bind_group(0, &source.bind_group, &[]);
            render.set_bind_group(1, &self.records_group, &[pass.record.page]);
            let Some((origin, clips)) = kept else {
                render.draw(pass.record.vertices(), 0..1);
                continue;
            };
            let bounds = Rect::new(0.0, 0.0, pass.size.0 as f32, pass.size.1 as f32);
            for clip in clips {
                let rect = Rect::new(
                    clip[0] as f32 - origin.0,
                    clip[1] as f32 - origin.1,
                    clip[2] as f32,
                    clip[3] as f32,
                )
                .intersect(&bounds);
                if rect.is_empty() {
                    continue;
                }
                render.set_scissor_rect(
                    rect.origin.x as u32,
                    rect.origin.y as u32,
                    rect.size.width as u32,
                    rect.size.height as u32,
                );
                render.draw(pass.record.vertices(), 0..1);
            }
        }
    }

    fn texture(&self, sampled: Sampled) -> Option<&BindGroup> {
        let blank = &self.pipelines.blank;
        let target = match sampled {
            Sampled::Nothing => Some(blank),
            Sampled::Atlas(format) => self.atlas.get(format).as_ref(),
            Sampled::Image(id) => self.images.cached.get(&id).map(|image| &image.target),
            Sampled::Group { key, blurred } => {
                let slot = if blurred {
                    Attachment::GroupBlur(key)
                } else {
                    Attachment::Group(key)
                };
                Some(self.attachment(slot).unwrap_or(blank))
            }
            Sampled::Surface(key) => return self.surface_binds.get(&key),
        };
        target.map(|target| &target.bind_group)
    }

    fn encode(
        &self,
        encoder: &mut CommandEncoder,
        destination: Destination<'_>,
        steps: Range<u32>,
        plan: &Plan,
        stats: &mut RenderStats,
    ) {
        let Destination { view, clear } = destination;
        let effects = self.pipelines.effects.borrow();
        let blank = &self.pipelines.blank.bind_group;
        let load = match clear {
            Clear::All(color) => LoadOp::Clear(color),
            Clear::Within(..) => LoadOp::Load,
        };
        let mut pass = begin_pass(encoder, view, load);
        let mut bound = Bound::default();
        let clips = match clear {
            Clear::All(_) => None,
            Clear::Within(clips, fill) => {
                for clip in clips {
                    bound.scissor(&mut pass, *clip);
                    bound.pipeline(&mut pass, &self.pipelines.fill);
                    bound.group(&mut pass, 0, blank);
                    bound.page(&mut pass, &self.records_group, fill.page);
                    pass.draw(fill.vertices(), 0..1);
                }
                Some(clips)
            }
        };
        for step in &plan.steps[steps.start as usize..steps.end as usize] {
            match step {
                Step::Snapshot(passes) => {
                    drop(pass);
                    let passes = &plan.snapshots[passes.start as usize..passes.end as usize];
                    self.encode_blurs(encoder, passes, clips, stats);
                    pass = begin_pass(encoder, view, LoadOp::Load);
                    bound = Bound::default();
                    stats.backdrop_passes += 1;
                }
                Step::Draw {
                    record,
                    scissor,
                    batches,
                } => {
                    bound.pipeline(&mut pass, &self.pipelines.primitive);
                    bound.page(&mut pass, &self.records_group, record.page);
                    if !bound.instances {
                        pass.set_vertex_buffer(0, self.instances.buffer.slice(..));
                        bound.instances = true;
                    }
                    let batches = &plan.batches[batches.start as usize..batches.end as usize];
                    for scissor in clipped(*scissor, clips) {
                        bound.scissor(&mut pass, scissor);
                        for batch in batches {
                            let Some(texture) = self.texture(batch.texture) else {
                                continue;
                            };
                            bound.group(&mut pass, 0, texture);
                            pass.draw(record.vertices(), batch.instances.clone());
                            stats.images += u32::from(matches!(batch.texture, Sampled::Image(_)));
                            stats.draw_calls += 1;
                        }
                    }
                    match batches.first().map(|batch| batch.texture) {
                        Some(Sampled::Group { .. }) => stats.groups += 1,
                        Some(texture @ Sampled::Surface(_)) => {
                            stats.surfaces += u32::from(self.texture(texture).is_some());
                        }
                        _ => stats.layers += 1,
                    }
                }
                Step::Effect {
                    pipeline,
                    record,
                    content,
                    backdrop,
                    scissor,
                } => {
                    let Some(texture) = self.texture(*content) else {
                        continue;
                    };
                    let backdrop = backdrop
                        .and_then(|index| self.attachment(Attachment::Backdrop(index)))
                        .map_or(blank, |target| &target.bind_group);
                    bound.pipeline(&mut pass, &effects[*pipeline as usize].1);
                    bound.group(&mut pass, 0, texture);
                    bound.page(&mut pass, &self.records_group, record.page);
                    bound.group(&mut pass, 2, backdrop);
                    for scissor in clipped(*scissor, clips) {
                        bound.scissor(&mut pass, scissor);
                        pass.draw(record.vertices(), 0..1);
                        stats.draw_calls += 1;
                    }
                    stats.groups += u32::from(matches!(content, Sampled::Group { .. }));
                }
            }
        }
    }

    pub fn draw(
        &mut self,
        now: f64,
        viewport: Viewport,
        clear: Color,
        scene: Scene<'_>,
        surfaces: &Surfaces,
        acquire: impl FnOnce(bool) -> Option<TextureView>,
    ) {
        self.stats = RenderStats {
            atlas_bytes_uploaded: take(&mut self.atlas_uploaded),
            ..RenderStats::default()
        };
        let last = self.frame;
        self.frame = Stamp {
            frame: last.frame + 1,
            at: now,
        };
        self.touched = 0;

        let area = Area {
            origin: (0, 0),
            size: (viewport.width.max(1), viewport.height.max(1)),
        };
        let mut plan = take(&mut self.plan);
        plan.begin(viewport.scale, area);
        let key = DamageKey {
            size: area.size,
            scale: viewport.scale.to_bits(),
            clear: clear.to_array().map(f32::to_bits),
        };
        let mut base = FxHasher::default();
        key.hash(&mut base);
        let mut behind = Behind {
            base: base.finish(),
            drawn: Vec::new(),
            reads: None,
            open: None,
            backdrops: 0,
        };
        let main = self.plan_items(
            scene,
            0..scene.commands.len(),
            area,
            Some(&mut behind),
            &mut plan,
            surfaces,
        );
        self.surface_binds
            .retain(|(id, buffer), _| surfaces.holds(*id, buffer.set));
        self.backdrops.truncate(behind.backdrops);
        let blit = plan.records.push(&RegionRecord {
            rect: [0.0, 0.0, 1.0, 1.0],
            bounds: [0.0, 0.0, 1.0, 1.0],
            options: [0.0; 4],
        });
        let straight = [clear.r, clear.g, clear.b, 1.0].map(|c| c * clear.a);
        let premultiplied = plan.fold.unwrap_or(straight);
        let fill = plan.records.push(&RegionRecord {
            rect: [0.0, 0.0, 1.0, 1.0],
            bounds: [0.0, 0.0, 1.0, 1.0],
            options: premultiplied,
        });
        let damage = Damage {
            key,
            drawn: behind.drawn,
        };
        let redraw = damage.since(self.damage.as_ref(), area);
        self.damage = Some(damage);
        let window = u64::from(area.size.0) * u64::from(area.size.1);
        let large = redraw.pixels(area) as f64 >= window as f64 * DIRECT_DAMAGE;
        let changed = !matches!(redraw, Redraw::Unchanged);
        let (held, keep) = match &self.canvas {
            Canvas::Empty => (false, true),
            Canvas::Direct => (false, false),
            Canvas::Retained { scene, large } => {
                let held = scene.dims() == area.size;
                (held, held && !large)
            }
        };
        let redraw = if held { redraw } else { Redraw::Full };
        let redraw = self.plan_snapshots(&mut plan, main.clone(), area, redraw);
        let direct = large && !keep && plan.reads.is_empty();
        self.sync_records(&plan.records);
        self.sync_quads(&mut plan);
        if plan.blurs() {
            self.sync_scratch(plan.scratch);
        }

        let descriptor = CommandEncoderDescriptor {
            label: Some("rouge frame"),
        };
        let mut encoder = self.device.create_command_encoder(&descriptor);
        let mut stats = self.stats;
        let mut recorded = !plan.passes.is_empty();
        for pass in &plan.passes {
            match pass {
                Pass::Raster { key, steps } => {
                    let Some(target) = self.attachment(Attachment::Group(*key)) else {
                        continue;
                    };
                    let destination = Destination {
                        view: &target.view,
                        clear: Clear::All(ClearColor::TRANSPARENT),
                    };
                    self.encode(&mut encoder, destination, steps.clone(), &plan, &mut stats);
                    stats.group_passes += 1;
                }
                Pass::Blur(passes) => {
                    let passes = &plan.blurs[passes.start as usize..passes.end as usize];
                    self.encode_blurs(&mut encoder, passes, None, &mut stats);
                }
            }
        }
        let [r, g, b, a] = premultiplied.map(f64::from);
        let color = ClearColor { r, g, b, a };
        let target = acquire(changed);
        match target {
            Some(target) if direct => {
                self.canvas = Canvas::Direct;
                let destination = Destination {
                    view: &target,
                    clear: Clear::All(color),
                };
                self.encode(&mut encoder, destination, main, &plan, &mut stats);
                stats.damaged = window;
                stats.presented += 1;
                stats.direct += 1;
                recorded = true;
            }
            target => {
                let clear = match &redraw {
                    _ if !changed && target.is_none() => None,
                    Redraw::Unchanged => None,
                    Redraw::Full => Some(Clear::All(color)),
                    Redraw::Partial(clips) => Some(Clear::Within(clips, fill)),
                };
                if let Some(clear) = clear {
                    recorded = true;
                    if !held {
                        let scene = (self.pipelines.textures).offscreen(
                            &self.device,
                            "rouge scene",
                            area.size,
                        );
                        self.canvas = Canvas::Retained { scene, large };
                    }
                    if let Some(scene) = self.canvas.scene() {
                        let destination = Destination {
                            view: &scene.view,
                            clear,
                        };
                        self.encode(&mut encoder, destination, main, &plan, &mut stats);
                        stats.damaged = redraw.pixels(area);
                    }
                }
                if let Canvas::Retained { scene, large: last } = &mut self.canvas {
                    *last = large;
                    if let Some(target) = target {
                        let mut pass = begin_pass(
                            &mut encoder,
                            &target,
                            LoadOp::Clear(ClearColor::TRANSPARENT),
                        );
                        pass.set_pipeline(&self.pipelines.fullscreen[BlurKind::Copy as usize]);
                        pass.set_bind_group(0, &scene.bind_group, &[]);
                        pass.set_bind_group(1, &self.records_group, &[blit.page]);
                        pass.draw(blit.vertices(), 0..1);
                        stats.presented += 1;
                        recorded = true;
                    }
                }
            }
        }
        if recorded {
            self.queue.submit([encoder.finish()]);
        }
        self.stats = stats;
        self.images.fit(self.frame.frame);
        let held = self.groups.len() + self.images.cached.len() + self.instances.slots.len();
        let held = held + self.copies().count();
        if held > self.touched {
            let expiry = last.expires();
            self.expiry = Some(self.expiry.map_or(expiry, |at| at.min(expiry)));
        }
        if self.expiry.is_some_and(|at| at <= now) {
            self.expire(now);
        }
        self.plan = plan;
    }
}

pub fn device_rect(transform: &Affine, rect: &Rect, scale: f32) -> Rect {
    let rect = transform.apply_rect(rect);
    Rect::new(
        rect.origin.x * scale,
        rect.origin.y * scale,
        rect.size.width * scale,
        rect.size.height * scale,
    )
}

fn opaque_layer(node: &Node) -> bool {
    let Affine { a, b, c, d, .. } = node.transform;
    node.opacity >= 1.0 && node.radii == Corners::ZERO && b == 0.0 && c == 0.0 && a > 0.0 && d > 0.0
}

fn covers(outer: &Rect, inner: &Rect) -> bool {
    let (outer_max, inner_max) = (outer.max(), inner.max());
    outer.origin.x <= inner.origin.x
        && outer.origin.y <= inner.origin.y
        && outer_max.x >= inner_max.x
        && outer_max.y >= inner_max.y
}

pub(super) fn matrix(transform: &Affine) -> [f32; 4] {
    [transform.a, transform.b, transform.c, transform.d]
}

fn shader_module(device: &Device, label: &str, source: &str) -> ShaderModule {
    device.create_shader_module(ShaderModuleDescriptor {
        label: Some(label),
        source: ShaderSource::Wgsl(format!("{COMMON_WGSL}\n{source}").into()),
    })
}
