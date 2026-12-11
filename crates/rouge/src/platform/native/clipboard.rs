use arboard::Clipboard as SystemClipboard;
use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder};
use rouge_core::{Clipboard, ClipboardMedia, IncomingFile, PasteRequest};

pub(crate) struct DesktopClipboard(Option<SystemClipboard>);

impl DesktopClipboard {
    pub(crate) fn new() -> Self {
        DesktopClipboard(SystemClipboard::new().ok())
    }

    fn files(&mut self) -> Option<ClipboardMedia> {
        let files = self.0.as_mut()?.get().file_list().ok()?;
        let files: Vec<IncomingFile> = files.into_iter().map(IncomingFile::from).collect();
        (!files.is_empty()).then_some(ClipboardMedia::Files(files))
    }

    fn text(&mut self) -> Option<String> {
        self.0.as_mut()?.get_text().ok()
    }

    fn image(&mut self) -> Option<ClipboardMedia> {
        let image = self.0.as_mut()?.get_image().ok()?;
        let (width, height) = (
            u32::try_from(image.width).ok()?,
            u32::try_from(image.height).ok()?,
        );
        let mut png = Vec::new();
        PngEncoder::new(&mut png)
            .write_image(&image.bytes, width, height, ExtendedColorType::Rgba8)
            .ok()?;
        Some(ClipboardMedia::Png(png))
    }
}

impl Clipboard for DesktopClipboard {
    fn write(&mut self, text: &str) {
        if let Some(clipboard) = &mut self.0 {
            let _ = clipboard.set_text(text);
        }
    }

    fn read(&mut self, request: PasteRequest) {
        let media = request.wants_media();
        if media && let Some(files) = self.files() {
            request.media(files);
        } else if let Some(text) = self.text().filter(|text| !media || !text.is_empty()) {
            request.text(text);
        } else if media && let Some(image) = self.image() {
            request.media(image);
        }
    }
}
