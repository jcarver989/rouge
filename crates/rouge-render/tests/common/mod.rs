#![allow(dead_code)]

use rouge_render::headless::{Headless, Image, headless_gpu};
use rouge_render::{
    Affine, Atlas, Color, Command, Corners, DrawList, DrawLists, EffectDraw, Glass, GpuError,
    LayerDraw, ListKey, Node, Quad, Rect, RenderMemory, RenderStats, Scene, Surfaces, Trim,
    Viewport, Warmup,
};
use std::error::Error;

pub(crate) type TestResult = Result<(), Box<dyn Error>>;

pub(crate) const WHITE: [u8; 4] = [255, 255, 255, 255];
pub(crate) const RED: [u8; 4] = [255, 0, 0, 255];
pub(crate) const BLUE: [u8; 4] = [0, 0, 255, 255];
pub(crate) const GREEN: [u8; 4] = [0, 255, 0, 255];
pub(crate) const BLACK: [u8; 4] = [0, 0, 0, 255];
pub(crate) const CLEAR: [u8; 4] = [0, 0, 0, 0];

#[derive(Clone, Copy, Debug)]
pub(crate) struct Draw {
    pub(crate) list: Option<ListKey>,
    pub(crate) transform: Affine,
    pub(crate) opacity: f32,
    pub(crate) fill: [f32; 4],
    pub(crate) radii: Corners,
    pub(crate) backdrop: Option<EffectDraw>,
    pub(crate) scissor: Option<Rect>,
}

impl Default for Draw {
    fn default() -> Self {
        Draw {
            list: None,
            transform: Affine::IDENTITY,
            opacity: 1.0,
            fill: [0.0; 4],
            radii: Corners::ZERO,
            backdrop: None,
            scissor: None,
        }
    }
}

impl Draw {
    pub(crate) fn new(list: ListKey) -> Self {
        Draw {
            list: Some(list),
            ..Draw::default()
        }
    }

    pub(crate) fn node(&self) -> Node {
        Node {
            transform: self.transform,
            opacity: self.opacity,
            scissor: self.scissor,
            fill: self.fill,
            radii: self.radii,
            ..Node::default()
        }
    }
}

pub(crate) struct Canvas {
    headless: Headless,
    atlas: Atlas,
    clear: Color,
    lists: DrawLists,
}

impl Canvas {
    pub(crate) fn new(size: u32, scale: f32, clear: Color) -> Result<Self, GpuError> {
        Self::warmed(size, scale, clear, Warmup::default())
    }

    pub(crate) fn warmed(
        size: u32,
        scale: f32,
        clear: Color,
        warmup: Warmup,
    ) -> Result<Self, GpuError> {
        let gpu = headless_gpu()?.with_warmup(warmup);
        Ok(Canvas {
            headless: Headless::with_gpu(gpu, Viewport::new(size, size, scale)),
            atlas: Atlas::new(),
            clear,
            lists: DrawLists::new(),
        })
    }

    #[track_caller]
    pub(crate) fn check_frames<T: Copy, U: AsRef<[Draw]>, V: Fn(T) -> U, const N: usize>(
        size: u32,
        scale: f32,
        clear: Color,
        frames: [T; N],
        scene: impl Fn(&mut Canvas) -> V,
    ) -> Result<[RenderStats; N], GpuError> {
        Self::check_sized_frames(scale, clear, frames.map(|state| (size, state)), scene)
    }

    #[track_caller]
    pub(crate) fn check_sized_frames<T: Copy, U: AsRef<[Draw]>, V: Fn(T) -> U, const N: usize>(
        scale: f32,
        clear: Color,
        frames: [(u32, T); N],
        scene: impl Fn(&mut Canvas) -> V,
    ) -> Result<[RenderStats; N], GpuError> {
        const { assert!(N > 0) };
        let mut retained = Canvas::new(frames[0].0, scale, clear)?;
        let frame = scene(&mut retained);
        let mut stats = [RenderStats::default(); N];
        for (index, (size, state)) in frames.into_iter().enumerate() {
            retained.resize(size, scale);
            stats[index] = retained.frame(frame(state).as_ref());
            let mut fresh = retained.sharing(size, scale);
            let redrawn = scene(&mut fresh)(state);
            fresh.frame(redrawn.as_ref());
            let diff = retained.image()?.diff(&fresh.image()?, 0);
            assert!(
                diff.is_empty(),
                "frame {index} is not a full redraw: {diff}"
            );
        }
        Ok(stats)
    }

    pub(crate) fn resize(&mut self, size: u32, scale: f32) {
        self.headless.resize(Viewport::new(size, size, scale));
    }

    /// A second canvas drawing through the pipelines this one already built,
    /// the way the compositor shares them between windows on one device.
    pub(crate) fn sharing(&self, size: u32, scale: f32) -> Self {
        let (gpu, pipelines) = (
            self.headless.gpu().clone(),
            self.headless.pipelines().clone(),
        );
        Canvas {
            headless: Headless::sharing(gpu, pipelines, Viewport::new(size, size, scale)),
            atlas: Atlas::new(),
            clear: self.clear,
            lists: DrawLists::new(),
        }
    }

