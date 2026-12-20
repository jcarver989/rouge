use rouge::core::{ImageLoadError, decode_image};
use rouge::prelude::*;

#[derive(Clone, Copy)]
struct Light {
    time: f32,
    camera: Point,
    crop: Rect,
}

impl ShaderEffect for Light {
    const WGSL: &'static str = include_str!("relief.wgsl");
    const INPUTS: Inputs = Inputs::CONTENT;

    fn uniforms(&self, values: &mut [f32; 16]) {
        values[..3].copy_from_slice(&[self.time, self.camera.x, self.camera.y]);
        values[4..8].copy_from_slice(&[
            self.crop.origin.x,
            self.crop.origin.y,
            self.crop.size.width,
            self.crop.size.height,
        ]);
    }
}

pub fn relief() -> Result<ImageData, ImageLoadError> {
    decode_image(include_bytes!("../assets/aoraki.png"))
}

fn morning(time: f32) -> String {
    let minutes = 330 + (240.0 * time).round() as u32;
    format!("{}:{:02} AM", minutes / 60, minutes % 60)
}

#[component]
fn clock(time: Signal<f32>) -> impl View {
    text(move || morning(time.get()))
        .text_size(42.0)
        .weight(600.0)
        .test_id("clock")
}

#[component]
pub fn terrain(
    data: ImageData,
    time: Signal<f32>,
    camera: Signal<Point>,
    crop: Signal<Rect>,
) -> impl View {
    let origin = signal(Point::new(0.0, 0.0));
    let rotate = move |event: &DragEvent| match event.phase {
        DragPhase::Start => origin.set(camera.get_untracked()),
        DragPhase::Move => {
            let start = origin.get_untracked();
            camera.set(Point::new(
                start.x + event.translation.x / 380.0,
                (start.y - event.translation.y / 360.0).clamp(0.0, 1.0),
            ));
        }
        DragPhase::End | DragPhase::Cancel => {}
    };
    let light = move || Light {
        time: time.get(),
        camera: camera.get(),
        crop: crop.get(),
    };
    view! {
        <div size_full effect=light cursor=Cursor::Grab on_drag=rotate test_id="mountain">
            <image source=data fit=Fit::Fill size_full/>
        </div>
    }
}

pub fn controls(time: Signal<f32>) -> Div {
    div()
        .w(344.0)
        .p(24.0)
        .flex()
        .col()
        .gap(12.0)
        .material(Material::SeaGlass)
        .rounded(Corners::all(24.0))
        .test_id("panel")
        .child(
            text("Aoraki   /   New Zealand")
                .text_size(18.0)
                .text_color(Ink::Secondary),
        )
        .child(view! { <clock time/> })
        .child(view! { <slider value=time format=morning mt=16.0 test_id="time"/> })
}

pub fn daybreak(image: ImageData) -> impl View {
    Theme::provide(UiPalette::dark());
    with_controls(image, signal(0.0625), signal(Point::new(-0.22, 0.955)))
}

pub fn with_controls(image: ImageData, time: Signal<f32>, camera: Signal<Point>) -> impl View {
    div()
        .relative()
        .size_full()
        .child(terrain(
            image,
            time,
            camera,
            signal(Rect::new(0., 0., 1., 1.)),
        ))
        .child(controls(time).absolute().right(28.).bottom(28.))
}
