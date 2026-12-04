# rouge-stories

`rouge-stories` is a component workbench for Rouge apps. You write a story for each state of a component that you want to see. Then you browse the stories in a window, change their inputs with controls, and take pictures of them and check them without a window.

## Quick start

Add the crate as a development dependency:

```toml
[dev-dependencies]
rouge-stories = "0.1"
```

Put the stories in an example, such as `examples/stories.rs`:

```rust,no_run
use rouge::prelude::*;
use rouge_stories::{Controls, Stories, StoriesError};

fn main() -> Result<(), StoriesError> {
    stories().run()
}

fn stories() -> Stories {
    Stories::new()
        .title("My app")
        .story("Buttons/Save", save)
        .play("click save\nexpect text save \"Save\"")
        .story("Buttons/Plain", |_| button("Plain"))
}

fn save(controls: &mut Controls) -> impl View + use<> {
    let label = controls.text("label", "Save");
    let disabled = controls.bool("disabled", false);
    button(label)
        .disabled(disabled)
        .test_id("save")
        .on_click(controls.action("click"))
}
```

Then run it:

```sh
cargo run --example stories
```

The window has four parts:

| Part | Contents |
|---|---|
| Sidebar | The stories. A `/` in a name puts the story in a group. The search field finds a story by a part of its name. |
| Toolbar | The frame (Fit, Phone, Tablet or Desktop), the input (Pointer or Touch) and the appearance (Light or Dark). |
| Stage | The story. In a Phone frame with Touch input, `presentation()` in the story reports a compact touch window, so the widgets adapt as they do on a phone. |
| Panel | The controls of the story, and the events that the story reports. |

The workbench saves the chosen story, the toolbar settings and the control values, and restores them on the next run. In a browser the address contains the story, so you can link to it.

To try the workbench in this repository, run `mise run stories`.

## Controls

A control is a signal that the workbench owns. Ask for one by name and use it as you use any other signal.

| Method | Editor | Value |
|---|---|---|
| `controls.bool(name, default)` | A toggle | `Signal<bool>` |
| `controls.text(name, default)` | A text input | `Signal<String>` |
| `controls.number(name, default, min..=max)` | A slider | `Signal<f32>` |
| `controls.choice(name, options, default)` | Segments, or a menu for more than four options | `Signal<T>` |
| `controls.action(name)` | None. Each call adds a line to the Events tab. | `Callback` |

A story is built one time, like any Rouge view. Thus the two rules for signals apply to controls:

- Pass the control to a reactive property, or read it in a closure. A change then updates only that property, and the story keeps its state.
- For a property that is not reactive, read the control in `dynamic`. A change then builds that view again.

```rust,ignore
let variant = controls.choice("variant", [ButtonVariant::Primary, ButtonVariant::Ghost], ButtonVariant::Primary);
dynamic(move || button("Save").variant(variant.get()))
```

If a story reads a signal while it is built and outside `dynamic`, Rouge reports a stale read, as it does in an app.

## Without a window

The same program takes these arguments:

| Arguments | Result |
|---|---|
| `--list` | Prints the id and the name of each story. |
| `--story <name>` | Opens only that story. The story fills the window, so overlays such as sheets and menus appear as they do in an app. |
| `--shots <dir>` | Writes a PNG of each story into `<dir>`, one light and one dark. |
| `--check` | Builds each story and runs the checks below. |
| `--frame <fit\|phone\|tablet\|desktop\|WxH>` | Sets the size of the story. |
| `--touch` | Uses touch input. |
| `--dark`, `--light` | Uses one appearance only. |

`--story` also limits `--shots` and `--check` to one story. A name can be the full name (`Buttons/Save`) or the id (`buttons-save`).

`ROUGE_SCRIPT` works as it does for an app. With `--story`, the script drives that story alone:

```sh
printf 'click save\noutline --interactive\n' | ROUGE_SCRIPT=- cargo run --example stories -- --story buttons-save
```

## Check the stories in a test

`Stories::check` makes each story a test. Call it from one integration test:

```rust,ignore
#[test]
fn the_stories_pass_their_checks() -> Result<(), StoriesError> {
    stories().goldens("tests/goldens").check()
}
```

For each story, the check reports these problems, all in one error:

- A signal is read while a view is built, so that view will not update.
- A control that you can click or focus has no role or no name for assistive technology.
- A step of the `play` script fails. The steps are those of `ROUGE_SCRIPT`.
- With `goldens`, the picture differs from the PNG that the first check kept. The check writes the new picture as `<id>.actual.png` next to it. To accept new pictures, run the check with `ROUGE_STORIES_BLESS=1`.

Pictures differ between GPUs, so keep the golden pictures of one machine type only, for example those of your CI.

## Share one look

- `Stories::palettes(light, dark)` sets the two palettes of your app.
- `Stories::wrap(|story| ...)` puts a view around each story. Use it to install the providers that your components expect, such as `UiStyle`.
- `Stories::fonts(...)` adds the fonts of your app to the bundled fonts.

## Limits

- An overlay attaches to the window, not to the frame. In a Phone frame, a sheet covers the workbench window. Use `--story` with `--frame phone` to see the overlay at the size of a phone.
- The stage does not show the element outline or the work counters. Use `ROUGE_SCRIPT` with the `outline` and `work` steps.
- There is no hot reload. After a change, run the program again; it opens the same story with the same control values.
