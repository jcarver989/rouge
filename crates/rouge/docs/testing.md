# Testing and inspection

Use a headless script to reproduce an interaction, `TestUi` to lock it in as a Rust integration test, or the `rouge ui` CLI to inspect and drive a running window. All three share the same step vocabulary and `test_id` targeting.

## Headless scripts (`ROUGE_SCRIPT`)

Run any Rouge binary without opening a window by setting `ROUGE_SCRIPT` to a file path or `-` (stdin):

```sh
ROUGE_SCRIPT=- ROUGE_SHOTS=target/shots cargo run -p rouge --example daybreak <<'STEPS'
outline --interactive
expect text clock "5:45 AM"
explain click time
expect text clock "7:30 AM"
shot morning
STEPS
```

- Exits nonzero if any step or expectation fails.
- Set `ROUGE_SCRIPT_FORMAT=json` for machine-readable output and `ROUGE_SHOTS=<dir>` to save PNGs (rendering still requires a graphics adapter).
- Starts with empty `app_storage` and ignores system fonts so output is reproducible across machines.

### Targets and step reference

Target elements by `test_id` (`time`), indexed match (`row#2` for the third match), quoted text (`"Save"`), window point (`@120,80`), or element-relative point (`time@12,8`). Prefer stable `test_id` values in regression tests.

| Category | Steps |
|---|---|
| Interact | `click <t>`, `double-click <t>`, `right-click <t>`, `hover <t>`, `tap <t>`, `type "text"`, `press <chord>`, `back` |
| Scroll & drag | `scroll <t> <dx> <dy>`, `drag <t> <x> <y>` |
| Time | `advance <sec>`, `run <sec>`, `idle` |
| Environment | `size <w> <h>`, `input pointer\|touch`, `safe-area <t> <r> <b> <l>`, `keyboard <h>` |
| Inspect | `outline [--interactive]`, `diff`, `text <t>`, `rect <t>`, `inspect <t>`, `work`, `explain <step>` |
| Capture | `shot <name> [target]`, `film <name> <frames> <sec>` |
| Assert | `expect text <t> "expected"`, `expect exists <t>`, `expect missing <t>`, `expect fit` |

To verify phone layouts and catch horizontal clipping:

```text
size 390 844
input touch
safe-area 47 0 34 0
keyboard 336
expect fit
```

## Rust integration tests (`TestUi`)

`#[rouge::test]` initializes the reactive runtime, and `rouge::widgets::testing::component_test()` configures a `TestUiBuilder` with the same bundled fonts as the script runner:

```rust
use rouge::core::testing::TestResult;
use rouge::prelude::*;
use rouge::widgets::testing::component_test;

fn counter() -> impl View {
    let count = signal(0i32);
    view! {
        <div size_full flex col gap=8.0 p=16.0>
            <text test_id="count">"Count: {count}"</text>
            <button label="+ 1" test_id="add" on_click={move || count.update(|c| *c += 1)}/>
        </div>
    }
}

fn check_counter() -> TestResult {
    let runtime = Runtime::new();
    let _entered = runtime.enter();
    let mut ui = component_test().size(320.0, 160.0).build(counter);
    ui.play("expect text count \"Count: 0\"")?;
    ui.click_on("add")?;
    ui.play("expect text count \"Count: 1\"")?;
    Ok(())
}

check_counter().expect("counter test passes");
```

In a test module, annotate the function with `#[rouge::test]` so you do not need to construct `Runtime::new()` manually:

```rust,no_run
use rouge::core::testing::TestResult;
use rouge::prelude::*;
use rouge::widgets::testing::component_test;

#[rouge::test]
fn clicking_adds_one() -> TestResult {
    let mut ui = component_test().size(320.0, 160.0).build(|| text("Ready").test_id("status"));
    ui.play("expect text status \"Ready\"")?;
    Ok(())
}
```

### Diagnose updates, pixels, and rendering cost

| Goal | `TestUi` method |
|---|---|
| Inspect screen structure | `ui.outline()` (filter with `.within(id)`, `.depth(n)`, `.interactive()`, `.visible()`). |
| See what changed | `before.diff(&ui.outline())` or `ui.play("diff")`. |
| Trace signal -> effect -> patch | `let (res, why) = ui.explain(\|ui\| ui.click_on("add"));` |
| Assert rendering work budgets | `let ((), work) = ui.measure(\|ui\| { ... })?; work.at_most(&[("layouts", 0), ("paints", 0)])?;` |
| Render & diff pixels | `ui.render()?`, `ui.render_of("panel")?`, `ui.shot("after")?`, `ui.film(12, 0.3)?`, `before.diff(&after, 2)`. |
| Replay & digest | `ui.record()` followed by `ui.transcript()`. |

See [Examples integration tests](../tests/examples_test.rs) and [Work budget tests](../../rouge-core/tests/testing/work_test.rs) for real assertions.

## Live app inspection (`rouge ui`)

On macOS and Linux, install `rouge-cli` and run a debug build with the `devtools` feature enabled:

```sh
cargo install rouge-cli
cargo add rouge --features devtools
cargo run
```

From a second terminal (or coding agent):

```sh
rouge ui ls
rouge ui do 'outline --interactive'
rouge ui do 'click time; expect text clock "7:30 AM"'
rouge ui history
rouge ui export > steps.txt
```

| Goal | Command |
|---|---|
| Let a human point at an element | `rouge ui pick` (click the control to print its outline) |
| Let a human demonstrate a bug | `rouge ui wait` (returns after user activity pauses) |
| Stream live turns | `rouge ui watch` |
| Inspect turns since sequence 41 | `rouge ui history --since 41` |
| Guard against unseen changes | `rouge ui do --at 45 'click save'` |
| Reproduce user-paced input | `rouge ui do --as-user 'scroll list 0 -40; run 0.03; scroll list 0 -40'` |
| Export a session into a script | `rouge ui export --since 38` |

Real pointer or keyboard input in the window interrupts an active `rouge ui do` step. Only enable `devtools` in trusted environments (`ROUGE_DEVTOOLS=0` disables it in debug builds; release builds require `ROUGE_DEVTOOLS=1`).

For interactive component previews, state matrices, and automated story checks, see [`rouge-stories`](../../rouge-stories/README.md).
