use rouge::core::{ImageLoadError, decode_image};
use rouge::prelude::*;
use rouge::widgets::{Icon, IconName};

const PHOTO: &[u8] = include_bytes!("../assets/aoraki.jpg");

#[derive(Clone, Copy)]
struct Develop(f32);

impl ShaderEffect for Develop {
    const WGSL: &'static str = include_str!("develop.wgsl");
    const INPUTS: Inputs = Inputs::CONTENT;

    fn uniforms(&self, values: &mut [f32; 16]) {
        values[0] = self.0;
    }
}

#[component]
fn develop(photo: ImageData, exposure: Signal<f32>) -> impl View {
    let grade = move || Develop(exposure.get());
    view! {
        <div relative flex_1 min_h=0.0>
            <div size_full effect=grade test_id="photo">
                <image source=photo fit=Fit::Cover size_full/>
            </div>
            <card test_id="card">
                <text text_color=Ink::Secondary>"Exposure"</text>
                <text text_size=44.0 test_id="stops">
                    "{exposure:+.2} EV"
                </text>
                <slider value=exposure range={(-2.0, 2.0)}
                    test_id="exposure"/>
            </card>
        </div>
    }
}

#[component]
fn card() -> Div {
    div()
        .absolute()
        .right(32.0)
        .bottom(32.0)
        .w(336.0)
        .p(24.0)
        .flex()
        .col()
        .gap(12.0)
        .material(Material::SeaGlass)
        .rounded(Corners::all(24.0))
}

pub fn photograph() -> Result<ImageData, ImageLoadError> {
    decode_image(PHOTO)
}

pub fn darkroom(photo: ImageData) -> impl View {
    Theme::provide(UiPalette::dark());
    with_exposure(photo, signal(-1.4))
}

pub fn with_exposure(photo: ImageData, exposure: Signal<f32>) -> impl View {
    let header = div()
        .flex()
        .items_center()
        .h(56.0)
        .flex_shrink(0.0)
        .px(20.0)
        .gap(12.0)
        .material(Material::Mist)
        .child(Icon::new(IconName::AudioLines, Ink::Accent).size(22.0))
        .child(text("Tide Photo").weight(700.0).text_size(18.0))
        .child(
            text("/   Aoraki at sunrise")
                .text_color(Ink::Muted)
                .text_size(15.0),
        );
    div()
        .size_full()
        .flex()
        .col()
        .material(Material::Shore)
        .child(header)
        .child(view! { <develop photo exposure/> })
}
