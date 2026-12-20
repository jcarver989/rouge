use crate::tape::Tape;
use rouge::render::{
    AlphaMode, BufferDesc, Frame, Sharing, SurfaceCx, SurfaceError, SurfaceEvent, SurfaceProducer,
};
use std::sync::Arc;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, Buffer, BufferDescriptor, BufferUsages,
    Color as ClearColor, ColorTargetState, ColorWrites, CommandEncoderDescriptor, FragmentState,
    LoadOp, MultisampleState, Operations, PipelineCompilationOptions, PrimitiveState,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor,
    ShaderModuleDescriptor, ShaderSource, StoreOp, TextureFormat, TextureViewDescriptor,
    VertexState,
};

pub const POINTS: usize = 512;
pub const SPAN: usize = 3;
pub const WINDOW: usize = POINTS * SPAN;
pub const SEARCH: usize = 2048;
pub const HISTORY: usize = WINDOW + SEARCH;

const HEADER: usize = 4;
const SWING: f32 = 0.92;
const TRIGGER_POLE: f32 = 0.04;
const TRIGGER_DEPTH: f32 = 0.6;

fn crossings(samples: &[f32], mut each: impl FnMut(usize, f32)) {
    let (mut slow, mut trough) = (0.0f32, 0.0f32);
    for (index, sample) in samples.iter().enumerate() {
        let before = slow;
        slow += TRIGGER_POLE * (sample - slow);
        trough = trough.min(slow);
        if before < 0.0 && slow >= 0.0 {
            each(index, trough);
            trough = 0.0;
        }
    }
}

pub fn trigger(samples: &[f32]) -> usize {
    let search = &samples[..samples.len().saturating_sub(WINDOW)];
    let mut deepest = 0.0f32;
    crossings(search, |_, trough| deepest = deepest.min(trough));
    let mut found = search.len();
    crossings(search, |index, trough| {
        if trough <= deepest * TRIGGER_DEPTH {
            found = index;
        }
    });
    found
}

pub fn trace(samples: &[f32]) -> [f32; POINTS] {
    let mut points = [0.0; POINTS];
    if samples.len() < WINDOW {
        return points;
    }
    let start = trigger(samples);
    for (index, point) in points.iter_mut().enumerate() {
        let at = start + index * SPAN;
        let sum: f32 = samples[at..at + SPAN].iter().sum();
        *point = (sum / SPAN as f32 * SWING).clamp(-0.98, 0.98);
    }
    points
}

struct Painter {
    pipeline: RenderPipeline,
    uniform: Buffer,
    bind_group: BindGroup,
    linear: bool,
}

impl Painter {
    fn new(cx: &SurfaceCx, format: TextureFormat) -> Painter {
        let module = cx.device().create_shader_module(ShaderModuleDescriptor {
            label: Some("tide amp scope"),
            source: ShaderSource::Wgsl(include_str!("scope.wgsl").into()),
        });
        let pipeline = cx
            .device()
            .create_render_pipeline(&RenderPipelineDescriptor {
                label: Some("tide amp scope"),
                layout: None,
                vertex: VertexState {
                    module: &module,
                    entry_point: Some("vs_main"),
                    compilation_options: PipelineCompilationOptions::default(),
                    buffers: &[],
                },
                primitive: PrimitiveState::default(),
                depth_stencil: None,
                multisample: MultisampleState::default(),
                fragment: Some(FragmentState {
                    module: &module,
                    entry_point: Some("fs_main"),
                    compilation_options: PipelineCompilationOptions::default(),
                    targets: &[Some(ColorTargetState {
                        format,
                        blend: None,
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });
        let uniform = cx.device().create_buffer(&BufferDescriptor {
            label: Some("tide amp scope"),
            size: ((HEADER + POINTS) * size_of::<f32>()) as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = cx.device().create_bind_group(&BindGroupDescriptor {
            label: Some("tide amp scope"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        Painter {
            pipeline,
            uniform,
            bind_group,
            linear: format.is_srgb(),
        }
    }
}

pub struct Scope {
    producer: SurfaceProducer,
    tape: Arc<Tape>,
    painter: Option<Painter>,
    samples: Vec<f32>,
    bytes: Vec<u8>,
    size: (u32, u32),
    painted: u64,
}

impl Scope {
    pub fn new(producer: SurfaceProducer, tape: Arc<Tape>) -> Scope {
        Scope {
            producer,
            tape,
            painter: None,
            samples: vec![0.0; HISTORY],
            bytes: vec![0; (HEADER + POINTS) * size_of::<f32>()],
            size: (0, 0),
            painted: 0,
        }
    }

    pub fn painted(&self) -> u64 {
        self.painted
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn run(mut self) {
        while let Some(event) = self.producer.blocking_recv() {
            if !self.react(event) {
                return;
            }
        }
    }

    pub fn pump(&mut self) -> u64 {
        let before = self.painted;
        while let Some(event) = self.producer.try_recv() {
            if !self.react(event) {
                break;
            }
        }
        self.painted - before
    }

    fn react(&mut self, event: SurfaceEvent) -> bool {
        match event {
            SurfaceEvent::Attached => self.painter = None,
            SurfaceEvent::Configure(config) => {
                if config.width == 0 || config.height == 0 {
                    return true;
                }
                let desc = BufferDesc::new(config.width, config.height);
                let configured = self
                    .producer
                    .configure(desc.sharing(Sharing::Native))
                    .or_else(|_: SurfaceError| self.producer.configure(desc));
                if let Err(error) = configured {
                    self.producer.fail(error);
                    return false;
                }
                self.size = (config.width, config.height);
                if config.visible {
                    self.producer.request_frame();
                }
            }
            SurfaceEvent::FrameRequest { .. } => {
                self.paint();
                self.producer.request_frame();
            }
            SurfaceEvent::Detached => return false,
        }
        true
    }

    pub fn paint(&mut self) -> bool {
        let Some(cx) = self.producer.cx().cloned() else {
            return false;
        };
        let (width, height) = self.size;
        self.tape.latest(&mut self.samples);
        let points = trace(&self.samples);
        let Some((buffer, shared)) = self.producer.acquire() else {
            return false;
        };
        let texture = shared.texture();
        let painter = self
            .painter
            .get_or_insert_with(|| Painter::new(&cx, texture.format()));
        let linear = f32::from(u8::from(painter.linear));
        let header = [width as f32, height as f32, linear, 0.0];
        let (slots, _) = self.bytes.as_chunks_mut::<{ size_of::<f32>() }>();
        for (slot, value) in slots.iter_mut().zip(header.iter().chain(&points)) {
            *slot = value.to_ne_bytes();
        }
        cx.queue().write_buffer(&painter.uniform, 0, &self.bytes);
        let view = texture.create_view(&TextureViewDescriptor::default());
        let mut encoder = cx
            .device()
            .create_command_encoder(&CommandEncoderDescriptor::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("tide amp scope"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(ClearColor::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&painter.pipeline);
            pass.set_bind_group(0, &painter.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        cx.queue().submit([encoder.finish()]);
        self.producer
            .submit(Frame::new(buffer).alpha(AlphaMode::Opaque));
        self.painted += 1;
        true
    }
}
