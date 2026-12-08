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
    Stories::new()
        .title("My app")
        .story("Buttons/Save", save)
        .play("click save\nexpect text save \"Save\"")
        .story("Buttons/Plain", |_| button("Plain"))
        .run()
}

fn save(controls: Controls) -> impl View {
    let label = controls.text("label", "Save");
    let disabled = controls.bool("disabled", false);
    button(label)
        .disabled(disabled)
        .test_id("save")
        .on_click(controls.action("click"))
}
```

Run it with `cargo run --example stories`. To try the workbench in this repository, run `mise run stories`.

| Part | Contents |
|---|---|
| Sidebar | The stories. Each `/` in a name nests the story one group deeper: `Inputs/Slider/States` is the story States in the group Slider in the group Inputs. The search field finds a story by a part of its name. The button beside the title hides the sidebar. |
| Toolbar | Beside the title, Playground and States when the story has states. Then the frame (Fit, Phone, Tablet or Desktop), the input (Pointer or Touch), the appearance (Light or Dark), the theme when there is more than one, and the interface size. In a narrow window these settings are behind the Display button. The button at the left shows the sidebar again, and the button at the right hides and shows the panel. |
| Stage | The story. The stage is a frame: it is the story's container and hosts its overlays, so a sheet in a Phone frame rises inside the phone. In a Phone frame with Touch input, `is_compact()` is true and `input()` is `Touch` inside the story, so the widgets adapt as they do on a phone. |
| Panel | The controls of the story, the events that the story reports, and the outline of the stage: one line for each element with its role, test id, text, bounds and state, as `ui.outline()` prints it. |

Drag the edge of the sidebar or the top of the panel to resize it, and double-click the edge to return it to its first size. When the stage and the sidebar do not fit side by side, the sidebar opens over the stage and closes when you choose a story. On a phone the stories are the first page, and Back returns to them.

The workbench saves the chosen story, the toolbar settings, whether states are shown, the size and visibility of the sidebar and the panel, and the control values, and restores them on the next run, in a browser too. In a browser the address also contains the story, so you can link to it.

The test ids of the workbench start with `wb-`, so they never meet the ids of a story: `wb-story-<id>` and `wb-group-<id>` in the sidebar, `wb-frame-phone`, `wb-input-touch`, `wb-appearance-dark`, `wb-view-states`, `wb-theme` and `wb-interface-size` in the toolbar, `wb-control-<name>` in the panel, `wb-outline` and `wb-stage`. Build with the `devtools` feature of `rouge` and `rouge ui` drives the workbench while it runs:

```sh
rouge ui do 'click wb-search; type "slider"; click wb-story-inputs-slider; click wb-view-states; outline wb-stage'
```

## Controls

A control is a value that the workbench owns. Ask for one by name and use it as you use any other signal.

| Method | Editor | Value |
|---|---|---|
| `controls.bool(name, default)` | A toggle | `Signal<bool>` |
| `controls.text(name, default)` | A text input | `Signal<String>` |
| `controls.number(name, default, min..=max)` | A slider | `Signal<f32>` |
| `controls.choice(name, options, default)` | Segments, or a menu for more than four options | `Memo<T>` |
| `controls.action(name)` | None. Each call adds a line to the Events tab. | `Callback` |

A story is built one time, like any Rouge view. Pass a control to a reactive property or read it in a closure, and a change updates only that property. For a property that is not reactive, read the control in `dynamic`, and a change builds that view again:

```rust,ignore
let variant = controls.choice("variant", [ButtonVariant::Primary, ButtonVariant::Ghost], ButtonVariant::Primary);
dynamic(move || button("Save").variant(variant.get()))
```

## States

`Stories::states([...])` after a story names the controls whose combinations are the story's States view: the story built once for each combination, side by side. A bool takes both values, a choice each option, and a number its least value, its default and its greatest. The last controls run across each row and the others label the rows. A story can have at most 48 combinations.

```rust,ignore
Stories::new()
    .story("Buttons/Button", button_story)
    .states(["variant", "size", "disabled"])
