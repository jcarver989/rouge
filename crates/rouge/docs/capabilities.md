# App capabilities

Optional Cargo features on `rouge` enable persistence, auto-updates, OS dialogs, notifications, external URLs, system web views, Markdown, syntax highlighting, and collaborative editing.

## Persistence (`persist`)

Enable the `persist` feature (`cargo add rouge --features persist`). Provide storage once in the window root, then wrap any `Signal<T>` (`Serialize + DeserializeOwned`) or `KeyedList<K, V>` in `persisted`:

```rust,no_run
use rouge::prelude::*;

fn app() -> impl View {
    provide_storage(app_storage("My App"));
    let draft = persisted("draft", signal(String::new()));
    text_input(draft).placeholder("Saved automatically")
}
```

- On macOS and Linux, `app_storage` stores JSON files under the user config directory (`rouge::persist::config_dir`); during `ROUGE_SCRIPT` runs it automatically uses `MemoryStorage` so scripts start clean.
- In the browser, `app_storage` stores values in `localStorage`.
- Writes are debounced by 400 ms and flushed on scope cleanup. Use `rouge::persist::MemoryStorage` in tests.

See [TodoMVC model](../examples/shared/todo/model.rs) for persisting a `KeyedList`.

## Auto-updates (`updater`)

Enable `updater` (`cargo add rouge --features updater`, which implies `persist` and `open-url`). Updates remain off until a window calls `provide_updater`:

```rust,no_run
use rouge::prelude::*;

fn app() -> impl View {
    provide_updater(updates!());
    let updater = use_updater().expect("root provides updater");

    show(
        move || matches!(updater.status().get(), UpdateStatus::Ready(_)),
        move || button("Restart to update").on_click(move || updater.relaunch()),
    )
}
```

- `updates!()` reads the signed feed URL and public keys embedded by `cargo rouge build`, so local `cargo run` builds stay silent. For custom feeds, use `Updates::new(app_id, version).feed(url, channel, keys)`.
- By default, the updater checks on launch and every 6 hours. Customize with `.check_every(dur)`, `.manual_checks()`, and `.download_automatically()`.
- Drive UI from `updater.status()` (`Idle`, `Checking`, `UpToDate`, `Available(Update)`, `Downloading { .. }`, `Ready(Update)`, `Failed(err)`), call `updater.install()` when `Available`, and `updater.relaunch()` when `Ready` (ready updates also install on quit).
- Desktop installs replace themselves atomically; sandboxed formats (Flatpak, Snap, DMG) report `installable: false`. iOS opens the App Store page; Android invokes Google Play in-app updates.

See [`rouge-update`](../../rouge-update/README.md) for manifest signing and [`rouge-framer`](../../rouge-framer/README.md) for publishing feeds.

## Files, notifications, and opening URLs

| Feature | Key APIs | Notes |
|---|---|---|
| `files` | `rouge::files::pick_files(title)` (async `Vec<IncomingFile>`), `rouge::files::decode_image_within(bytes, max_side)` | Native file picker (`rfd`) on desktop; browser file input on web. |
| `notifications` | `Notification::new(title, body).tag(...).on_click(...)`, `notify(n)`, `notification_permission()`, `request_notification_permission()` | Use `rouge::notification::MemoryNotifier` + `provide_notifier` in tests. |
| `open-url` | `rouge::platform::open_url("https://...")` | Opens the URL in the system browser. |

## System web views (`webview`)

Enable `webview` (`cargo add rouge --features webview`) to embed live web pages placed by Rouge layout:

```rust,no_run
use rouge::prelude::*;
use rouge::webview::{WebContent, web_page, web_view};

fn docs_pane() -> impl View {
    let page = web_page(WebContent::html("<h1>Hello from WebView</h1>"));
    web_view(page).size_full().access_label("Preview")
}
```

- Uses `WKWebView` (macOS/iOS), `WebKitGTK` (Linux X11/XWayland), Android `WebView`, and `<iframe>` (web).
- Higher-level widgets `rouge::widgets::web_card` and `rouge::widgets::board` add toolbar chrome, focus tracking, and multi-artboard canvas zooming.
- **Layering limit:** With a browser compositor worker, pages and videos sit beneath the canvas and show through transparent cutouts. Elsewhere, system web views render above everything Rouge draws, so menus, tooltips, and glass panels cannot overlap them.

See [WebView example](../examples/webview.rs) and [`rouge-webview`](../../rouge-webview/README.md).

## Markdown, syntax highlighting, and editors

| Capability | Feature | Entry points |
|---|---|---|
| Rich Markdown composer | *(built in)* | `rouge::widgets::{composer, ComposerDraft}` + `rouge::widgets::RichText`. |
| Code editor with Tree-sitter | `syntax` | `rouge::widgets::{code_editor, document_highlights, syntax_theme}` + `rouge::syntax::SyntaxStream`. |
| Markdown & streaming transcripts | `markdown` | `rouge::widgets::{markdown, transcript, Message}` + `rouge::markdown::{MarkdownDocument, MarkdownStream}`. |
| Multiplayer CRDT documents | `rouge-editor` | `rouge::core::{editable_document, editor::{Document, Editor, Session}}`. |

See [Code editor](../examples/code_editor.rs) and [Collaborative editor](../examples/collab.rs) for complete apps.
