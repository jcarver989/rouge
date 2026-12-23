# Rouge

A GPU-powered UI framework for Rust that combines the simplicity of declarative UIs with the power of native code. Runs on Desktop (Mac, Linux), Mobile (iOS, Android) and Web.

[Get started](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/getting-started.md) · [Guide](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/index.md) · [Examples](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/platforms.md#run-the-examples) · [API reference](https://docs.rs/rouge)

[![Example](https://raw.githubusercontent.com/jcarver989/rouge/main/docs/images/daybreak.webp)](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/daybreak/mod.rs)

*Example Rouge app that renders 3d assets in real time. [View source](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/daybreak/mod.rs).*

## Why Rouge?

Some frameworks are _easy to use_. Others are _powerful_. Most don't ship with everything you need: state management, routing, testing, a component library, coding agent integration etc. 

Rouge is different.

### Easy to use

Rouge lets you define reusable components via a signal based, declarative UI. Rust code doesn't have to be "ugly".

```rust
use rouge::prelude::*;

fn counter() -> impl View {
    let count = signal(0i32);
    view! {
        <div flex col items_center gap=12.0>
            <text text_size=36.0 bold>"{count}"</text>
            <button label="+ 1" on_click={move || count.update(|n| *n += 1)}/>
        </div>
    }
}
```

### Powerful

Rouge compiles to native code, requires no garbage collector and renders directly on the GPU. It has built-in support for compositing, animation, custom shaders and visual effects.

Build a video editor with real-time previews, a photo editor with thousands of layers, a digital audio workstation with live waveform visualizations, or a simple but blazing fast CRUD app.

### Everything you need

- **Build**: Rouge ships with state management, routing, persistence, virtualization, theming and a full component library.
- **Debug**: Rouge includes a headless renderer, full testing library, CLI and debugging tools. Your coding agent can connect directly to a running app, control it and capture screenshots directly from the renderer. 
- **Distribute**: Rouge includes tools to package your app, publish it and deliver automatic updates.

## Example apps

| Example | What to try |
|---|---|
| [Daybreak](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/daybreak/mod.rs) | Drag the mountain to change the viewpoint, then move the slider to see the shadows shift. |
| [TodoMVC](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/todo/mod.rs) | Add tasks, filter the list and reopen the app to see your saved data. |
| [Settings](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/settings_view.rs) | Explore tabs, form controls and asynchronous actions. |
| [Motion](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/motion_view.rs) | Scroll through 100,000 virtual rows and experiment with springs and keyframes. |
| [Code editor](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/code_editor.rs) | Edit code with live syntax highlighting. |

## Build with a coding agent

Your agent can inspect a running window, replay your interactions and turn a bug into a regression test. Install the [Rouge skill](https://github.com/jcarver989/rouge/blob/main/skills/rouge/SKILL.md) in your project:

```sh
npx skills add jcarver989/rouge --skill rouge
```

## Platform support

Rouge is in early development. APIs can change, and Rouge draws its own widgets rather than wrapping native controls.

| Target | Status |
|---|---|
| macOS, Linux (Wayland and X11) | Supported; screen reader verification is ongoing |
| Web | WebAssembly with WebGPU or WebGL2; no accessibility bridge yet |
| iOS, Android | Experimental; text input and accessibility limitations remain |
| Windows | Not supported |

## Docs

- [Rouge Guide](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/index.md) and [API reference](https://docs.rs/rouge)
- [Architecture](https://github.com/jcarver989/rouge/blob/main/design.md) and [workspace crates](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/overview.md#workspace-crates)

## License

Rouge is [MIT licensed](https://github.com/jcarver989/rouge/blob/main/LICENSE). Bundled fonts and icons retain their own licenses. See the [Daybreak terrain credits](https://github.com/jcarver989/rouge/blob/main/docs/credits.md).
