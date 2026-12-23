# rouge-webview

System web views placed by [Rouge](https://docs.rs/rouge) layout: `WKWebView` on macOS and iOS, `WebKitGTK` on Linux, Android `WebView`, and `<iframe>` in the browser.

Most apps enable `rouge`'s `webview` feature (`cargo add rouge --features webview`) and access this crate through `rouge::webview` (or higher-level `rouge::widgets::{web_card, board}`).

## Quick start

```rust,no_run
use rouge_core::{Styled, View};
use rouge_webview::{WebContent, web_page, web_view};

fn embedded_page() -> impl View {
    let page = web_page(WebContent::html("<h1>Hello from Rouge</h1>"));
    web_view(page).size_full().access_label("Embedded page")
}
```

## Core API

| Type / Function | Role |
|---|---|
| `WebContent` | `WebContent::url(...)` or `WebContent::html(...).base_url(...)`. |
| `WebViewOptions` | Configure `.content_script(...)`, `.allow_sandbox_fallback()`, `inspectable`, then call `.open(content) -> WebPage`. |
| `web_page(content)` / `WebPage` | Controller handle: `.state()`, `.load(...)`, `.reload()`, `.go_back()`, `.go_forward()`, `.post_message(...)`, `.on_message(...)`, `.on_script_message(...)`, `.focus()`. |
| `web_view(page)` / `WebView` | Rouge `View` positioning the native web view (`.interactive(...)`, `.page_zoom(...)`, `.page_size(...)`, `.exclusive(...)`, `.floating()`, `.fallback(...)`). |
| `exclusive_group()` / `ExclusiveGroup` | Ensures at most one web view in a group is active/mounted at a time. |
| `WebEngine` / `SystemEngine` / `provide_web_engine` | Host integration and custom/test engine injection (`testing::FakeEngine` on non-WASM). |
| `video` | Native video playback bridge (`VideoFormat`, `VideoEngine`, `build_video`). |

## Platform caveats

- **Always on top:** System web views sit above all GPU content rendered by Rouge, so menus, tooltips, and glass panels cannot overlap them.
- **Linux:** Requires X11 (or `XWayland` on Wayland) and `libwebkit2gtk-4.1` 2.40+.
- **Android:** Requires system `WebView` 82+ (compiles, not yet verified on hardware).

See the [Rouge App capabilities guide](https://docs.rs/rouge/latest/rouge/guide/capabilities/) for app-level integration.
