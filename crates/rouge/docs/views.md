# Views and control flow

Every UI node implements `View`. Views are built once into an arena-backed element tree and updated in place by reactive bindings and structural fragments.

## Core primitives

| Constructor | Produces | Typical use |
|---|---|---|
| `div()` | `Div` | Container, layout box, styled surface, event target. |
| `text(value)` | `Text` | Static or reactive text (`IntoProp<String>`). |
| `rich_text(value, spans)` | `Text` | Styled spans (`Vec<(Range<usize>, SpanStyle)>`) with hover/click range hooks. |
| `image(source)` | `Image` | Raster images from `ImageData`, bytes, or file path, with `.fit(Fit)`. |
| `icon(path)` | `Icon` | Vector `Path` (including `IconName` from `rouge-widgets`). |
| `canvas(\|painter\| ...)` | `Canvas` | Custom 2D vector, text, and image drawing. |

`AnyView` erases concrete view types via `.into_any()`. `()`, `Option<T>`, and `Vec<T>` also implement `View`.

## Builder API vs `view!`

`view!` expands directly into component calls and builder methods — both produce identical code and can be mixed freely:

```rust,no_run
use rouge::prelude::*;

#[component]
fn stat_card(
    #[prop(into)] label: String,
    value: ReadSignal<i32>,
    #[prop(default)] highlight: bool,
) -> impl View {
    view! {
        <div
            flex col gap=4.0 p=16.0 rounded={Corners::all(12.0)}
            bg={if highlight { Ground::Elevated } else { Ground::Surface }}
            hover:bg=Ground::SurfaceHover
        >
            <text text_size=12.0 color=Ink::Muted>{label}</text>
            <text text_size=28.0 bold>"{value}"</text>
        </div>
    }
}
```

### `view!` syntax reference

| Syntax | Expands to |
|---|---|
| `<tag attr=val>` | Calls `tag(...)` for `#[component]` params, then `.attr(val)` for remaining attributes. |
| `<tag flex>` | `true` for a `#[prop(default)] bool` param, shorthand `flex=flex` for another param, or `.flex()` builder call. |
| `<tag enter=(a, b)>` | Multi-argument builder call `.enter(a, b)` (or tuple argument for a component param). |
| `<tag min_w?=opt>` | Passes `opt` to an optional param, or applies `.min_w(v)` only when `opt` is `Some(v)`. |
| `<tag when:bold=is_active>` | Calls `.bold()` only when `is_active` is `true` (`when:m=(cond, a, b)` for args). |
| `<tag hover:bg=Ground::SurfaceHover>` | Groups namespaced attrs into `.hover(\|s\| s.bg(Ground::SurfaceHover))`. |
| `"Count: {count}"` | Reactive `text(move \|\| format!("Count: {count}"))` whenever `{...}` interpolation is present (`{{` escapes `{`). |
| `{if cond { a } else { b }}` / `{match x { ... }}` | Automatically type-erases each branch via `.into_any()`. |
| `{..iter}` | Calls `.children(iter)` on the parent element. |
| `<each items=... key=... let:item>` | Binds the closure parameter(s) of a component's lazy `children` closure. |

### `#[component]` parameter attributes

Attach `#[component]` to a free function so it can be called as a tag in `view!` (and still called as a normal Rust function):

- `#[prop(into)]` — converts arguments with `Into::into`.
- `#[prop(reactive)]` — converts arguments with `IntoProp::into_prop`.
- `#[prop(default)]` — defaults to `Default::default()` when omitted; `bool` params become bare flags.
- `#[prop(optional)]` — automatically inferred for `Option<T>`; accepts `attr=val` (wrapped in `Some`) or `attr?=opt`.
- A parameter named `children` receives tag content as `impl View`, a lazy closure (`impl Fn(...)`, bound via `let:name`), or a single value (`String`, `impl IntoProp<String, _>`). Without a `children` parameter, tag children are appended via `.child(...)`.

## Reactive props vs structural control flow

Most properties accept `IntoProp<T, _>`: a static value, a `Signal` / `Memo`, or a `move || ...` closure. Changing an `IntoProp` patches only that property.

Use structural control flow when nodes mount, unmount, or reorder:

| Helper | Purpose |
|---|---|
| `show(cond, \|\| view)` | Mounts `view` while `cond()` is `true`; chain `.otherwise(\|\| fallback)`. Supports `.enter(pose, timing)` and `.exit(pose, timing)`. |
| `switch(key_fn, \|k\| view)` | Rebuilds only when the `PartialEq` key changes. Supports `.enter` / `.exit`. |
| `each(items, key_fn, \|item: ReadSignal<T>\| view)` | Reconciles keyed children in place, preserving per-row scopes and DOM/element identity. Supports `.enter` / `.exit`. |
| `dynamic(\|\| view)` | Rebuilds a subtree whenever any signal read inside the closure changes. Use for non-reactive properties or switching shapes without a key. |
| `overlay(\|\| view)` | Mounts into the nearest `.frame()` overlay host or the window overlay root (used by modals, sheets, popovers, and toasts). |
| `summon(\|val, handle\| view)` | Imperatively mounts/replaces a view on demand via `handle.show(val)` and clears it with `handle.clear()`. |

```rust,no_run
use rouge::prelude::*;

fn item_list(items: Signal<Vec<(u64, String)>>) -> impl View {
    div().flex().col().gap(8.0).child(
        each(
            move || items.get(),
            |(id, _)| *id,
            |row: ReadSignal<(u64, String)>| {
                text(move || row.with(|(_, label)| label.clone()))
            },
        )
        .enter(Pose::new().opacity(0.0).scale(0.95), Spring::snappy()),
    )
}
```

## Conditional styling and builder helpers

- `Apply::when(cond, f)` and `Apply::when_some(opt, f)` work on any builder type at build time.
- On `Div`, `.when(reactive_bool, |s| s.bg(...))` is a **reactive style variant** that toggles a `StyleDelta` without rebuilding the element.

## Rules and common mistakes

- **Prefer reactive props over `dynamic`.** `dynamic` tears down and rebuilds its entire subtree on every change; reserve it for properties that aren't reactive or when switching view structures.
- **Give `each` stable IDs, not vector indices.** Using an index as a key defeats identity preservation when items insert or reorder.
- **Use `.frame()` to scope overlays** inside a preview stage or pane; otherwise `overlay(...)` mounts at the window root.

See [Counter](../examples/shared/counter_view.rs) and [TodoMVC](../examples/shared/todo/mod.rs) for complete examples.
