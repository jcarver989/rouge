# rouge-render

The `wgpu` SDF renderer, compositor effects, custom WGSL shader pipeline, and zero-copy shared GPU surfaces for [Rouge](https://docs.rs/rouge).

Most apps depend on [`rouge`](https://docs.rs/rouge) and access rendering types via `rouge::prelude::*` or `rouge::render`.

## Core API

| Area | Key types |
|---|---|
| Scene & geometry | `Scene`, `DrawList`, `Command`, `Quad`, `Shadow`, `Sprite`, `ImageQuad`, `Color`, `Point`, `Size`, `Rect`, `Corners`, `Edges`, `Affine`. |
| Built-in effects | `Blur`, `BackdropBlur`, `Glass`, `ColorMatrix`, `Mask`, `BlendMode`. |
| Custom WGSL shaders | `ShaderEffect` trait (`WGSL`, `INPUTS`, `CLOCK`, `uniforms`, `margin`, `content_blur`, `backdrop_blur`), `Inputs`, `EffectInstance`, `Warmup`. |
| Zero-copy GPU surfaces | `surface_channel()`, `SurfaceProducer`, `SurfaceSource`, `SurfaceEvent`, `BufferDesc`, `Sharing`, `SharedBuffer`, `Frame`, `SurfaceStatus`, `SurfaceError`. |
| GPU & headless rendering | `Gpu`, `Renderer`, `Pipelines`, `Target`, `Presenter`, `Atlas`, `ImageData`, `headless` (non-WASM). |

## Custom `ShaderEffect` sketch

```rust
use rouge_render::{Inputs, ShaderEffect};

#[derive(Clone, Copy)]
struct Invert;

impl ShaderEffect for Invert {
    const WGSL: &'static str = "
        fn effect(uv: vec2<f32>) -> vec4<f32> {
            let c = sample_content(uv);
            return vec4<f32>(vec3<f32>(1.0) - c.rgb, c.a);
        }
    ";
    const INPUTS: Inputs = Inputs::CONTENT;
}
```

For usage inside Rouge views, custom shaders, and background-thread GPU surfaces, see the [Rouge Graphics guide](https://docs.rs/rouge/latest/rouge/guide/graphics/).
