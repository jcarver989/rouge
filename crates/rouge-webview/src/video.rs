use crate::engine::{PageScale, Placement};
use crate::view::{cutout, track_placement};
use rouge_core::access::Role;
use rouge_core::{Div, Prop, Styled, SurfaceError, SurfaceStatus, anchor, div, occlude};
use rouge_reactive::{
    Callback, ReadSignal, Signal, SignalSender, effect, memo, provide_context, signal, use_context,
};
use std::rc::Rc;
use std::sync::Arc;
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoFormat {
    Mp4,
    QuickTime,
    WebM,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("unsupported video MIME type")]
pub struct UnsupportedVideoFormat;

impl TryFrom<&str> for VideoFormat {
    type Error = UnsupportedVideoFormat;

    fn try_from(mime: &str) -> Result<Self, Self::Error> {
        let mime = mime.split(';').next().unwrap_or_default().trim();
        if mime.eq_ignore_ascii_case("video/x-m4v") {
            return Ok(Self::Mp4);
        }
        [Self::Mp4, Self::QuickTime, Self::WebM]
            .into_iter()
            .find(|format| mime.eq_ignore_ascii_case(format.as_mime()))
            .ok_or(UnsupportedVideoFormat)
    }
}

impl VideoFormat {
    pub fn as_mime(self) -> &'static str {
        match self {
            Self::Mp4 => "video/mp4",
            Self::QuickTime => "video/quicktime",
            Self::WebM => "video/webm",
        }
    }

    pub fn as_extension(self) -> &'static str {
        match self {
            Self::Mp4 => ".mp4",
            Self::QuickTime => ".mov",
            Self::WebM => ".webm",
        }
    }
}

pub trait VideoEngine: 'static {
    fn mount_video(
        &self,
        _bytes: Arc<[u8]>,
        _format: VideoFormat,
        _autoplay: bool,
        _placement: ReadSignal<Placement>,
        status: SignalSender<SurfaceStatus>,
        _dismiss: SignalSender<bool>,
    ) {
        status.set(SurfaceStatus::Failed(SurfaceError::Unsupported("video")));
    }

    fn beneath(&self) -> bool {
        false
    }
}

pub fn provide_video_engine(engine: impl VideoEngine) {
    provide_context(Rc::new(engine) as Rc<dyn VideoEngine>);
}

pub fn build_video(
    bytes: Arc<[u8]>,
    format: VideoFormat,
    autoplay: bool,
    status: Signal<SurfaceStatus>,
    on_dismiss: impl Into<Callback>,
) -> Div {
    let Some(engine) = use_context::<Rc<dyn VideoEngine>>() else {
        status
            .sender()
            .set(SurfaceStatus::Failed(SurfaceError::NotAttached));
        return div();
    };
    let region = anchor();
    let request = memo(track_placement(
        region,
        || PageScale::Zoom(1.0),
        Prop::Static(true),
        Prop::Static(1.0),
    ));
    occlude(move || request.get().1);
    let dismiss = signal(false);
    let close = on_dismiss.into();
    effect(move || {
        if dismiss.get() {
            close.call();
        }
    });
    let current = signal(SurfaceStatus::Waiting);
    effect(move || {
        status.set_if_changed(current.get());
    });
    engine.mount_video(
        bytes,
        format,
        autoplay,
        memo(move || request.get().0),
        current.sender(),
        dismiss.sender(),
    );
    div()
        .relative()
        .anchor(region)
        .role(Role::Group)
        .access_label("Video player")
        .child(
            engine
                .beneath()
                .then(|| cutout(region, move || request.get().0.presence())),
        )
}
