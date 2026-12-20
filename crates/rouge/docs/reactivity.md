# Reactivity

Rouge uses fine-grained reactivity from [`rouge-reactive`](../../rouge-reactive/README.md). Signals, memos, effects, and keyed lists are `Copy` handles backed by a scope arena, so closures capture them without `Rc` or `Arc` cloning.

```rust
use rouge::prelude::*;

let runtime = Runtime::new();
let _entered = runtime.enter();

let count = signal(2);
let doubled = memo(move || count.get() * 2);
assert_eq!(doubled.get(), 4);

count.set(5);
assert_eq!(doubled.get(), 10);
```

## Primitives

| Primitive | Purpose |
|---|---|
| `signal(val)` | Mutable reactive value (`Signal<T>`). Call `.get()`, `.with(\|v\| ...)`, `.set(v)`, `.set_if_changed(v)`, `.update(\|v\| ...)`, `.read_only()`, or `.select(\|v\| ...)`. For `Signal<bool>`, use `.toggle()` and `.pick(on, off)`. |
| `memo(\|\| ...)` | Cached derived computation (`Memo<T>` = `ReadSignal<T>`). Recomputes lazily and notifies downstream readers only when the result changes (`PartialEq`). |
| `effect(\|\| ...)` | Side effect that runs immediately and re-runs whenever any signal it read changes. Automatically disposed with its owning `Scope`. |
| `watch(source, handler)` | Runs `handler(&current, Option<&previous>)` untracked whenever `source()` produces a new `PartialEq` value. |
| `selector(\|\| active_key)` | O(1) active-item check: `sel.is(key)` returns a `ReadSignal<bool>` that only fires for the old and new key, not every row in a list. |
| `keyed_list(\|v\| v.id)` | Reactive collection (`KeyedList<K, V>`) with per-key signals. Updating one item notifies only readers of that key. |
| `batch(\|\| ...)` | Coalesces multiple signal writes so downstream memos and effects run once at the end. |
| `untrack(\|\| ...)` | Reads signals inside a reactive computation without subscribing to them. |
| `stored(val)` / `Callback` | Arena-backed `Copy` handle for non-reactive data (`Stored<T>`) or scope-aware callbacks (`Callback<T>`). |

## Keyed lists and selectors

Prefer `keyed_list` over `Signal<Vec<T>>` when rows update independently, and pair it with `selector` for active selection:

```rust
use rouge::prelude::*;

#[derive(Clone, PartialEq)]
struct Todo {
    id: u64,
    title: String,
    done: bool,
}

let runtime = Runtime::new();
let _entered = runtime.enter();

let todos = keyed_list(|t: &Todo| t.id);
todos.push(Todo { id: 1, title: "Ship docs".into(), done: false });

let selected = signal(Some(1u64));
let is_selected = selector(move || selected.get());

let title = todos.select(1, |t| t.title.clone());
assert_eq!(title.get(), "Ship docs");
assert!(is_selected.is(Some(1)).get());
```

Key `KeyedList` methods: `.keys()`, `.order()`, `.with(&key, f)`, `.with_values(f)`, `.select(key, f)`, `.push`, `.prepend`, `.extend`, `.update(&key, f)`, `.update_all(f)`, `.remove(&key)`, `.move_to(&key, index)`, `.retain(f)`, and `.reconcile(iter)`.

## Scopes and context

Every mounted view runs inside a `Scope`. When a `show`, `switch`, `each`, or window unmounts, its scope disposes all child signals, effects, tasks, and `on_cleanup` hooks.

| Function | Behavior |
|---|---|
| `provide_context(value)` | Attaches `value` to the current scope (visible to all descendants). |
| `use_context::<T>()` | Looks up the nearest ancestor `T` (`Option<T>`). |
| `expect_context::<T>()` | Same as `use_context`, panicking if absent. |
| `on_cleanup(\|\| ...)` | Registers a teardown hook run when the current scope disposes. |

## Async tasks, resources, and actions

Tasks spawned inside a view scope are automatically cancelled when that scope unmounts.

| API | When to use it |
|---|---|
| `spawn(future)` | Run an async task on the UI thread; returns a `Task<T>` (call `.cancel_on_drop()` if owned by a local handle). |
| `spawn_blocking(\|\| ...)` | Offload blocking CPU/IO work to a worker thread pool (non-WASM). |
| `spawn_tokio(future)` | Run a future on an attached Tokio runtime (`tokio-rt` feature; configure via `App::tokio` or `set_tokio`). |
| `resource(source, fetch)` | Reactive async load: re-runs `fetch(key)` whenever `source()` changes. Read `.get()`, `.loading()`, `.with(...)`, or call `.refetch()`. |
| `action(run)` | Imperative async mutation (e.g. form submit): call `.dispatch(input)` with latest-wins generation tracking. Read `.pending()` and `.value()`. |
| `sleep(dur)` / `interval(dur)` | Async timer future and ticking `ReadSignal<u64>`. |
| `signal.sender()` | Produces a `Send + Clone` `SignalSender<T>` to push `.set(...)` / `.update(...)` from background threads. |

```rust,no_run
use rouge::prelude::*;
use std::time::Duration;

fn save_button() -> impl View {
    let save = action(|name: String| async move {
        sleep(Duration::from_millis(50)).await;
        format!("Saved {name}")
    });

    view! {
        <div flex col gap=8.0>
            <button
                label={move || if save.pending() { "Saving..." } else { "Save" }}
                disabled={move || save.pending()}
                on_click={move || save.dispatch("settings.toml".into())}
            />
            <text>{move || save.value().unwrap_or_default()}</text>
        </div>
    }
}
```

## Rules and common mistakes

- **Never read a signal eagerly while building a view.** Wrap reactive reads in a closure (`move || count.get()`) or pass the signal directly to an `IntoProp` method. Use `.get_untracked()` when a one-time snapshot is intentional.
- **Avoid writing a signal unconditionally inside an `effect` that reads it.** Use `memo` for derived values and `watch` when you need the previous value without tracking the handler.
- **Use `batch` for correlated mutations** (for example updating both `x` and `y` in a drag handler) so subscribers only run once.

See [TodoMVC model](../examples/shared/todo/model.rs) and [Settings](../examples/shared/settings_view.rs) for full working examples.
