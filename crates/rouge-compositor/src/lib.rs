#![cfg(target_arch = "wasm32")]

use postcard::{from_bytes, to_allocvec};
use rouge_core::{
    Commit, CompositorActor, CompositorEvent, Message, Pacing, WindowConfig, WindowId,
};
use rouge_render::{Gpu, Surfaces, Target, Warmup};
use std::panic::set_hook;
use std::time::Duration;
use wasm_bindgen::prelude::*;
use web_sys::{OffscreenCanvas, console};
use wgpu::util::new_instance_with_webgpu_detection;
use wgpu::{Backends, CompositeAlphaMode, DeviceLostReason, InstanceDescriptor, SurfaceTarget};

#[wasm_bindgen]
pub struct Compositor {
    actor: CompositorActor,
    warmup: Warmup,
}

#[wasm_bindgen]
impl Compositor {
    pub async fn open(
        canvas: OffscreenCanvas,
        backends: u32,
        warmup: Vec<u8>,
    ) -> Result<Compositor, JsError> {
        set_hook(Box::new(|info| console::error_1(&info.to_string().into())));
        let warmup: Warmup = from_bytes(warmup.leak())?;
        let mut descriptor = InstanceDescriptor::new_without_display_handle();
        descriptor.backends = Backends::from_bits_retain(backends);
        let instance = new_instance_with_webgpu_detection(descriptor).await;
        let surface = instance.create_surface(SurfaceTarget::OffscreenCanvas(canvas))?;
        let gpu = Gpu::new(instance, Some(&surface))
            .await?
            .with_warmup(warmup.clone());
        gpu.device.set_device_lost_callback(|reason, message| {
            if reason != DeviceLostReason::Destroyed {
                wasm_bindgen::throw_str(&message);
            }
        });
        let modes = surface.get_capabilities(&gpu.adapter).alpha_modes;
        let mut config = gpu
            .surface_config(&surface, (1, 1))
            .ok_or_else(|| JsError::new("unsupported canvas"))?;
        if modes.contains(&CompositeAlphaMode::PreMultiplied) {
            config.alpha_mode = CompositeAlphaMode::PreMultiplied;
        }
        let target = Target::swapchain(&gpu, surface, config);
        let mut actor = CompositorActor::new(gpu.clone(), Surfaces::new(&gpu));
        actor.handle(Message::Open(
            WindowId(0),
            target,
            WindowConfig {
                interval: Duration::from_secs_f64(1.0 / 60.0),
                visible: true,
                pacing: Pacing::Host,
            },
        ));
        Ok(Self { actor, warmup })
    }

    pub fn limit(&self) -> u32 {
        self.actor.gpu().device.limits().max_texture_dimension_2d
    }

    pub fn receive(&mut self, bytes: &[u8]) -> Result<(), JsError> {
        let mut commit: Commit = from_bytes(bytes)?;
        commit.resolve_shaders(&self.warmup);
        self.actor.handle(Message::Commit(WindowId(0), commit));
        Ok(())
    }

    pub fn frame(&mut self, now: f64) -> Result<Option<Vec<u8>>, JsError> {
        let rendered = self.actor.frame(now);
        let presented = self
            .actor
            .events()
            .filter_map(|(_, event)| match event {
                CompositorEvent::Presented(frame) => Some(frame),
                _ => None,
            })
            .last();
        match presented {
            Some(frame) => Ok(Some(to_allocvec(&frame)?)),
            None => Ok(rendered.then(Vec::new)),
        }
    }

    pub fn next_wake(&mut self, now: f64) -> Option<f64> {
        self.actor.next_wake(now)
    }
}