    pub(crate) fn atlas(&mut self) -> &mut Atlas {
        &mut self.atlas
    }

    pub(crate) fn add(&mut self, list: DrawList) -> ListKey {
        self.lists.insert(list)
    }

    pub(crate) fn remove(&mut self, key: ListKey) {
        self.lists.remove(key);
    }

    pub(crate) fn list(&mut self, key: ListKey) -> Result<&mut DrawList, &'static str> {
        self.lists.get_mut(key).ok_or("the list was never added")
    }

    pub(crate) fn frame(&mut self, draws: &[Draw]) -> RenderStats {
        let (nodes, effects, commands) = flatten(draws);
        self.scene_frame(&nodes, &effects, &commands)
    }

    pub(crate) fn frame_of(&mut self, lists: &mut DrawLists, draws: &[Draw]) -> RenderStats {
        self.headless.release_lists(&lists.take_retired());
        let (nodes, effects, commands) = flatten(draws);
        let scene = Scene {
            nodes: &nodes,
            effects: &effects,
            commands: &commands,
            lists,
        };
        self.headless.render(self.clear, scene, &mut self.atlas)
    }

    pub(crate) fn scene_frame(
        &mut self,
        nodes: &[Node],
        effects: &[EffectDraw],
        commands: &[Command],
    ) -> RenderStats {
        self.headless.release_lists(&self.lists.take_retired());
        let scene = Scene {
            nodes,
            effects,
            commands,
            lists: &self.lists,
        };
        self.headless.render(self.clear, scene, &mut self.atlas)
    }

    pub(crate) fn image(&self) -> Result<Image, GpuError> {
        self.headless.image()
    }

    pub(crate) fn surfaces(&mut self) -> &mut Surfaces {
        self.headless.surfaces()
    }

    pub(crate) fn memory(&self) -> RenderMemory {
        self.headless.memory()
    }

    pub(crate) fn advance(&mut self, seconds: f64) {
        self.headless.advance(seconds);
    }

    pub(crate) fn live_textures(&self) -> isize {
        self.headless
            .gpu()
            .device
            .get_internal_counters()
            .hal
            .textures
            .read()
    }

    pub(crate) fn allocated_bytes(&self) -> Option<u64> {
        self.headless
            .gpu()
            .device
            .generate_allocator_report()
            .map(|report| report.total_allocated_bytes)
    }

    pub(crate) fn next_expiry(&self) -> Option<f64> {
        self.headless.next_expiry()
    }

    pub(crate) fn trim(&mut self, trim: Trim) {
        self.headless.trim(trim);
    }
}

pub(crate) fn render_layers(
    size: u32,
    layers: impl FnOnce(&mut Canvas) -> Vec<Draw>,
) -> Result<Image, GpuError> {
    render_layers_on(size, Color::TRANSPARENT, layers)
}

pub(crate) fn render_layers_on(
    size: u32,
    clear: Color,
    layers: impl FnOnce(&mut Canvas) -> Vec<Draw>,
) -> Result<Image, GpuError> {
    let mut canvas = Canvas::new(size, 1.0, clear)?;
    let layers = layers(&mut canvas);
    canvas.frame(&layers);
    canvas.image()
}

pub(crate) fn over(scene: DrawList, glass: EffectDraw) -> Result<Image, GpuError> {
    render_layers(100, |canvas| {
        let glass = Draw {
            backdrop: Some(glass),
            ..Draw::default()
        };
        vec![Draw::new(canvas.add(scene)), glass]
    })
}

pub(crate) fn quads(quads: impl IntoIterator<Item = Quad>) -> DrawList {
    let mut list = DrawList::new();
    quads.into_iter().for_each(|quad| list.push_quad(quad));
    list
}

pub(crate) fn full(color: Color) -> Quad {
    Quad::new(Rect::new(0.0, 0.0, 100.0, 100.0), color)
}

pub(crate) fn split_scene() -> DrawList {
    quads([
        Quad::new(Rect::new(0.0, 0.0, 50.0, 100.0), Color::BLACK),
        Quad::new(Rect::new(50.0, 0.0, 50.0, 100.0), Color::WHITE),
    ])
}

pub(crate) fn backdrop(bounds: Rect, blur: f32) -> EffectDraw {
    EffectDraw::new(&Glass::frosted(blur).edge_width(12.0), bounds)
}

fn flatten(draws: &[Draw]) -> (Vec<Node>, Vec<EffectDraw>, Vec<Command>) {
    let nodes = draws.iter().map(Draw::node).collect();
    let effects: Vec<EffectDraw> = draws.iter().filter_map(|draw| draw.backdrop).collect();
    let mut backdrops = 0;
    let commands = (0..).zip(draws).map(|(node, draw)| {
        let backdrop = draw.backdrop.map(|_| {
            backdrops += 1;
            backdrops - 1
        });
        Command::Draw(LayerDraw {
            node,
            list: draw.list,
            backdrop,
        })
    });
    (nodes, effects, commands.collect())
}
