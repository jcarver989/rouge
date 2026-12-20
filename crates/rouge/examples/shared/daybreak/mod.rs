use rouge::core::{ImageLoadError, decode_image};
use rouge::prelude::*;

#[derive(Clone, Copy)]
struct Light {
    time: f32,
    camera: Point,
}

impl ShaderEffect for Light {
    const WGSL: &'static str = include_str!("relief.wgsl");
    const INPUTS: Inputs = Inputs::CONTENT;

    fn uniforms(&self, values: &mut [f32; 16]) {
        values[..3].copy_from_slice(&[self.time, self.camera.x, self.camera.y]);
    }
}

pub(crate) fn relief() -> Result<ImageData, ImageLoadError> {
    decode_image(include_bytes!("aoraki.png"))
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
fn terrain(data: ImageData, time: Signal<f32>) -> impl View {
    let camera = signal(Point::new(-0.22, 0.955));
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
    };
    view! {
        <div size_full effect=light cursor=Cursor::Grab on_drag=rotate test_id="mountain">
            <image source=data fit=Fit::Fill size_full/>
        </div>
    }
}

#[component]
fn panel() -> Div {
    div()
        .absolute()
        .right(28.0)
        .bottom(28.0)
        .w(344.0)
        .p(24.0)
        .flex()
        .col()
        .gap(12.0)
        .material(Material::SeaGlass)
        .rounded(Corners::all(24.0))
        .test_id("panel")
}

pub(crate) fn daybreak(image: ImageData) -> impl View {
    Theme::provide(UiPalette::dark());
    let time = signal(0.0625);
    view! {
        <div relative size_full>
            <terrain data=image time/>
            <panel>
                <text text_size=18.0 text_color=Ink::Secondary>"Aoraki   /   New Zealand"</text>
                <clock time/>
                <slider value=time format=morning access_label="Time" mt=16.0 test_id="time"/>
            </panel>
        </div>
    }
}
