# Rouge

**The simplicity of declarative UI. The power of native code.**

Rouge is UI framework for Rust that runs on Desktop (Mac, Linux), Mobile (iOS, Android) and Web.

[Get started](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/getting-started.md) · [Guide](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/index.md) · [Examples](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/platforms.md#run-the-examples) · [API reference](https://docs.rs/rouge)

## Why Rouge?

In short

[![Daybreak: a time slider moves the sun across the peaks of Aoraki, New Zealand](docs/images/daybreak.webp)](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/daybreak/mod.rs)

*Daybreak, built with Rouge. One signal drives the slider, the clock and the light on the mountain. [View source](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/daybreak/mod.rs).*

## Why Rouge?

A photography app might start with a time picker and a map. What if you could also show where the first light will hit a ridge? In Rouge, the slider and the terrain shader live in the same view and respond to the same state.

- **Declarative UI.** Views run once when mounted. Signals update only the properties that read them.
- **GPU compositing.** Animate transforms and opacity without layout or paint on each frame. Idle windows draw no frames.
- **Adaptive widgets.** The same views can show a popover on desktop and a bottom sheet on a phone.
- **Custom graphics.** Mix widgets with 2D drawing, WGSL shaders and live GPU surfaces from other threads.
- **Testable interactions.** Drive your app headlessly, compare pixels and check how much rendering work a gesture costs.

## A taste of Rouge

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

Clicking the button changes `count`. Rouge updates the text without calling `counter` again. Prefer plain Rust? `view!` expands to [builder calls](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/views.md), so you can mix both styles.

**[Build your first app →](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/getting-started.md)**

## Explore the widgets

[![Rouge widget workbench showing the date picker, its inputs and layout controls](docs/images/workbench.webp)](https://github.com/jcarver989/rouge/blob/main/crates/rouge-widgets-stories/README.md)

Change themes, adjust widget properties and switch between desktop and touch layouts in the interactive workbench. From a Rouge checkout, run:

```sh
cargo run -p rouge-widgets-stories --example workbench
```

[Widget catalog](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/widgets.md) · [Styling and themes](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/styling.md) · [Write your own stories](https://github.com/jcarver989/rouge/blob/main/crates/rouge-stories/README.md)

## See what’s possible

| Example | What to try |
|---|---|
| [Daybreak](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/daybreak/mod.rs) | Drag the mountain to change the viewpoint, then move the slider to see the shadows shift. |
| [TodoMVC](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/todo/mod.rs) | Add tasks, filter the list and reopen the app to see your saved data. |
| [Settings](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/settings_view.rs) | Explore tabs, form controls and asynchronous actions. |
| [Motion](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/shared/motion_view.rs) | Scroll through 100,000 virtual rows and experiment with springs and keyframes. |
| [Code editor](https://github.com/jcarver989/rouge/blob/main/crates/rouge/examples/code_editor.rs) | Edit code with live syntax highlighting. |

[Run the examples →](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/platforms.md#run-the-examples)

## Build with a coding agent

Your agent can inspect a running window, replay your interactions and turn a bug into a regression test. Install the [Rouge skill](https://github.com/jcarver989/rouge/blob/main/skills/rouge/SKILL.md) in your project:

```sh
npx skills add jcarver989/rouge --skill rouge
```

<details>
<summary>Try a Pomodoro timer prompt without installing the skill</summary>

Open an empty directory in your coding agent and paste this prompt. Swap the timer for your own idea if you like.

```text
Build a Pomodoro timer in Rust using Rouge. Start by reading the Rouge skill:
skills/rouge/SKILL.md

Give it a circular progress indicator, adjustable focus and break lengths,
smooth transitions, and light and dark themes.

Run the app. Use Rouge’s headless tools to test starting, pausing and
resetting the timer. Inspect screenshots in both themes and fix any issues.
```

![A Pomodoro timer built with Rouge, showing a focus session in light mode and a break in dark mode](docs/images/pomodoro.webp)

</details>

[Testing and inspection](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/testing.md) · [Live app inspection with the CLI](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/testing.md#live-app-inspection-rouge-ui)

## Platform support

Rouge is in early development. APIs can change, and Rouge draws its own widgets rather than wrapping native controls.

| Target | Status |
|---|---|
| macOS, Linux (Wayland and X11) | Supported; screen reader verification is ongoing |
| Web | WebAssembly with WebGPU or WebGL2; no accessibility bridge yet |
| iOS, Android | Experimental; text input and accessibility limitations remain |
| Windows | Not supported |

[Platform setup and limitations](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/platforms.md) · [Package and publish an app](https://github.com/jcarver989/rouge/blob/main/crates/rouge-framer/README.md) · [Deliver updates](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/capabilities.md#auto-updates-updater)

## Documentation

- [Rouge Guide](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/index.md) and [API reference](https://docs.rs/rouge)
- [Architecture](https://github.com/jcarver989/rouge/blob/main/design.md) and [workspace crates](https://github.com/jcarver989/rouge/blob/main/crates/rouge/docs/overview.md#workspace-crates)

## License

Rouge is [MIT licensed](https://github.com/jcarver989/rouge/blob/main/LICENSE). Bundled fonts and icons retain their own licenses. See the [Daybreak terrain credits](https://github.com/jcarver989/rouge/blob/main/docs/credits.md).
