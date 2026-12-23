---
name: rouge
description: Use when building, styling, debugging or testing Rust apps with the Rouge UI framework, including reactive views, widgets, GPU effects and live UI inspection.
---

# Rouge

## Install

```sh
cargo add rouge
```

Read only the guides relevant to the task. In an existing project with `Cargo.lock`, prefer the version-matched Markdown guides shipped inside your Cargo cache (`rouge-<ver>/docs/<guide>.md`) or replace `latest` in docs.rs URLs with the locked version. Raw GitHub links track `main`.

## Guides

| Task | Guide (`crates/rouge/docs/`) | docs.rs |
|---|---|---|
| Crate overview, feature flags & workspace crates | [Overview](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/overview.md) | [rouge](https://docs.rs/rouge/latest/rouge/) |
| Start an app, `App`, `WindowOptions`, 3 core rules | [Getting started](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/getting-started.md) | [guide::getting_started](https://docs.rs/rouge/latest/rouge/guide/getting_started/) |
| Signals, memos, effects, keyed lists, context & async | [Reactivity](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/reactivity.md) | [guide::reactivity](https://docs.rs/rouge/latest/rouge/guide/reactivity/) |
| Builders, `view!`, `#[component]`, `show`/`each`/`dynamic` | [Views](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/views.md) | [guide::views](https://docs.rs/rouge/latest/rouge/guide/views/) |
| Flexbox/grid, responsive/touch, scrolling & `virtual_list` | [Layout](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/layout.md) | [guide::layout](https://docs.rs/rouge/latest/rouge/guide/layout/) |
| `Styled`, Aptos `UiStyle`/materials, themes & fonts | [Styling](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/styling.md) | [guide::styling](https://docs.rs/rouge/latest/rouge/guide/styling/) |
| Widget catalog, adaptive phone UI & accessibility | [Widgets](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/widgets.md) | [guide::widgets](https://docs.rs/rouge/latest/rouge/guide/widgets/) |
| Events, focus, shortcuts, menus, routing & editing | [Input](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/input.md) | [guide::input](https://docs.rs/rouge/latest/rouge/guide/input/) |
| Springs, tweens, keyframes, `motion()` & FLIP | [Motion](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/motion.md) | [guide::motion](https://docs.rs/rouge/latest/rouge/guide/motion/) |
| Glass, blur, 2D `canvas`, WGSL shaders & GPU surfaces | [Graphics](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/graphics.md) | [guide::graphics](https://docs.rs/rouge/latest/rouge/guide/graphics/) |
| Persistence, updates, files, notifications, webviews, Markdown | [Capabilities](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/capabilities.md) | [guide::capabilities](https://docs.rs/rouge/latest/rouge/guide/capabilities/) |
| `ROUGE_SCRIPT`, `TestUi`, work budgets & `rouge ui` CLI | [Testing](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/testing.md) | [guide::testing](https://docs.rs/rouge/latest/rouge/guide/testing/) |
| Desktop, Web, iOS, Android, packaging & limits | [Platforms](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/docs/platforms.md) | [guide::platforms](https://docs.rs/rouge/latest/rouge/guide/platforms/) |

## API references

| Surface | Reference |
|---|---|
| Prelude & feature flags | [Prelude](https://docs.rs/rouge/latest/rouge/prelude/) · [Features](https://docs.rs/crate/rouge/latest/features) |
| Core views, layout, events & `TestUi` | [rouge-core](https://docs.rs/rouge-core/latest/rouge_core/) · [TestUi](https://docs.rs/rouge-core/latest/rouge_core/testing/struct.TestUi.html) |
| Signals, keyed lists & async | [rouge-reactive](https://docs.rs/rouge-reactive/latest/rouge_reactive/) |
| Widgets, design tokens & icons | [rouge-widgets](https://docs.rs/rouge-widgets/latest/rouge_widgets/) |
| Renderer, effects & GPU surfaces | [rouge-render](https://docs.rs/rouge-render/latest/rouge_render/) |
| Packaging, stories & updates | [rouge-framer](https://docs.rs/rouge-framer/latest/rouge_framer/) · [rouge-stories](https://docs.rs/rouge-stories/latest/rouge_stories/) · [rouge-update](https://docs.rs/rouge-update/latest/rouge_update/) |

## Working examples

| Pattern | Source |
|---|---|
| Counter, `memo`, `show` | [Counter](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/examples/shared/counter_view.rs) |
| Tabs, controls & async `action` | [Settings](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/examples/shared/settings_view.rs) |
| Keyed list, routes & `persist` | [TodoMVC view](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/examples/shared/todo/mod.rs) · [Model](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/examples/shared/todo/model.rs) |
| Virtual rows, springs & FLIP | [Motion](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/examples/shared/motion_view.rs) |
| WGSL shader & GPU surface | [Daybreak](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/examples/shared/daybreak/mod.rs) · [WGSL](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/examples/shared/daybreak/relief.wgsl) · [Surface](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/examples/surface.rs) |
| Code & collaborative editors | [Code editor](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/examples/code_editor.rs) · [Collab](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/examples/collab.rs) |
| App tests & work budgets | [App tests](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge/tests/examples_test.rs) · [Work tests](https://raw.githubusercontent.com/jcarver989/rouge/main/crates/rouge-core/tests/testing/work_test.rs) |
