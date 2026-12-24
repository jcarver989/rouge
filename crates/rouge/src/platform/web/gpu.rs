use super::host::{Host, hosts, next_id};
use crate::app::AppError;
use crate::driver::connect;
use crate::platform::warn;
use rouge_render::{Gpu, Warmup};
use std::cell::RefCell;
use std::mem::replace;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlCanvasElement;
use wgpu::util::new_instance_with_webgpu_detection;
use wgpu::{
    Backends, Device, DeviceLostReason, Error as UncapturedError, Instance, InstanceDescriptor,
    Surface, SurfaceTarget,
};

thread_local! {
    static SHARED: RefCell<SharedGpu> = const {
        RefCell::new(SharedGpu {
            gpu: None,
            link: Link::Idle,
        })
    };
}

struct SharedGpu {
    gpu: Option<(u64, Instance, Gpu)>,
    link: Link,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Link {
    Idle,
    Running,
    Abandoned,
    Failed,
}

pub(super) async fn link(
    canvas: &HtmlCanvasElement,
    backends: Backends,
    warmup: &Warmup,
) -> Result<(u64, Gpu, Surface<'static>), AppError> {
    let target = SurfaceTarget::Canvas(canvas.clone());
    let cached = SHARED.with_borrow(|shared| shared.gpu.clone());
    let existing = cached
        .as_ref()
        .map(|(id, _, gpu)| (*id, gpu.device.clone()));
    let mut shared = cached.map(|(_, instance, gpu)| (instance, gpu));
    let instance = async {
        let mut descriptor = InstanceDescriptor::new_without_display_handle();
        descriptor.backends = backends;
        new_instance_with_webgpu_detection(descriptor).await
    };
    let (gpu, surface) = connect(&mut shared, instance, target, warmup).await?;
    let device = match existing {
        Some((id, device)) if device == gpu.device => id,
        _ => {
            let id = next_id();
            watch_device(id, &gpu.device);
            id
        }
    };
    if let Some((instance, cached)) = shared {
        SHARED.with_borrow_mut(|slot| {
            if slot.gpu.is_none() && slot.link != Link::Abandoned {
                slot.gpu = Some((device, instance, cached));
            }
        });
    }
    Ok((device, gpu, surface))
}

fn hosts_on(device: u64) -> Vec<Rc<Host>> {
    let mut hosts = hosts();
    hosts.retain(|host| host.device.get() == Some(device));
    hosts
}

fn watch_device(id: u64, device: &Device) {
    device.set_device_lost_callback(move |reason, message| {
        if matches!(reason, DeviceLostReason::Destroyed) {
            return;
        }
        warn(&format!("the GPU device was lost: {message}"));
        evict(Some(id));
        for host in hosts_on(id) {
            host.lose();
        }
        recover();
    });
    device.on_uncaptured_error(Arc::new(move |error| {
        let hosts = hosts_on(id);
        if hosts.is_empty() || hosts.iter().any(|host| host.context_lost()) {
            return;
        }
        let message = format!("wgpu error: {error}");
        let bug = matches!(error, UncapturedError::Validation { .. });
        assert!(!(bug && cfg!(debug_assertions)), "{message}");
        warn(&message);
    }));
}

pub(super) fn evict(device: Option<u64>) {
    let forgotten = SHARED.with_borrow_mut(|shared| {
        if shared.link == Link::Running {
            shared.link = Link::Abandoned;
        }
        shared.gpu.take_if(|(id, ..)| Some(*id) == device)
    });
    drop(forgotten);
}

pub(super) fn recover() {
    SHARED.with_borrow_mut(|shared| {
        if shared.link == Link::Failed {
            shared.link = Link::Idle;
        }
    });
    relink();
}

fn relink() {
    if SHARED.with_borrow(|shared| shared.link != Link::Idle) {
        return;
    }
    let Some(waiting) = hosts()
        .into_iter()
        .find(|host| host.linkable() && !host.document.hidden())
    else {
        return;
    };
    SHARED.with_borrow_mut(|shared| shared.link = Link::Running);
    let (canvas, backends) = (waiting.canvas.clone(), waiting.backends);
    let (warmup, waiting) = (waiting.warmup.clone(), Rc::downgrade(&waiting));
    spawn_local(async move {
        let linked = link(&canvas, backends, &warmup).await;
        let finished = SHARED.with_borrow_mut(|shared| replace(&mut shared.link, Link::Idle));
        let waiting = waiting
            .upgrade()
            .filter(|host| finished == Link::Running && host.linkable());
        match waiting.map_or(Ok(()), |host| host.relink(linked)) {
            Ok(()) => relink(),
            Err(error) => {
                warn(&format!("could not reconnect to the GPU: {error}"));
                SHARED.with_borrow_mut(|shared| shared.link = Link::Failed);
            }
        }
    });
}
