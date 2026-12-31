#![cfg(target_arch = "wasm32")]

use gloo_timers::future::TimeoutFuture;
use rouge_core::{Rect, SurfaceStatus};
use rouge_reactive::{Runtime, Scope, poll_tasks, signal};
use rouge_webview::video::{VideoEngine, VideoFormat};
use rouge_webview::{Placement, SystemEngine};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlVideoElement, window};

wasm_bindgen_test_configure!(run_in_browser);

async fn wait_until(label: &str, done: impl Fn() -> bool) -> Result<(), JsValue> {
    for _ in 0..500 {
        poll_tasks();
        if done() {
            return Ok(());
        }
        TimeoutFuture::new(10).await;
    }
    Err(format!("timed out waiting for {label}").into())
}

#[wasm_bindgen_test]
async fn verify_native_video_decoding_seeking_and_source_release() -> Result<(), JsValue> {
    let runtime = Runtime::new();
    let _entered = runtime.enter();
    let window = window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    let host = document.create_element("div")?;
    document.body().ok_or("no body")?.append_child(&host)?;
    let canvas: HtmlCanvasElement = document.create_element("canvas")?.dyn_into()?;
    host.append_child(&canvas)?;
    let engine = SystemEngine((canvas.clone(), None));
    let scope = Scope::root();
    let (status, placement) = scope.run(|| {
        let status = signal(SurfaceStatus::Waiting);
        let rect = Rect::new(0.0, 0.0, 320.0, 240.0);
        let placement = signal(Placement {
            frame: rect,
            clip: rect,
            interactive: true,
            ..Placement::default()
        });
        engine.mount_video(
            include_bytes!("seek.mp4").as_slice().into(),
            VideoFormat::Mp4,
            false,
            placement.read_only(),
            status.sender(),
            signal(false).sender(),
        );
        (status, placement)
    });
    let video: HtmlVideoElement = host
        .query_selector("video")?
        .ok_or("no native player")?
        .dyn_into()?;
    wait_until("first frame", || status.get() != SurfaceStatus::Waiting).await?;
    assert_eq!(status.get(), SurfaceStatus::Live);
    assert!(video.controls() && video.paused());
    assert_eq!((video.video_width(), video.video_height()), (64, 48));
    let context: CanvasRenderingContext2d =
        canvas.get_context("2d")?.ok_or("no context")?.dyn_into()?;
    let pixel = || -> Result<_, JsValue> {
        context.draw_image_with_html_video_element(&video, 0.0, 0.0)?;
        Ok(context.get_image_data(16.0, 16.0, 1.0, 1.0)?.data().0)
    };
    wait_until("blue first frame", || {
        pixel().is_ok_and(|rgba| rgba[2] > 200 && rgba[0] < 50)
    })
    .await?;
    video.set_current_time(1.5);
    wait_until("red frame after seeking", || {
        !video.seeking() && pixel().is_ok_and(|rgba| rgba[0] > 200 && rgba[2] < 50)
    })
    .await?;
    video.set_muted(true);
    JsFuture::from(video.play()?).await?;
    wait_until("playback", || video.current_time() > 1.5).await?;
    let url = video.src();
    assert!(url.starts_with("blob:"));
    placement.update(|p| p.clip.size.width = 180.0);
    wait_until("clip resize", || {
        video
            .parent_element()
            .is_some_and(|el| el.client_width() == 180)
    })
    .await?;
    scope.dispose();
    assert!(video.paused() && !video.is_connected() && !video.has_attribute("src"));
    assert!(JsFuture::from(window.fetch_with_str(&url)).await.is_err());
    let invalid = Scope::root();
    let status = invalid.run(|| {
        let status = signal(SurfaceStatus::Waiting);
        engine.mount_video(
            b"not video".as_slice().into(),
            VideoFormat::Mp4,
            false,
            signal(Placement::default()).read_only(),
            status.sender(),
            signal(false).sender(),
        );
        status
    });
    wait_until("decoder error", || {
        matches!(status.get(), SurfaceStatus::Failed(_))
    })
    .await?;
    invalid.dispose();
    assert!(host.query_selector("video")?.is_none());
    host.remove();
    Ok(())
}
