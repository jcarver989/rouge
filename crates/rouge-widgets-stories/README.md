# rouge-widgets-stories

The stories of every widget in `rouge-widgets`, and of the foundations they share. This is the workbench for Rouge's design system. The crate is not published.

```sh
mise run stories                                        # open the workbench, with devtools
mise run stories -- --story inputs-slider --states       # one story's states fill the window
mise run stories -- --check                             # every check, without a window
mise run stories -- --list --json                       # every story, its source and its controls
mise run stories -- --shots /tmp/shots --story inputs-slider --frame phone --touch
```

`rouge-stories` documents the arguments, the controls and the checks.

## Layout

One file holds the stories of one category, under its name: the stories named `Inputs/...` are in `src/inputs.rs`. Each foundation topic has a file of its own, such as `src/palette.rs`. Each file has one entry point, which `src/lib.rs` lists once, in the order of the sidebar:

```rust,ignore
pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Inputs/Slider", slider_playground)
        .states(["value"])
}
```

In a file, the stories follow the order of the sidebar. The sample data of a story is above it and its helpers are below it. Sample data and images that more than one file uses are in `src/fixtures.rs`, and layout helpers in `src/support.rs`.

A test fails when a function that `rouge-widgets` exports, such as `slider` or `chip_row`, is used in no story. A function that needs no story of its own is listed with a reason in `tests/lib_test.rs`.

## One story for each widget

A widget has one story, named `Category/Widget`. The story is the widget's playground: a control for each property that a person would change, and `controls.action` for each callback.

`.states([...])` names the controls whose combinations make the widget's States view. The workbench builds the story once for each combination, side by side, and `--shots` and `--check` cover that view too. A bool takes both values, a choice each option, and a number its least value, its default and its greatest. Name only the controls that change how the widget looks, and keep the combinations to 48 or fewer. For content, use a choice such as `fixtures::Length` (short, long, empty) rather than a text control, so the States view shows it.

Behavior is tested in `rouge-widgets/tests`, not in stories, so a story has no `play` script.

The categories are, in this order:

| Category | Holds |
|---|---|
| Foundations | Color, type, spacing, radii, motion, icons, materials, effects, the grid, presentation. These are reference pages, and a topic can have more than one story. |
| Actions | Buttons, icon buttons, the FAB, action bars |
| Inputs | Toggles, checkboxes, radios, segments, text fields, pickers of values, sliders |
| Feedback | Alerts, badges, notifications, progress, skeletons, toasts, empty states |
| Overlays | Popovers, tooltips, menus, sheets, modals, pickers that float |
| Navigation | Tabs, breadcrumbs, column browsers, bars, stacks, pagers, menu bars |
| Layout | Split views, panels, scroll views, window chrome, separators |
| Collections | Tables, lists, trees, sortable lists, avatars, chips, attachments, cards |
| Content | Markdown, transcripts, the composer, the code editor, boards, web cards |

## Rules

- Give each control a role and a name (`access_label`).
- Read a control in a closure, or in `dynamic` for a property that is not reactive.
- Set a property that a control turns on with `.when(flag.get(), ...)`, and one that takes an optional value with `.when_some(value, ...)`.
- Round a number control that counts: `count.get().round() as usize`.
- A story fits a phone (390 by 844) unless it only makes sense on a desktop; mark that one with `desktop_only`.
- Use the tokens for spacing and sizes, and keep a story narrower than a phone instead of setting a large fixed width.
