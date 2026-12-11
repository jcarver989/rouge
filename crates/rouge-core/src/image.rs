use crate::prop::{IntoProp, Prop, PropFrom};
use crate::style::{DelegateStyle, Styled};
use crate::tree::{ElementId, Kind};
use crate::view::{BuildCx, Div, Patch, Queue, View, div};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageError as DecodeError, ImageReader, load_from_memory};
use rouge_macros::component;
#[cfg(not(target_arch = "wasm32"))]
use rouge_reactive::{TaskError, spawn_blocking};
use rouge_reactive::{effect, spawn};
use rouge_render::{ImageData, ImageError};
#[cfg(not(target_arch = "wasm32"))]
use std::fs::read;
use std::io::Cursor;
#[cfg(not(target_arch = "wasm32"))]
use std::io::Error as IoError;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use thiserror::Error;

#[derive(Clone, Debug, PartialEq)]
pub enum ImageSource {
    Data(ImageData),
    #[cfg(not(target_arch = "wasm32"))]
    File(PathBuf),
    Bytes(Arc<[u8]>),
}

impl PropFrom<ImageData> for ImageSource {
    fn prop_from(value: ImageData) -> Self {
        ImageSource::Data(value)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl PropFrom<PathBuf> for ImageSource {
    fn prop_from(value: PathBuf) -> Self {
        ImageSource::File(value)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl PropFrom<&Path> for ImageSource {
    fn prop_from(value: &Path) -> Self {
        ImageSource::File(value.to_owned())
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl PropFrom<&str> for ImageSource {
    fn prop_from(value: &str) -> Self {
        ImageSource::File(value.into())
    }
}

impl PropFrom<Vec<u8>> for ImageSource {
    fn prop_from(value: Vec<u8>) -> Self {
        ImageSource::Bytes(value.into())
    }
}

#[derive(Debug, Error)]
pub enum ImageLoadError {
    #[cfg(not(target_arch = "wasm32"))]
    #[error("failed to read image `{path}`")]
    Read {
        path: PathBuf,
        #[source]
        source: IoError,
    },
    #[error("failed to decode image")]
    Decode(#[from] DecodeError),
    #[error(transparent)]
    Data(#[from] ImageError),
    #[cfg(not(target_arch = "wasm32"))]
    #[error("image loading did not complete")]
    Task(#[from] TaskError),
}

pub fn decode_image(bytes: &[u8]) -> Result<ImageData, ImageLoadError> {
    rgba(load_from_memory(bytes)?)
}

pub fn decode_image_within(bytes: &[u8], max_side: u32) -> Result<ImageData, ImageLoadError> {
    let mut decoder = decoder(bytes)?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    if image.width().max(image.height()) > max_side {
        image = image.thumbnail(max_side, max_side);
    }
    rgba(image)
}

pub fn image_dimensions(bytes: &[u8]) -> Result<(u32, u32), ImageLoadError> {
    let mut decoder = decoder(bytes)?;
    let (width, height) = decoder.dimensions();
    Ok(match decoder.orientation()? {
        Orientation::Rotate90
        | Orientation::Rotate270
        | Orientation::Rotate90FlipH
        | Orientation::Rotate270FlipH => (height, width),
        _ => (width, height),
    })
}

fn decoder(bytes: &[u8]) -> Result<impl ImageDecoder + '_, ImageLoadError> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format();
    Ok(reader.map_err(DecodeError::IoError)?.into_decoder()?)
}

fn rgba(image: DynamicImage) -> Result<ImageData, ImageLoadError> {
    let rgba = image.into_rgba8();
    Ok(ImageData::rgba8(
        rgba.width(),
        rgba.height(),
        rgba.into_raw(),
    )?)
}

fn load(source: ImageSource) -> Result<ImageData, ImageLoadError> {
    match source {
        ImageSource::Data(data) => Ok(data),
        ImageSource::Bytes(bytes) => decode_image(&bytes),
        #[cfg(not(target_arch = "wasm32"))]
        ImageSource::File(path) => match read(&path) {
            Ok(bytes) => decode_image(&bytes),
            Err(source) => Err(ImageLoadError::Read { path, source }),
        },
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Fit {
    Fill,
    #[default]
    Contain,
    Cover,
    None,
}

#[derive(Default)]
pub(crate) struct ImageSpec {
    pub data: Option<ImageData>,
    pub fit: Fit,
}

type ErrorHandler = Rc<dyn Fn(&ImageLoadError)>;

pub struct Image {
    div: Div,
    source: Prop<ImageSource>,
    fit: Fit,
    on_error: Option<ErrorHandler>,
}

#[component]
pub fn image<U>(source: impl IntoProp<ImageSource, U>) -> Image {
    Image {
        div: div(),
        source: source.into_prop(),
        fit: Fit::default(),
        on_error: None,
    }
}

impl Image {
    pub fn fit(mut self, fit: Fit) -> Self {
        self.fit = fit;
        self
    }

    pub fn on_error(mut self, f: impl Fn(&ImageLoadError) + 'static) -> Self {
        self.on_error = Some(Rc::new(f));
        self
    }
}

impl DelegateStyle for Image {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.div
    }
}

fn show(queue: &Queue, id: ElementId, source: ImageSource, on_error: Option<ErrorHandler>) {
    if let ImageSource::Data(data) = source {
        return queue.push(Patch::Image(id, Some(data)));
    }
    let queue = queue.clone();
    spawn(async move {
        let loaded = cfg_select! {
            target_arch = "wasm32" => load(source),
            _ => spawn_blocking(move || load(source))
                .await
                .unwrap_or_else(|error| Err(error.into())),
        };
        match loaded {
            Ok(data) => queue.push(Patch::Image(id, Some(data))),
            Err(error) => {
                queue.push(Patch::Image(id, None));
                if let Some(on_error) = on_error {
                    on_error(&error);
                }
            }
        }
    });
}

impl View for Image {
    fn build(self, cx: &mut BuildCx<'_>) {
        let Image {
            mut div,
            source,
            fit,
            on_error,
        } = self;
        div.spec.kind = Kind::Image(Box::new(ImageSpec { data: None, fit }));
        let id = div.mount(cx);
        let queue = cx.queue.clone();
        match source {
            Prop::Static(source) => show(&queue, id, source, on_error),
            Prop::Dynamic(compute) => {
                effect(move || show(&queue, id, compute(), on_error.clone()));
            }
        }
    }
}
