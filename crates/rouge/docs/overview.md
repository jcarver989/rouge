# Rouge

Rouge is a signal-driven, GPU-composited UI framework for Rust targeting macOS, Linux, and the web (WebAssembly with WebGPU or WebGL2), with experimental support for iOS and Android.

Views run once when mounted. Signals track the individual properties that read them, compositor animations update transforms and opacity without layout or paint, and idle windows draw zero frames.

```rust,no_run
use rouge::prelude::*;

fn counter() -> impl View {
    let count = signal(0i32);
    view! {
        <div size_full flex col items_center justify_center gap=12.0 p=24.0 bg=Ground::Canvas>
            <text text_size=36.0 bold test_id="count">"{count}"</text>
            <button label="+ 1" test_id="add" on_click={move || count.update(|c| *c += 1)}/>
        </div>
    }
}

fn main() -> Result<(), rouge::AppError> {
    let window = WindowOptions::default().title("Counter").size(320.0, 200.0);
    App::new().window(window, counter).run()
}
```

## Guide

Start with the [Guide](index.md), or jump directly to a topic:

| Section | Guides |
|---|---|
| Fundamentals | [Getting started](getting-started.md) · [Reactivity](reactivity.md) · [Views and control flow](views.md) · [Layout and virtual lists](layout.md) |
| Building UI | [Styling and themes](styling.md) · [Widgets and adaptive UI](widgets.md) · [Input, focus and windowing](input.md) · [Motion and animation](motion.md) · [Graphics, shaders and surfaces](graphics.md) |
| App services | [App capabilities](capabilities.md) |
| Testing and shipping | [Testing and inspection](testing.md) · [Platforms and packaging](platforms.md) |

## Feature flags

Most apps depend only on `rouge` and import `rouge::prelude::*`.

| Feature | Default | Enables |
|---|---|---|
| `all-languages` | Yes | All bundled Tree-sitter grammars when `syntax` or `markdown` is enabled. Disable default features for smaller web bundles. |
| `syntax` | No | `rouge::syntax`, `rouge::widgets::code_editor`, and fenced-code highlighting inside `composer`. |
| `markdown` | No | `rouge::markdown`, `rouge::widgets::markdown`, and `rouge::widgets::transcript` (implies `syntax`). |
| `webview` | No | `rouge::webview`, `rouge::widgets::web_card`, and `rouge::widgets::board`. |
| `persist` | No | `rouge::persist` (`app_storage`, `provide_storage`, `persisted`) backed by files on native and `localStorage` on web. |
| `updater` | No | `rouge::update` (`updates!()`, `Updates`, `provide_updater`, `use_updater`; implies `open-url` and `persist`). |
| `files` | No | `rouge::files` (`pick_files`, `decode_image_within`). |
| `notifications` | No | `rouge::notification` (`Notification`, `notify`, permission helpers). |
| `open-url` | No | `rouge::platform::open_url` for launching external URLs. |
| `emoji-font` | No | Bundles Twemoji (`rouge::widgets::emoji_font()`) for web and deterministic headless screenshots. |
| `devtools` | No | Local inspection socket for the `rouge ui` CLI (`rouge-cli`). Active in debug builds unless `ROUGE_DEVTOOLS=0`; opt-in in release with `ROUGE_DEVTOOLS=1`. |
| `tokio-rt` | No | `App::tokio`, `set_tokio`, and `spawn_tokio` for bridging into a Tokio runtime. |

## Workspace crates

| Crate | Role | Standalone without GPU |
|---|---|---|
| `rouge` | `App`, `WindowOptions`, platform hosts, feature integrations, and `prelude`. | No |
| [`rouge-core`](../../rouge-core/README.md) | Element tree, views, layout, styling, events, compositor, and `TestUi`. | No |
| [`rouge-reactive`](../../rouge-reactive/README.md) | Signals, memos, effects, keyed lists, scopes, and async tasks. | Yes |
| [`rouge-widgets`](../../rouge-widgets/README.md) | Aptos design system, tokens, bundled fonts, icons, and adaptive widgets. | No |
| [`rouge-render`](../../rouge-render/README.md) | `wgpu` SDF renderer, effects, custom WGSL shaders, and shared GPU surfaces. | No |
| [`rouge-macros`](../../rouge-macros/README.md) | `view!`, `#[component]`, and `#[rouge::test]`. | Yes |
| [`rouge-theme`](../../rouge-theme/README.md) | Renderer-neutral palettes, appearances, schemes, and semantic control styles. | Yes |
| [`rouge-markdown`](../../rouge-markdown/README.md) | Incremental Markdown documents, append streams, and rich-text schema. | Yes |
| [`rouge-syntax`](../../rouge-syntax/README.md) | Incremental Tree-sitter syntax highlighting and symbol tags. | Yes |
| [`rouge-editor`](../../rouge-editor/README.md) | Headless multiplayer `SumTree` CRDT documents, transactions, and sync sessions. | Yes |
| [`rouge-webview`](../../rouge-webview/README.md) | System web views placed by Rouge layout. | No |
| [`rouge-update`](../../rouge-update/README.md) | Signed update manifests, feeds, and atomic desktop installs. | Yes |
| [`rouge-framer`](../../rouge-framer/README.md) | Packaging and GitHub Actions publishing preset (`cargo rouge`). | Yes |
| [`rouge-stories`](../../rouge-stories/README.md) | Component workbench for browsing, screenshotting, and checking stories. | No |
| [`rouge-inspect`](../../rouge-inspect/README.md) | Wire protocol and Unix socket client for live UI inspection. | Yes |
| [`rouge-cli`](../../rouge-cli/README.md) | The `rouge ui` command for inspecting and driving running apps. | Yes |

For internals and design invariants, read the [architecture document](../../../design.md).
