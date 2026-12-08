use super::Area;
use crate::gpu::create_texture;
use crate::image::{ImageData, ImageFormat};
use crate::scene::{DrawList, DrawLists, Instance, ListKey};
use bytemuck::cast_slice;
use rustc_hash::{FxHashMap, FxHasher};
use std::hash::{Hash, Hasher};
use std::mem::replace;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindingResource, Buffer,
    BufferDescriptor, BufferUsages, CommandEncoderDescriptor, Device, Extent3d, Origin3d, Queue,
    Sampler, TexelCopyBufferLayout, TexelCopyTextureInfo, Texture, TextureFormat, TextureUsages,
    TextureView, TextureViewDescriptor,
};

pub(super) const GROUP_TEXTURE_STEP: u32 = 64;
const IMAGE_BUDGET_BYTES: u64 = 256 << 20;
const INSTANCE_MIN_BYTES: u64 = 64 << 10;
const IDLE_SECONDS: f64 = 10.0;
const QUADS: u64 = 0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Stamp {
    pub(super) frame: u64,
    pub(super) at: f64,
}

impl Stamp {
    pub(super) fn expires(self) -> f64 {
        self.at + IDLE_SECONDS
    }

    pub(super) fn touch(&mut self, frame: Stamp, touched: &mut usize) {
        *touched += usize::from(self.frame != frame.frame);
        *self = frame;
    }
}

pub(super) struct GroupTarget {
    pub(super) target: Option<Target>,
    pub(super) blurred: Option<Target>,
    pub(super) blur: (u32, u32),
    pub(super) area: Area,
    pub(super) signature: u64,
    pub(super) used: Stamp,
}

pub(super) struct BackdropTarget {
    pub(super) target: Option<Target>,
    pub(super) clean: Option<Target>,
    pub(super) copied: Stamp,
    pub(super) signature: u64,
    pub(super) covered: Option<u64>,
}

pub(super) struct Target {
    pub(super) texture: Texture,
    pub(super) view: TextureView,
    pub(super) bind_group: BindGroup,
}

impl Target {
    pub(super) fn dims(&self) -> (u32, u32) {
        (self.texture.width(), self.texture.height())
    }

    pub(super) fn bytes(&self) -> u64 {
        let texel = self.texture.format().block_copy_size(None).unwrap_or(4);
        u64::from(self.texture.width()) * u64::from(self.texture.height()) * u64::from(texel)
    }
}

pub(super) struct Textures {
    pub(super) layout: BindGroupLayout,
    pub(super) sampler: Sampler,
    pub(super) format: TextureFormat,
}

