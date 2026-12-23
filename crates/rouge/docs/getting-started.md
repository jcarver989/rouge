# Getting started

Rouge requires Rust 1.100 or later. Add `rouge` to a new or existing Cargo project:

```sh
cargo new hello-rouge
cd hello-rouge
cargo add rouge
```

On Linux, install the C toolchain, `pkg-config`, and Fontconfig development headers first; see [Linux build dependencies](platforms.md#linux).

## First app

Put this in `src/main.rs` and run `cargo run`:

```rust,no_run
use rouge::prelude::*;

fn morning(time: f32) -> String {
    let minutes = 330 + (240.0 * time).round() as u32;
    format!("{}:{:02} AM", minutes / 60, minutes % 60)
}

#[component]
fn clock(time: Signal<f32>) -> impl View {
    text(move || morning(time.get()))
        .text_size(42.0)
        .test_id("clock")
}

fn app() -> impl View {
    let time = signal(0.0625);
    view! {
        <div size_full flex col gap=12.0 p=24.0 bg=Ground::Canvas>
            <clock time/>
            <slider value=time format=morning access_label="Time" test_id="time"/>
        </div>
    }
}

fn main() -> Result<(), rouge::AppError> {
    let window = WindowOptions::default().title("Daybreak").size(360.0, 144.0);
    App::new().window(window, app).run()
}
```

## Three core rules

1. **Views run once; closures subscribe.** `app` and `clock` execute once at mount. Reading `time.get()` inside `move || morning(time.get())` subscribes only that text node to `time`. Reading `time.get()` eagerly (`text(morning(time.get()))`) snapshots the initial value and emits a stale-read warning in debug builds.
2. **Builders and `view!` are identical.** `view!` expands directly to component function calls and builder methods, so you can mix both styles freely in the same component.
3. **Idle costs nothing; motion runs in the compositor.** When no signal writes and no animation ticks, Rouge draws zero frames. Transform and opacity animations run on the compositor without running layout or paint.

## Configuring `App` and `WindowOptions`

`App::new()` configures process-wide state before launching one or more windows:

| Method | Purpose |
|---|---|
| `.identity(id, name)` | Sets the app identifier and display name (used by menus, notifications, and devtools). |
| `.menus(vec![...])` | Installs native desktop menus (`Menu::app`, `Menu::edit`, `Menu::window`). |
| `.icon(png_bytes)` | Sets the native window icon from PNG bytes (non-WASM). |
| `.fonts([...])` | Registers custom `Font` assets ahead of system fonts; `.system_fonts(false)` disables system fallback. |
| `.effect::<MyEffect>()` | Pre-compiles a custom `ShaderEffect` pipeline at startup. |
| `.tokio(handle)` | Attaches a Tokio runtime handle (`tokio-rt` feature). |
| `.window(options, root)` | Registers a window with its `WindowOptions` and root view builder. |
| `.run()` | Runs the platform event loop (or executes `ROUGE_SCRIPT` headlessly when set). |

`WindowOptions::default()` opens an `800 × 600` resizable window titled `"Rouge"`:

| Method | Purpose |
|---|---|
| `.title(s)` | Window title. |
| `.size(w, h)` / `.min_size(w, h)` | Initial and minimum logical size in points. |
| `.resizable(bool)` / `.maximized(bool)` | Window sizing behavior. |
| `.decorations(Decorations)` | Native server decorations (`Decorations::Server`, default) or custom chrome (`Decorations::Client`). |
| `.path_routing(bool)` | Use History API path routing instead of hash routing in the browser. |
| `.canvas(id)` | Mount into an existing HTML `<canvas id="...">` element in the browser. |

## Next steps

- Learn signals, memos, keyed lists, and async tasks in [Reactivity](reactivity.md).
- Learn `view!`, `#[component]`, and control flow in [Views and control flow](views.md).
- Drive and verify your app without a window in [Testing and inspection](testing.md).
