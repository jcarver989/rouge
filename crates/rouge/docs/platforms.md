# Platforms and packaging

Rouge targets macOS, Linux, and the web from one codebase, with experimental support for iOS and Android.

## Platform support summary

| Platform | Status | Backend |
|---|---|---|
| macOS | Supported | `wgpu` (Metal), `winit`, AccessKit |
| Linux (Wayland & X11) | Supported | `wgpu` (Vulkan/GL), `winit`, AccessKit |
| Web | Supported | WebAssembly + WebGPU (automatic WebGL2 fallback) |
| iOS | Experimental | `wgpu` (Metal), `UIKit` |
| Android | Experimental | `wgpu` (Vulkan/GLES), `GameActivity` (`cdylib`), API 30+ |
| Windows | Not supported | — |

## Run the examples

From a checkout of the Rouge repository, install [Mise](https://mise.jdx.dev), run `mise trust` and `mise install`, then launch examples with `mise run run <example> [platform]`:

```sh
mise run examples            # list examples and supported platforms
mise run run todomvc         # desktop
mise run run todomvc web     # browser
mise run run todomvc ios     # iOS simulator
mise run run smoke android   # connected arm64 Android device or emulator
```

| Example | Demonstrates | Platforms |
|---|---|---|
| `todomvc` | Keyed lists, filters, routing, and `persist` | Desktop, web, iOS |
| `daybreak` | Slider driving a clock and a custom WGSL terrain shader | Desktop |
| `collab` | Multi-pane collaborative editing with simulated network delays | Desktop |
| `counter` | Signals, `memo`, and `show` | Desktop |
| `glass` | Liquid glass backdrop refraction | Desktop |
| `effects` | Blur, color matrix, masks, blend modes, and custom WGSL | Desktop |
| `motion` | 100,000 virtual rows, springs, keyframes, and FLIP layout transitions | Desktop |
| `diff` | Syntax-highlighted diff view | Desktop |
| `settings` | Tabs, controls, and async `action` | Desktop |
| `surface` | Zero-copy GPU texture rendered on a background thread | Desktop |
| `webview` | Embedded live web pages | Desktop, web, iOS |
| `smoke` | Mobile form, sheet, and list packaged with `rouge-framer` | Android |

Feature-gated examples can also be run directly with Cargo:

```sh
cargo run -p rouge --example code_editor --features syntax
cargo run -p rouge --example board --features webview
```

## Linux

Install a C toolchain, `pkg-config`, and Fontconfig headers before building a Rouge app. On Debian/Ubuntu:

```sh
sudo apt install build-essential pkg-config libfontconfig-dev
```

Running examples from the Rouge workspace checkout also requires `libwebkit2gtk-4.1-dev` because `rouge`'s dev-dependencies enable the `webview` feature. Standalone apps only need WebKitGTK when they enable `webview`.

## Web (WebAssembly)

Install Python 3, the `wasm32-unknown-unknown` target, and `wasm-bindgen-cli` matching `wasm-bindgen` in `Cargo.lock`. After `mise run run todomvc web`, open `http://localhost:8000` (append `?rouge_backend=gl` to force WebGL2).

To keep animations running while the UI thread is busy, build `rouge-compositor` for `wasm32-unknown-unknown` with `wasm-bindgen --target web`. Bundle `crates/rouge-compositor/worker.js` alongside `rouge_compositor.js` and pass the module worker URL to `WindowOptions::compositor_worker`. Ship the worker and page from the same build. Each worker draws to an `OffscreenCanvas` above the window's input canvas, and pointer events pass through it. It receives scene changes, not UI events, and runs its own animation frames. Register custom shaders with `App::effect` so the worker can look them up by index.

The compositor stays inline for a custom canvas, an explicit present mode or `?rouge_compositor=inline`. It falls back to inline rendering if the worker fails, an effect isn't registered or a view attaches an in-process GPU surface. With `?rouge_profile=1`, look for `rouge:composite` in the worker's performance timeline and `rouge:update` on the page.

**Smaller web bundles:**
- Disable default features on `rouge` (`default-features = false`) and opt into only the features you use.
- For selective syntax highlighting, add `rouge-syntax` with `default-features = false` and specific `lang-*` features (for example `lang-rust`).
- Web builds compress with `wasm-opt` and Brotli when available; configure static hosts to serve `.br` files with `Content-Encoding: br`.

## iOS simulator

On an Apple Silicon Mac with full Xcode selected, install an iOS simulator runtime and the `aarch64-apple-ios-sim` target, then run `mise run run todomvc ios`. Set `ROUGE_IOS_DEVICE` to any name or UDID from `xcrun simctl list devices available` to choose a different simulator.

## Android

Android requires API level 30+, `ANDROID_HOME`, a JDK (`java` and `keytool`), `cargo-ndk`, and the `aarch64-linux-android` Rust target. Run `cargo rouge setup android` once to install the pinned NDK and build tools.

An Android app compiles as a `cdylib` exporting `android_main`:

```rust,ignore
use rouge::platform::AndroidApp;
use rouge::prelude::*;

#[unsafe(no_mangle)]
extern "Rust" fn android_main(android: AndroidApp) {
    let run = App::new()
        .android(android)
        .window(WindowOptions::default(), app)
        .run();
    if let Err(error) = run {
        eprintln!("{error}");
    }
}
```

## Packaging and publishing (`rouge-framer`)

Use [`rouge-framer`](../../rouge-framer/README.md) in a `.framer/` project to generate GitHub Actions publishing workflows, native `ios/` and `android/` projects, signed macOS disk images, Linux tarballs, GitHub Pages deployments, and signed auto-update feeds via `cargo rouge`.

## Current limits

- **Windows** is not supported.
- **Custom rendering:** Rouge draws all widgets itself rather than wrapping native OS controls.
- **Accessibility:** macOS and Linux expose roles, names, states, and text ranges through AccessKit (VoiceOver listening and Linux screen-reader verification are ongoing). Android attaches `accesskit_android` (TalkBack editing unverified on hardware). Web has no accessibility bridge yet.
- **Mobile text input:** Android `GameTextInput` holds at most 64 KiB for IME composition (longer fields fall back to committed text and key events). iOS soft-keyboard composition is not yet hardware-verified.
- **System web views (`webview`):** Always render above Rouge content (cannot be covered by menus, tooltips, or glass). Linux requires X11/XWayland and `libwebkit2gtk-4.1` 2.40+; Android requires WebView 82+ (untested on hardware).
