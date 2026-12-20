# Graphics, shaders and surfaces

Rouge renders everything on the GPU via [`rouge-render`](../../rouge-render/README.md) (`wgpu`). Built-in effects, custom 2D vector painting, custom WGSL shaders, and zero-copy foreign GPU textures all live directly inside the same reactive view tree.

## Built-in effects, masks, and blend modes

Attach effects to any `Div` (all take `IntoProp` so they can respond to signals and animate with `.transition(...)`):

| Method | Effect types |
|---|---|
| `.effect(fx)` / `.effect_at(fx, motion)` | `Blur::new(radius)`, `ColorMatrix::{grayscale, saturate, brightness, contrast, invert, tint}`, or any custom `ShaderEffect`. |
| `.backdrop(fx)` / `.backdrop_at(fx, motion)` | `BackdropBlur::new(radius)`, `Glass::new().blur(24.0).refraction(0.4)` (plus `.tint`, `.dispersion`, `.highlight`, `.edge_width`, `.saturation`, `.light`), or any `ShaderEffect` reading `Inputs::BACKDROP`. |
| `.mask(mask)` | `Mask::linear_gradient(from, to)`, `Mask::radial_gradient(center, radius)`, `Mask::shape()`, `.stops(a, b)`, `.invert()`. |
| `.blend(mode)` | `BlendMode::{Multiply, Screen, Overlay, Darken, Lighten, ColorDodge, ColorBurn, HardLight, SoftLight, Difference, Exclusion, PlusLighter}`. |
| `.shadow(s)` / `.shadows(vec)` | `BoxShadow::new(ox, oy, blur, color).spread(s)` or presets `sm()`, `md()`, `lg()`. |

## 2D drawing (`canvas`)

Use `canvas` for custom charts, diagrams, waveforms, or vector artwork that still participates in layout, hit testing, and reactivity:

```rust,no_run
use rouge::prelude::*;

fn meter(level: Signal<f32>) -> impl View {
    canvas(move |painter| {
        let size = painter.size();
        let fill = Rect::new(0.0, 0.0, size.width * level.get().clamp(0.0, 1.0), size.height);
        painter.fill_rect(Rect::new(0.0, 0.0, size.width, size.height), Color::rgb(0x232536));
        painter.fill_rect(fill, Color::rgb(0x38d39f));
    })
    .w(200.0)
    .h(12.0)
    .rounded(Corners::all(6.0))
    .overflow_hidden()
}
```

`Painter` supports `.fill_rect`, `.quad`, `.fill(&Path, ink)`, `.stroke(&Path, width, ink)`, `.stroke_round`, `.image(&ImageData, rect)`, `.text(...)`, `.run(TextRun)`, and `.region(name, rect)` (paired with `.on_text_hover` / `.on_text_click`). Build paths via `Path::svg("M0 0 ...")` or `Path::builder()`.

## Custom WGSL shaders (`ShaderEffect`)

Implement `ShaderEffect` on a Rust struct to run custom WGSL fragment code over an element's content, its backdrop, or both:

```rust,no_run
use rouge::prelude::*;

#[derive(Clone, Copy)]
struct Ripple {
    frequency: f32,
    strength: f32,
}

impl ShaderEffect for Ripple {
    const WGSL: &'static str = "
        fn effect(uv: vec2<f32>) -> vec4<f32> {
            let offset = sin(uv.y * params.u[0].x) * params.u[0].y * params.inv_size.x;
            return sample_content(uv + vec2<f32>(offset, 0.0));
        }
    ";
    const INPUTS: Inputs = Inputs::CONTENT;

    fn uniforms(&self, uniforms: &mut [f32; 16]) {
        uniforms[0] = self.frequency;
        uniforms[1] = self.strength;
    }

    fn margin(&self) -> f32 {
        self.strength.abs()
    }
}

fn rippled(strength: Signal<f32>) -> impl View {
    div()
        .size(160.0)
        .bg(Ground::Accent)
        .effect(move || Ripple {
            frequency: 24.0,
            strength: strength.get(),
        })
}
```

- Set `INPUTS` to `Inputs::CONTENT`, `Inputs::BACKDROP`, or `Inputs::BOTH`.
- Set `const CLOCK: Option<usize> = Some(index)` to drive a uniform slot from the compositor clock or `.effect_at(fx, motion)`.
- Override `.margin()`, `.content_blur()`, or `.backdrop_blur()` when your shader samples outside the element bounds.
- Call `App::new().effect::<Ripple>()` to pre-compile the shader pipeline at startup and avoid first-frame stalls.

See [Daybreak](../examples/shared/daybreak/mod.rs) (and [`relief.wgsl`](../examples/shared/daybreak/relief.wgsl)) and [Effects](../examples/shared/effects_view.rs) for full working shaders.

## Zero-copy foreign GPU surfaces (`surface`)

Embed live GPU content rendered on another thread (video decoders, 3D scenes, oscilloscopes, game engines) without copying pixels through CPU memory:

```rust,no_run
use rouge::prelude::*;
use rouge::render::{BufferDesc, Frame, Sharing, SurfaceEvent, SurfaceProducer, surface_channel};

fn render_thread(mut producer: SurfaceProducer) {
    while let Some(event) = producer.blocking_recv() {
        match event {
            SurfaceEvent::Configure(cfg) => {
                let desc = BufferDesc::new(cfg.width.max(1), cfg.height.max(1))
                    .sharing(Sharing::Device);
                let _ = producer.configure(desc);
            }
            SurfaceEvent::FrameRequest { .. } => {
                if let Some((buf, _shared)) = producer.acquire() {
                    // Render into _shared.texture() using producer.cx() device & queue.
                    producer.submit(Frame::new(buf));
                }
            }
            SurfaceEvent::Attached | SurfaceEvent::Detached => {}
        }
    }
}

fn viewport() -> impl View {
    let (producer, source) = surface_channel();
    std::thread::spawn(move || render_thread(producer));

    surface(source)
        .size_full()
        .rounded(Corners::all(12.0))
        .fallback(|err| text(err.to_string()).color(Ink::Muted))
}
```

See [Surface example](../examples/surface.rs) for a complete producer rendering animated plasma on a background thread.
