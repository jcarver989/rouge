# Layout and virtual lists

Rouge lays out elements with Taffy (flexbox, CSS grid, and block layout). Lengths accept `f32` / `i32` points directly or explicit helpers `px(16.0)`, `pct(50.0)`, and `auto()`.

```rust,no_run
use rouge::prelude::*;

fn app_shell(sidebar: impl View, content: impl View) -> impl View {
    div()
        .size_full()
        .flex()
        .row()
        .child(div().w(240.0).h_full().p(16.0).child(sidebar))
        .child(div().flex_1().min_w(0.0).h_full().p(24.0).child(content))
}
```

## Layout methods (`Styled`)

| Group | Methods |
|---|---|
| Display & direction | `.flex()`, `.row()`, `.col()`, `.flex_wrap()`, `.grid()`, `.block()`, `.hidden()` |
| Flex item | `.flex_1()`, `.flex_none()`, `.flex_grow(f32)`, `.flex_shrink(f32)`, `.flex_basis(len)` |
| Alignment | `.items_start/center/end/stretch/baseline()`, `.justify_start/center/end/between/around/evenly()`, `.self_start/center/end/stretch()` |
| Grid | `.grid_cols(u16)`, `.col_span(u16)`, `.col_start(u16)` (plus `rouge::widgets::{column_grid, grid_cell, reading_cell}`) |
| Sizing | `.w(len)`, `.h(len)`, `.size(len)`, `.min_w/h(len)`, `.max_w/h(len)`, `.w_full()`, `.h_full()`, `.size_full()`, `.aspect_ratio(f32)` |
| Spacing | `.gap(len)`, `.gap_x/y(len)`, `.p/px/py/pt/pr/pb/pl(len)`, `.m/mx/my/mt/mr/mb/ml(len)` |
| Positioning & clip | `.relative()`, `.absolute()`, `.inset(len)`, `.top/right/bottom/left(len)`, `.overflow_hidden()` |

## Responsive and touch contexts

Rouge exposes reactive environment signals so one view tree adapts across desktop, tablet, and phone layouts without duplicating views:

| Signal | Type | Meaning |
|---|---|---|
| `window_size()` | `ReadSignal<Size>` | Logical size of the window. |
| `container_size()` | `Memo<Size>` | Size of the nearest `.contain()` ancestor (or window). |
| `is_compact()` | `Memo<bool>` | `true` below `COMPACT_WIDTH` (`600.0` pt), overridable per subtree with `div().compact_below(w)`. |
| `input()` | `ReadSignal<InputKind>` | `InputKind::Pointer` or `InputKind::Touch` (`.is_touch()`). |
| `safe_area()` | `Memo<Edges>` | System insets (notch, Dynamic Island, home indicator). |
| `keyboard_inset()` | `Memo<f32>` | Height of the on-screen soft keyboard in points. |
| `zoom()` | `Signal<f32>` | Global UI zoom factor (`1.0` default). |

Style variants `.compact(|s| ...)`, `.touch(|s| ...)`, and `.pointer(|s| ...)` apply layout or spacing overrides reactively without rebuilding the view.

## Geometry handles (`Anchor`)

Attach an `anchor()` to read an element's measured geometry on demand without triggering per-frame layout cycles:

```rust,no_run
use rouge::prelude::*;

fn measured_box() -> impl View {
    let box_anchor = anchor();
    let label = memo(move || {
        let size = box_anchor.size();
        format!("{:.0} x {:.0}", size.width, size.height)
    });
    div().anchor(box_anchor).p(16.0).child(text(label))
}
```

Use `anchor.fenced_memo(|rect| (value, RectFence::...))` or `scroll_handle.fenced_memo(...)` when deriving coarse thresholds from geometry or scroll offset so the memo only invalidates when crossing a boundary.

## Scrolling

Scrolling runs in the compositor for smooth momentum and zero-layout frames:

- `scroll()` creates a scrollable `Div`; wrap with `scroll_view(...)` from `rouge-widgets` to add a scrollbar and optional `.refresh(loading_signal)`.
- Attach a `ScrollHandle` (`let handle = scroll_handle();`) via `.scroll_handle(handle)` to read `.offset()`, `.extent()`, `.y_below(y)`, `.y_above(y)`, or call `.scroll_to(Point)`.
- Use `div().linked(Leader::Scroller, Link::Sticky { top: 0.0 })` (or `Link::Linear`, `Link::Fixed`, `Link::Align`, `Link::Offset`) for compositor-driven sticky headers and parallax effects without frame-by-frame Rust work.

## Virtual lists

For hundreds or hundreds of thousands of rows, use `virtual_list` instead of `each`. It mounts only visible rows plus an overscan window and scrolls in the compositor:

```rust,no_run
use rouge::prelude::*;

fn large_list() -> impl View {
    let handle = virtual_list_handle();
    virtual_list(|| 100_000usize, 32.0, |index| {
        div()
            .size_full()
            .flex()
            .items_center()
            .px(12.0)
            .child(text(format!("Row {index}")))
    })
    .handle(handle)
    .overscan(4)
    .flex_1()
}
```

| Option | Purpose |
|---|---|
| `rows` (`VirtualSource`) | Accepts `\|\| count`, `Signal<Vec<T>>`, `KeyedList<K, V>`, `Signal<KeyOrder<K>>`, or `virtual_items(count, item)`. Chain `.keyed(...)` / `.keyed_by(...)` for stable row identity. |
| `row_height` (`RowHeight`) | Fixed height (`32.0`) or per-row closure (`\|i\| height(i)`). Call `.measure_rows()` for variable content heights. |
| `.handle(VirtualListHandle)` | Imperative `.scroll_to_row(i, Align::Top \| Center \| Bottom \| Visible)`, `.reveal_row(i, inset)`, `.top_row()`, `.row_bounds(i)`. |
| `.follow_end(Signal<bool>)` | Auto-scroll to the bottom as new rows arrive (chat/logs). |
| `.pinned(\|\| vec![0])` | Keep specific row indices mounted regardless of viewport. |
| `virtual_row_index()` | Inside a row view, returns a `Memo<usize>` tracking that row's current index after inserts or removals. |

## Rules and common mistakes

- **Put `.min_w(0.0)` / `.min_h(0.0)` on flex children that scroll or truncate.** Otherwise flex items refuse to shrink below their intrinsic content size.
- **Give `scroll()` and `virtual_list()` a bounded height** (for example `.flex_1()` inside a `.size_full().flex().col()` parent) so they have a viewport to scroll inside.
- **Use `each` for small dynamic collections (< ~100 items) and `virtual_list` for long lists.**

See [Motion and virtual rows](../examples/shared/motion_view.rs) for a 100,000-row example.
