# rouge-reactive

Fine-grained signals, memos, effects, keyed lists, scopes, and async tasks for [Rouge](https://docs.rs/rouge).

`rouge-reactive` requires no GPU or windowing backend and can be used standalone (for example in CLIs, TUIs, or game state). Most Rouge apps access it through `rouge::prelude::*` or `rouge::reactive`.

## Quick start

```rust
use rouge_reactive::{Runtime, memo, signal};

let runtime = Runtime::new();
let _entered = runtime.enter();

let count = signal(2);
let doubled = memo(move || count.get() * 2);
assert_eq!(doubled.get(), 4);

count.set(7);
assert_eq!(doubled.get(), 14);
```

## Core API

| Primitive | Role |
|---|---|
| `Runtime` | Owns the reactive arena and task queue. Call `.enter()` on the thread driving updates. |
| `signal(val)` / `Signal<T>` | `Copy` reactive cell (`.get`, `.with`, `.set`, `.set_if_changed`, `.update`, `.read_only`, `.select`, `.sender`; plus `.toggle` / `.pick` on `Signal<bool>`). |
| `memo(\|\| ...)` / `Memo<T>` | Cached derived `ReadSignal<T>` that propagates only when the `PartialEq` output changes. |
| `effect(\|\| ...)` / `watch(src, f)` | Reactive side effects; `watch` receives `(&current, Option<&previous>)` and runs its handler untracked. |
| `selector(\|\| active)` | O(1) active-key subscription via `sel.is(key) -> ReadSignal<bool>`. |
| `keyed_list(\|v\| v.id)` | Collection with per-key reactive signals, `.reconcile(...)`, `.select(key, f)`, and `.order()`. |
| `Scope`, `provide_context`, `use_context`, `on_cleanup` | Hierarchical ownership, dependency injection, and automatic teardown. |
| `batch(\|\| ...)`, `untrack(\|\| ...)` | Coalesce updates or read without subscribing. |
| `stored(val)`, `Callback` | Arena-backed `Copy` handles for non-reactive state and scope-bound callbacks. |
| `spawn`, `spawn_blocking`, `resource`, `action`, `sleep`, `interval` | Scope-cancelled async tasks, reactive loads, imperative mutations, and timers. |

## Feature flags

| Feature | Default | Enables |
|---|---|---|
| `tokio-rt` | No | `set_tokio` and `spawn_tokio` for scheduling futures onto an external Tokio runtime. |

For app-level patterns and rules, see the [Rouge Reactivity guide](https://docs.rs/rouge/latest/rouge/guide/reactivity/).