```

The toolbar switches a story between its playground and its states. `--shots` draws both, `--check` checks both, and `--states` opens a story's states alone.

`Stories::set(name, value)` starts each control of that name with a value, in place of its default and its saved value. A value is `true` or `false` for a bool, any text, a number in the range, or the name of an option (`secondary` or `Secondary`) for a choice.

## Without a window

The same program takes these arguments:

| Arguments | Result |
|---|---|
| `--list` | Prints the id, the name and the source (`file:line`) of each story. |
| `--list --json` | Prints the same as JSON, with the controls of each story (name, kind, default, options and range) and the controls of its states. |
| `--story <name>` | Opens only that story. The story fills the window. |
| `--shots <dir>` | Writes a PNG of each story into `<dir>`, one light and one dark, and one of its states when it has them. |
| `--check` | Builds each story and runs the checks below. |

These settings apply to the window and to each action:

| Setting | Effect | In code |
|---|---|---|
| `--frame <frame>` | `fit`, `phone`, `tablet`, `desktop` or `<width>x<height>` | `Stories::frame` |
| `--touch` | Touch input | `Stories::touch` |
| `--states` | Each story's states, not its playground | `Stories::show_states` |
| `--dark`, `--light` | One appearance | `Stories::dark` |
| `--theme <name>` | One of the themes | `Stories::in_theme` |
| `--interface-size <px>` | The size of the interface text; 16 is the base size | `Stories::interface_size` |
| `--scale <factor>` | The pixels of a shot for each point; 1 unless set. The window keeps the scale of its display | `Stories::scale` |
| `--set <control>=<value>` | The first value of a control; repeat it for each control | `Stories::set` |

`--story` also limits `--shots`, `--check` and `--list` to one story. A name can be the full name (`Buttons/Save`) or the id (`buttons-save`). A `--set` that no story uses, or a value that its control cannot take, is an error that names the controls and the values they take.

```sh
cargo run --example stories -- --shots /tmp/shots --story buttons-save --frame phone --touch --set variant=destructive
```

`ROUGE_SCRIPT` works as it does for an app. With `--story`, the script drives that story alone:

```sh
printf 'click save\noutline --interactive\n' | ROUGE_SCRIPT=- cargo run --example stories -- --story buttons-save
```

`Stories::listing` returns what `--list --json` prints.

## Check the stories in a test

`Stories::check` makes each story a test. Call it from one integration test:

```rust,ignore
#[test]
fn the_stories_pass_their_checks() -> Result<(), StoriesError> {
    stories().check()
}
```

For each story, the check reports these problems, all in one error:

- A signal is read while a view is built, so that view will not update.
- A control that you can click or focus has no role or no name for assistive technology.
- A step of the `play` script fails. The steps are those of `ROUGE_SCRIPT`.
- A control named in `states` is not a bool, a number or a choice, or the states make more than 48 combinations.
- On a phone (390 by 844, with touch) the window cuts off a text or a control at its left or right edge, outside a scroll view. Call `Stories::desktop_only` after a story that only makes sense on a desktop.

## Share one look

- `Stories::theme(name, light, dark)` adds a theme: the two palettes of your app, or a variant of them. The first theme is the one the workbench starts with; with more than one, the toolbar offers each.
- `Stories::wrap(|story| ...)` puts a view around each story. Use it to install the providers that your components expect, such as `UiStyle`.
- `Stories::fonts(...)` adds the fonts of your app to the bundled fonts.
- `Stories::group_order([...])` puts the groups with these names first, in this order. Call it after the stories are added.

## Limits

- The Outline tab does not show the work counters. Use `ROUGE_SCRIPT` with the `work` step.
- The interface size zooms the whole window, the workbench with the story.
- There is no hot reload. After a change, run the program again; it opens the same story with the same control values.