impl Textures {
    pub(super) fn bind(&self, device: &Device, label: &str, view: &TextureView) -> BindGroup {
        device.create_bind_group(&BindGroupDescriptor {
            label: Some(label),
            layout: &self.layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }

    pub(super) fn target(
        &self,
        device: &Device,
        label: &str,
        size: (u32, u32),
        format: TextureFormat,
        usage: TextureUsages,
    ) -> Target {
        let usage = usage | TextureUsages::TEXTURE_BINDING;
        let texture = create_texture(device, label, size, format, usage);
        let view = texture.create_view(&TextureViewDescriptor::default());
        let bind_group = self.bind(device, label, &view);
        Target {
            texture,
            view,
            bind_group,
        }
    }

    pub(super) fn offscreen(&self, device: &Device, label: &str, size: (u32, u32)) -> Target {
        self.target(
            device,
            label,
            size,
            self.format,
            TextureUsages::RENDER_ATTACHMENT,
        )
    }

    pub(super) fn sampled(
        &self,
        device: &Device,
        label: &str,
        size: (u32, u32),
        format: ImageFormat,
    ) -> Target {
        let format = match format {
            ImageFormat::Rgba8 => TextureFormat::Rgba8Unorm,
            ImageFormat::Alpha8 => TextureFormat::R8Unorm,
        };
        self.target(device, label, size, format, TextureUsages::COPY_DST)
    }

    pub(super) fn ensure(
        &self,
        device: &Device,
        slot: &mut Option<Target>,
        label: &str,
        size: (u32, u32),
    ) -> bool {
        if slot.as_ref().is_some_and(|target| target.dims() == size) {
            return false;
        }
        *slot = Some(self.offscreen(device, label, size));
        true
    }
}

struct Slot {
    key: Option<ListKey>,
    start: u32,
    capacity: u32,
    revision: u64,
    used: Stamp,
}

pub(super) struct Instances {
    buffer: Buffer,
    used: u64,
    slots: FxHashMap<u64, Slot>,
    free: FxHashMap<u32, Vec<u32>>,
    swept: u64,
}

impl Instances {
    pub(super) fn new(device: &Device) -> Self {
        Instances {
            buffer: instance_buffer(device, INSTANCE_MIN_BYTES),
            used: 0,
            slots: FxHashMap::default(),
            free: FxHashMap::default(),
            swept: 0,
        }
    }

    pub(super) fn buffer(&self) -> &Buffer {
        &self.buffer
    }

    pub(super) fn bytes(&self) -> u64 {
        self.buffer.size()
    }

    pub(super) fn len(&self) -> usize {
        self.slots.len()
    }

    pub(super) fn stamps(&self) -> impl Iterator<Item = Stamp> + '_ {
        self.slots.values().map(|slot| slot.used)
    }

    pub(super) fn sweep(&mut self, lists: &DrawLists) {
        if replace(&mut self.swept, lists.removed()) == lists.removed() {
            return;
        }
        let dead = |id: &u64, slot: &mut Slot| {
            (slot.key).is_some_and(|key| lists.get(key).is_none_or(|list| list.id() != *id))
        };
        for (_, slot) in self.slots.extract_if(dead) {
            self.free.entry(slot.capacity).or_default().push(slot.start);
        }
    }

    pub(super) fn sync(
        &mut self,
        device: &Device,
        queue: &Queue,
        (key, list): (ListKey, &DrawList),
        frame: Stamp,
        touched: &mut usize,
    ) -> (u32, u64) {
        let slot = (Some(key), list.id(), list.revision());
        self.upload(device, queue, slot, list.instances(), frame, touched)
    }

    pub(super) fn sync_quads(
        &mut self,
        device: &Device,
        queue: &Queue,
        quads: &[Instance],
        frame: Stamp,
        touched: &mut usize,
    ) -> (u32, u64) {
        let bytes: &[u8] = cast_slice(quads);
        let mut hasher = FxHasher::default();
        bytes.hash(&mut hasher);
        self.upload(
            device,
            queue,
            (None, QUADS, hasher.finish()),
            quads,
            frame,
            touched,
        )
    }

    fn upload(
        &mut self,
        device: &Device,
        queue: &Queue,
        (key, id, revision): (Option<ListKey>, u64, u64),
        instances: &[Instance],
        frame: Stamp,
        touched: &mut usize,
    ) -> (u32, u64) {
        let bytes: &[u8] = cast_slice(instances);
        let uploaded = bytes.len() as u64;
        let len = instances.len() as u32;
        if let Some(slot) = self.slots.get_mut(&id) {
            slot.used.touch(frame, touched);
            if slot.revision == revision {
                return (slot.start, 0);
            }
            if len <= slot.capacity {
                slot.revision = revision;
                queue.write_buffer(&self.buffer, u64::from(slot.start) * Instance::SIZE, bytes);
                return (slot.start, uploaded);
            }
        } else {
            Stamp::default().touch(frame, touched);
        }
        let capacity = len.next_power_of_two();
        let start = match self.free.get_mut(&capacity).and_then(Vec::pop) {
            Some(start) => start,
            None => self.reserve(device, queue, capacity),
        };
        let offset = u64::from(start) * Instance::SIZE;
        queue.write_buffer(&self.buffer, offset, bytes);
        let slot = Slot {
            key,
            start,
            capacity,
            revision,
            used: frame,
        };
        if let Some(outgrown) = self.slots.insert(id, slot) {
            let free = self.free.entry(outgrown.capacity).or_default();
            free.push(outgrown.start);
        }
        (start, uploaded)
    }

    fn reserve(&mut self, device: &Device, queue: &Queue, capacity: u32) -> u32 {
        let offset = self.used;
        self.used += u64::from(capacity) * Instance::SIZE;
        if self.used > self.buffer.size() {
            let buffer = instance_buffer(device, self.used.next_power_of_two());
            if offset > 0 {
                let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
                    label: Some("rouge instances grow"),
                });
                encoder.copy_buffer_to_buffer(&self.buffer, 0, &buffer, 0, offset);
                queue.submit([encoder.finish()]);
            }
            self.buffer = buffer;
        }
        (offset / Instance::SIZE) as u32
    }

    pub(super) fn expire(&mut self, stale: impl Fn(Stamp) -> bool) {
        for (_, slot) in self.slots.extract_if(|_, slot| stale(slot.used)) {
            self.free.entry(slot.capacity).or_default().push(slot.start);
        }
        let capacities = self.slots.values().map(|slot| u64::from(slot.capacity));
        let live = capacities.sum::<u64>() * Instance::SIZE;
        if self.used > INSTANCE_MIN_BYTES && self.used > live * 2 {
            self.reset();
        }
    }

    pub(super) fn clear(&mut self, device: &Device) {
        self.buffer = instance_buffer(device, INSTANCE_MIN_BYTES);
        self.reset();
    }

    fn reset(&mut self) {
        self.used = 0;
        self.slots.clear();
        self.free.clear();
    }
}

