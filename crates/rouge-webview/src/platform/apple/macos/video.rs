use super::{Clip, parent};
use crate::engine::Placement;
use crate::platform::SystemEngine;
use crate::video::{VideoEngine, VideoFormat};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, available, define_class, msg_send};
use objc2_app_kit::{NSEvent, NSEventMask, NSView};
use objc2_av_foundation::{
    AVAssetReferenceRestrictions, AVPlayer, AVPlayerItem, AVPlayerItemStatus, AVURLAsset,
    AVURLAssetReferenceRestrictionsKey,
};
use objc2_av_kit::AVPlayerView;
use objc2_core_foundation::CGRect;
use objc2_foundation::{
    NSDictionary, NSKeyValueObservingOptions, NSNumber, NSObjectNSKeyValueObserverRegistration,
    NSString, NSURL, ns_string,
};
use raw_window_handle::HasWindowHandle;
use rouge_core::{SurfaceError, SurfaceStatus};
use rouge_reactive::{ReadSignal, SignalSender, effect, on_cleanup, spawn, spawn_blocking};
use std::ffi::c_void;
use std::io::Write;
use std::mem::DropGuard;
use std::ptr::{NonNull, null_mut};
use std::sync::Arc;
use tempfile::Builder;

const ESCAPE_KEY_CODE: u16 = 0x35;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "RougeVideoObserver"]
    #[ivars = SignalSender<SurfaceStatus>]
    struct VideoObserver;

    impl VideoObserver {
        #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
        fn report_status(&self, _key: Option<&NSString>, item: &AVPlayerItem, _change: Option<&AnyObject>, _context: *mut c_void) {
            let status = match unsafe { item.status() } {
                AVPlayerItemStatus::ReadyToPlay => SurfaceStatus::Live,
                AVPlayerItemStatus::Failed => SurfaceStatus::Failed(SurfaceError::Producer("AVPlayer could not load video".into())),
                _ => SurfaceStatus::Waiting,
            };
            self.ivars().set(status);
        }
    }
);

fn observe_status(
    mtm: MainThreadMarker,
    item: Retained<AVPlayerItem>,
    status: SignalSender<SurfaceStatus>,
) -> impl Drop {
    let observer: Retained<VideoObserver> =
        unsafe { msg_send![super(VideoObserver::alloc(mtm).set_ivars(status)), init] };
    let key = ns_string!("status");
    unsafe {
        item.addObserver_forKeyPath_options_context(
            &observer,
            key,
            NSKeyValueObservingOptions::Initial,
            null_mut(),
        );
    }
    DropGuard::new(observer, move |observer| unsafe {
        item.removeObserver_forKeyPath(&observer, key);
    })
}

fn monitor_escape(
    mtm: MainThreadMarker,
    view: Retained<AVPlayerView>,
    dismiss: SignalSender<bool>,
) -> impl Drop {
    let host = view.window();
    let handle = RcBlock::new(move |event: NonNull<NSEvent>| {
        let key = unsafe { event.as_ref() };
        if key.keyCode() == ESCAPE_KEY_CODE
            && let Some(window) = &host
            && key.window(mtm).as_ref() == Some(window)
            && view.window().as_ref() == Some(window)
            && window.firstResponder().is_some_and(|focus| {
                focus
                    .downcast_ref::<NSView>()
                    .is_some_and(|child| child.isDescendantOf(&view))
            })
        {
            dismiss.set(true);
            return null_mut();
        }
        event.as_ptr()
    });
    let monitor = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &handle)
    };
    DropGuard::new(monitor, |monitor| {
        if let Some(monitor) = monitor {
            unsafe { NSEvent::removeMonitor(&monitor) };
        }
    })
}

fn create_local_item(mtm: MainThreadMarker, url: &NSURL) -> Retained<AVPlayerItem> {
    let restrictions = NSNumber::new_usize(AVAssetReferenceRestrictions::ForbidAll.bits());
    let options = NSDictionary::<NSString, AnyObject>::from_slices(
        &[unsafe { AVURLAssetReferenceRestrictionsKey }],
        &[&restrictions],
    );
    let asset = unsafe { AVURLAsset::URLAssetWithURL_options(url, Some(&options)) };
    unsafe { AVPlayerItem::playerItemWithAsset(&asset, mtm) }
}

impl<T: HasWindowHandle + 'static> VideoEngine for SystemEngine<T> {
    fn mount_video(
        &self,
        bytes: Arc<[u8]>,
        format: VideoFormat,
        autoplay: bool,
        placement: ReadSignal<Placement>,
        status: SignalSender<SurfaceStatus>,
        dismiss: SignalSender<bool>,
    ) {
        let Some(host) = self
            .0
            .window_handle()
            .ok()
            .and_then(|handle| parent(handle.as_raw()))
        else {
            return status.set(SurfaceStatus::Failed(SurfaceError::NotAttached));
        };
        spawn(async move {
            let file = spawn_blocking(move || {
                let mut file = Builder::new()
                    .suffix(format.as_extension())
                    .tempfile()
                    .ok()?;
                file.write_all(&bytes).ok()?;
                Some(file.into_temp_path())
            })
            .await;
            let (Ok(Some(path)), Some(mtm)) = (file, MainThreadMarker::new()) else {
                return status.set(SurfaceStatus::Failed(SurfaceError::Producer(
                    "could not stage video".into(),
                )));
            };
            let Some(url) = NSURL::from_file_path(&path) else {
                return status.set(SurfaceStatus::Failed(SurfaceError::NotAttached));
            };
            let item = create_local_item(mtm, &url);
            let observation = observe_status(mtm, item.clone(), status);
            let player = unsafe { AVPlayer::playerWithPlayerItem(Some(&item), mtm) };
            let view =
                unsafe { AVPlayerView::initWithFrame(AVPlayerView::alloc(mtm), CGRect::ZERO) };
            unsafe {
                player.setAllowsExternalPlayback(false);
                view.setUpdatesNowPlayingInfoCenter(false);
                if available!(macos = 13.0) {
                    view.setAllowsVideoFrameAnalysis(false);
                }
                view.setShowsFullScreenToggleButton(true);
                view.setPlayer(Some(&player));
            }
            let clip = Clip::new(mtm, host, &view);
            let monitor = monitor_escape(mtm, view.clone(), dismiss);
            let shown = view.clone();
            let playback = DropGuard::new(player, move |player| unsafe {
                player.pause();
                view.setPlayer(None);
            });
            if autoplay {
                unsafe { playback.play() };
            }
            effect(move || match placement.get().layout(1.0) {
                Some(layout) => clip.place(&shown, &layout, 1.0),
                None => clip.hide(),
            });
            on_cleanup(move || drop((monitor, observation, playback, path)));
        });
    }
}
