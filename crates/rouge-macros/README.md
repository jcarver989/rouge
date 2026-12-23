# rouge-macros

Procedural macros for [Rouge](https://docs.rs/rouge): `view!`, `#[component]`, and `#[rouge::test]`.

Most apps do not depend on `rouge-macros` directly; all three macros are re-exported by `rouge` and `rouge::prelude::*`.

## Macros

### `view! { ... }`
JSX-style markup that expands directly to component function calls and builder chains:

- **Elements**: `<div flex col gap=8.0> ... </div>` calls `div().flex().col().gap(8.0).child(...)`.
- **Component params vs builders**: attributes matching `#[component]` parameters pass as arguments; remaining attributes become builder methods.
- **Shorthands**: `flex` (flag/variable/method), `enter=(a, b)` (multi-arg), `min_w?=opt` (optional), `when:bold=cond` (conditional method), `hover:bg=Ground::SurfaceHover` (namespaced style closure), `let:item` (lazy child closure binding).
- **Interpolated text**: `"Count: {count}"` expands to `text(move || format!("Count: {count}"))`.
- **Control flow & spreads**: `{if cond { a } else { b }}` and `{match ...}` auto-erase branches via `View::into_any()`; `{..iter}` calls `.children(iter)`.

### `#[component]`
Turns a free function into a `view!`-callable component tag while keeping it callable as a normal Rust function. Supports `#[prop(into)]`, `#[prop(reactive)]`, `#[prop(default)]`, `#[prop(optional)]` (inferred for `Option<T>`), and a special `children` parameter (view, lazy closure, or value).

### `#[rouge::test]`
Marks a synchronous `#[test]` function and initializes a thread-local `rouge_reactive::Runtime` for the duration of the test body.

See the [Rouge Views guide](https://docs.rs/rouge/latest/rouge/guide/views/) for full examples.