struct CachedImage {
    target: Target,
    bytes: u64,
    used: Stamp,
}

#[derive(Default)]
pub(super) struct Images {
    cached: FxHashMap<u64, CachedImage>,
    bytes: u64,
    idle: Vec<(u64, u64)>,
}

impl Images {
    pub(super) fn sync(
        &mut self,
        textures: &Textures,
        device: &Device,
        queue: &Queue,
        image: &ImageData,
        frame: Stamp,
        touched: &mut usize,
    ) -> u64 {
        let mut uploaded = 0;
        let cached = self.cached.entry(image.id()).or_insert_with(|| {
            let size = (image.width(), image.height());
            let target = textures.sampled(device, "rouge image", size, image.format());
            write_region(queue, &target.texture, (0, 0), image);
            let bytes = image.byte_len();
            self.bytes += bytes;
            uploaded = bytes;
            CachedImage {
                target,
                bytes,
                used: Stamp::default(),
            }
        });
        cached.used.touch(frame, touched);
        uploaded
    }

    pub(super) fn get(&self, id: u64) -> Option<&Target> {
        self.cached.get(&id).map(|image| &image.target)
    }

    pub(super) fn bytes(&self) -> u64 {
        self.bytes
    }

    pub(super) fn len(&self) -> usize {
        self.cached.len()
    }

    pub(super) fn stamps(&self) -> impl Iterator<Item = Stamp> + '_ {
        self.cached.values().map(|image| image.used)
    }

    pub(super) fn expire(&mut self, stale: impl Fn(Stamp) -> bool) {
        let bytes = &mut self.bytes;
        self.cached.retain(|_, image| {
            let keep = !stale(image.used);
            *bytes -= u64::from(!keep) * image.bytes;
            keep
        });
    }

    pub(super) fn fit(&mut self, frame: u64) {
        if self.bytes <= IMAGE_BUDGET_BYTES {
            return;
        }
        self.idle.clear();
        let idle = self
            .cached
            .iter()
            .filter(|(_, image)| image.used.frame < frame);
        self.idle
            .extend(idle.map(|(id, image)| (image.used.frame, *id)));
        self.idle.sort_unstable();
        for (_, id) in &self.idle {
            if self.bytes <= IMAGE_BUDGET_BYTES {
                break;
            }
            if let Some(image) = self.cached.remove(id) {
                self.bytes -= image.bytes;
            }
        }
    }
}

fn instance_buffer(device: &Device, size: u64) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("rouge instances"),
        size,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}

pub(super) fn write_region(
    queue: &Queue,
    texture: &Texture,
    (x, y): (u32, u32),
    image: &ImageData,
) {
    queue.write_texture(
        TexelCopyTextureInfo {
            origin: Origin3d { x, y, z: 0 },
            ..texture.as_image_copy()
        },
        image.pixels(),
        TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(image.width() * image.format().bytes_per_pixel()),
            rows_per_image: None,
        },
        Extent3d {
            width: image.width(),
            height: image.height(),
            depth_or_array_layers: 1,
        },
    );
}
