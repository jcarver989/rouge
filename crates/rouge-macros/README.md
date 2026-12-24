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

On a struct with named fields it writes the builder, so only `impl View` is left to you. `struct CountBadge` gets a `count_badge(...)` constructor and tag, plus a setter for each field that is not required:

- **Required**: a field with no attribute is a constructor argument, in declaration order.
- **Optional**: an `Option<T>` field starts as `None`, and its setter takes a `T`.
- **`#[prop(default)]`** or **`#[prop(default = value)]`**: the field starts at that value and gets a setter.
- **`#[prop(flag)]`**: a `bool` that starts `false`, whose setter takes no argument.
- **`#[prop(manual)]`** or **`#[prop(manual = value)]`**: the field starts at that value, and you write its setter.
- **`StyleDelta`**: starts empty and receives every `Styled` method through `DelegateStyle`.

Setters convert by field type: `String` and `Callback` take `impl Into`, `Prop<T>` takes `impl IntoProp<T>`, and `AnyView` takes `impl View`. `Rc<dyn Fn(...) -> T>` and `Box<dyn Fn(...) -> T>` take the bare closure, which may return any `View` where the field returns an `AnyView`. A type alias hides these types from the macro, so spell them out. A setter keeps its field's doc comment.

### `#[rouge::test]`
Marks a synchronous `#[test]` function and initializes a thread-local `rouge_reactive::Runtime` for the duration of the test body.

See the [Rouge Views guide](https://docs.rs/rouge/latest/rouge/guide/views/) for full examples.
