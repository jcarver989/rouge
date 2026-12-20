# rouge-theme

Renderer-neutral colors, appearances, schemes, UI and Markdown palettes, and semantic control styles for [Rouge](https://docs.rs/rouge).

`rouge-theme` has no GPU or windowing dependencies and can be used standalone (for example in terminal UIs, web tools, or theme generators).

## Quick start

```rust
use rouge_theme::{Appearance, ButtonVariant, ControlState, InteractionState, Scheme};

let palette = Scheme::Nisene.palette(Appearance::Dark);
let primary = palette.control_style(
    ButtonVariant::Primary,
    ControlState::new(InteractionState::Rest),
);
assert!(primary.background.is_some());
```

## Core API

| Type | Role |
|---|---|
| `Rgba` | 8-bit sRGB color with `const` blending (`over`, `mix`), WCAG `contrast`, and `is_dark`. |
| `Appearance` / `AppearanceMode` | `Light` / `Dark`, plus `System` resolution via `AppearanceMode::resolve`. |
| `Scheme` | Built-in color schemes (`Nisene`, `Rio`) producing a `UiPalette` for light or dark appearance. |
| `UiPalette<T>` & `Role` | 26 semantic color roles (`canvas`, `surface`, `text`, `accent`, `destructive`, `glass`, etc.) with `.map(...)`, `.control_style(...)`, `.selection_style(...)`, and `.notice_style(...)`. |
| `MarkdownPalette` | Semantic colors for headings, links, blockquotes, inline code, and code blocks. |
| `ButtonVariant`, `ControlState`, `SelectionState`, `NoticeTone`, `ModalSize` | Shared state enums for styling interactive controls consistently. |
| `identity` / `identity_slot` | Deterministic 8-slot identity colors for avatars and collaborators. |

For theming inside a Rouge app, see the [Rouge Styling guide](https://docs.rs/rouge/latest/rouge/guide/styling/).
