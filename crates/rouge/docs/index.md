# Rouge Guide

Concise technical guides for building, styling, testing, and shipping Rouge applications. Every Rust snippet in these guides is verified by `cargo test --doc`.

## Fundamentals

- [Getting started](getting-started.md) — Install `rouge`, launch a window, learn the three core rules, and pick feature flags.
- [Reactivity](reactivity.md) — Signals, memos, effects, keyed lists, scopes, context, and async tasks.
- [Views and control flow](views.md) — Builder chains, `view!`, `#[component]`, reactive props, `show`, `switch`, `each`, `dynamic`, and `overlay`.
- [Layout and virtual lists](layout.md) — Flexbox, grid, responsive/touch contexts, scrolling, and `virtual_list`.

## Building UI

- [Styling and themes](styling.md) — `Styled` states, Aptos `UiStyle` / `Material` / `Elevation`, palettes, and fonts.
- [Widgets and adaptive UI](widgets.md) — Categorized widget catalog, automatic phone/desktop adaptation, and accessibility.
- [Input, focus and windowing](input.md) — Pointer/drag/key events, focus, shortcuts, window chrome, menus, routing, and editing.
- [Motion and animation](motion.md) — Compositor motion, springs, tweens, keyframes, and FLIP layout transitions.
- [Graphics, shaders and surfaces](graphics.md) — Built-in effects, `Glass`, 2D `canvas`, custom WGSL `ShaderEffect`, and zero-copy GPU `surface`.

## App services

- [App capabilities](capabilities.md) — Persistence, auto-updates, files, notifications, web views, Markdown, syntax, and collaborative editing.

## Testing and shipping

- [Testing and inspection](testing.md) — Headless `ROUGE_SCRIPT`, `TestUi`, work budgets, pixel checks, and the live `rouge ui` CLI.
- [Platforms and packaging](platforms.md) — Desktop, web, iOS, and Android setup, `rouge-framer` publishing, and current limits.
