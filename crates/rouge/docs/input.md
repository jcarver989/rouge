# Input, focus and windowing

Rouge handles pointer, touch, keyboard, focus, shortcuts, native menus, clipboard, URL routing, and text editing through a single cross-platform model.

## Pointer, drag, scroll, and drop events

Attach handlers directly on `div()` (or in `view!` attributes):

| Handler | Event type | Notes |
|---|---|---|
| `.on_click(f)` / `.on_double_click(f)` | `&PointerEvent` | `.position`, `.button`, `.modifiers`, `.click_count`, `.local()`, `.stop_propagation()`. |
| `.on_activate(f)` | `()` | Fires on click, Enter, or Space; sets `Cursor::Pointer`. Prefer this for custom clickable controls. |
| `.on_pointer_down/up/move(f)` | `&PointerEvent` | Call `event.capture()` on down to keep receiving move/up outside bounds. |
| `.on_hover(f)` / `.on_press(f)` | `bool` | Fires on enter/leave or press/release transitions. |
| `.on_drag(f)` | `&DragEvent` | `.phase` (`Start`, `Move`, `End`, `Cancel`), `.translation`, `.delta`, `.velocity`. Pair with `.drag_axis(DragAxis)`. |
| `.on_scroll(f)` / `.on_pinch(f)` | `&ScrollEvent` / `&PinchEvent` | Wheel/trackpad scroll and pinch-to-zoom gestures. |
| `.on_file_drop(f)` | `&FileDropEvent` | Native and web drag-and-drop files (`IncomingFile`). |

## Keyboard, focus, and shortcuts

```rust,no_run
use rouge::prelude::*;

struct Save;

fn editor_pane() -> impl View {
    let focus = focus_handle();
    let shortcut = use_binding::<Save>();

    div()
        .focusable()
        .track_focus(focus)
        .bind_key("cmd-s", Save)
        .on_action(|_: &Save| {})
        .child(text(move || {
            shortcut
                .get()
                .map(|chord| chord.display(rouge::core::key_convention()))
                .unwrap_or_default()
        }))
}
```

- **Focus management:** Create a `FocusHandle` with `focus_handle()`, attach via `.track_focus(handle)`, and call `.focus()`, `.blur()`, or `.is_focused()`.
- **Focus scopes & policies:** `.focusable()`, `.tab_index(n)`, `.focus_policy(FocusPolicy::{Tab, Roving, None})`, `.autofocus()`, `.focus_scope()`, `.modal_focus_scope()`, `.preserve_focus()`. For arrow-key navigation in toolbars or lists, use `RovingFocus` (`rouge::widgets`).
- **Typed actions & keymaps:** Bind chords with `.bind_key("cmd-s", MyAction)` and handle them anywhere in the focus ancestry with `.on_action(|_: &MyAction| ...)`. `Chord::parse` supports `"cmd"` (Command on Apple, Ctrl on Linux/web), `"ctrl"`, `"alt"`, `"shift"`, and `"secondary"`. `use_binding::<MyAction>()` returns a `Memo<Option<Chord>>` for displaying live shortcut hints.
- **Back navigation:** Register `rouge::core::on_back(|| handled)` for Escape/hardware-back/browser-back handling (LIFO stack, auto-unregistered on scope cleanup).

## Window chrome, menus, routing, and OS helpers

| API | Purpose |
|---|---|
| `window_handle()` | Control the window: `.set_title(...)`, `.navigate(path)`, `.redirect(path)`, `.minimize()`, `.zoom()`, `.close()`, `.start_drag()`, `.start_resize(edge)`, `.quit()`, `.dispatch_action(T)`, `.copy_text(...)`. |
| `route()` | Reactive `ReadSignal<String>` of the current route path (synced with the browser URL when running on web; enable `WindowOptions::path_routing(true)` for History API paths). |
| `Menu` / `MenuItem` | Pass to `App::menus(...)` for native macOS/desktop menu bars, or `menu_bar(menus)` / `context_menu` for in-window menus. Includes `Menu::app`, `Menu::edit()` (`EditAction`), and `Menu::window()`. |
| `window_focused()` / `modifiers()` | Reactive signals for window focus state and held modifier keys. |
| `haptic` | Touch-gated feedback: `haptic::impact()`, `haptic::selection()`, `haptic::threshold()`, `haptic::long_press()`, `haptic::toggle(bool)`. |
| `locale()` | Formats times according to the system or window locale (`TimeFormat::TwelveHour` / `TwentyFourHour`). |

## Low-level text editing

Most apps use `text_input`, `search_field`, `composer`, or `code_editor` from `rouge::widgets`. When building custom editors, `rouge::core` exposes two primitives directly:

- `editable(Signal<String>)` (or `(Signal<Editor>, BlockId)`): single- or multi-line input with IME, clipboard, selection (`Signal<Range<usize>>`), `InputHints`, `EnterKey`, `ContentType`, `.on_submit(...)`, `.on_paste(...)`, and `.spans(...)`.
- `editable_document((Signal<Editor>, ViewId))`: multi-block rich document backed by [`rouge-editor`](../../rouge-editor/README.md) with `.blocks(|block_id| ...)`, `.mark_style(...)`, `.atom_style(...)`, and `.parse_paste(...)`.

## Rules and common mistakes

- **Use `cmd-` in chords, not `meta-` or `ctrl-`,** so shortcuts follow Apple (`⌘`) on macOS/iOS and `Ctrl` on Linux/web automatically.
- **Prefer `.on_activate` over `.on_click`** for non-widget interactive divs so keyboard users (Enter/Space) can trigger them too.
- **Never block the UI thread inside an event handler.** Spawn async or blocking work with `spawn` / `spawn_blocking` / `action`.
