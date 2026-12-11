#[cfg(target_arch = "wasm32")]
use crate::platform::web::files::{decode_within, pick};
#[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
use rfd::AsyncFileDialog;
use rouge_core::{ImageLoadError, IncomingFile};
#[cfg(not(target_arch = "wasm32"))]
use rouge_reactive::spawn_blocking;
#[cfg(all(
    feature = "tokio-rt",
    not(any(
        target_arch = "wasm32",
        target_os = "ios",
        target_os = "android",
        target_os = "macos"
    ))
))]
use rouge_reactive::spawn_tokio;
use rouge_render::ImageData;
use std::future::Future;
#[cfg(any(target_os = "ios", target_os = "android"))]
use std::future::ready;
use std::sync::Arc;

pub fn pick_files(title: &str) -> impl Future<Output = Vec<IncomingFile>> + 'static {
    cfg_select! {
        target_arch = "wasm32" => {
            let _ = title;
            pick()
        }
        any(target_os = "ios", target_os = "android") => {
            let _ = title;
            ready(Vec::new())
        }
        _ => {
            let dialog = AsyncFileDialog::new().set_title(title);
            async move {
                #[cfg(all(feature = "tokio-rt", not(target_os = "macos")))]
                let picked = spawn_tokio(dialog.pick_files()).await.ok().flatten();
                #[cfg(not(all(feature = "tokio-rt", not(target_os = "macos"))))]
                let picked = dialog.pick_files().await;
                let picked = picked.unwrap_or_default();
                picked.iter().map(|file| IncomingFile::from_path(file.path())).collect()
            }
        }
    }
}

pub async fn decode_image_within(
    bytes: Arc<[u8]>,
    max_side: u32,
) -> Result<ImageData, ImageLoadError> {
    cfg_select! {
        target_arch = "wasm32" => decode_within(bytes, max_side).await,
        _ => spawn_blocking(move || rouge_core::decode_image_within(&bytes, max_side))
            .await
            .unwrap_or_else(|error| Err(error.into())),
    }
}
