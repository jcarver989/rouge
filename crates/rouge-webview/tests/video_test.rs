use rouge_webview::video::{UnsupportedVideoFormat, VideoFormat};

#[test]
fn round_trip_supported_video_formats() -> Result<(), UnsupportedVideoFormat> {
    for (format, mime, suffix) in [
        (VideoFormat::Mp4, "video/mp4", ".mp4"),
        (VideoFormat::QuickTime, "video/quicktime", ".mov"),
        (VideoFormat::WebM, "video/webm", ".webm"),
    ] {
        assert_eq!(format.as_mime(), mime);
        assert_eq!(format.as_extension(), suffix);
        assert_eq!(VideoFormat::try_from(mime)?, format);
    }
    Ok(())
}

#[test]
fn normalize_video_mime_parameters_and_aliases() -> Result<(), UnsupportedVideoFormat> {
    assert_eq!(
        VideoFormat::try_from(" Video/QuickTime ; codecs=avc1 ")?,
        VideoFormat::QuickTime
    );
    assert_eq!(
        VideoFormat::try_from("VIDEO/X-M4V; codecs=avc1")?.as_mime(),
        "video/mp4"
    );
    Ok(())
}

#[test]
fn reject_unsupported_types_before_mounting_a_player() {
    for mime in [
        "",
        "video/unknown",
        "video/mp4x",
        "audio/mp4",
        "application/octet-stream",
        "text/plain; video/mp4",
    ] {
        assert_eq!(
            VideoFormat::try_from(mime),
            Err(UnsupportedVideoFormat),
            "{mime}"
        );
    }
}
