# Styling and themes

Rouge draws its own controls using the built-in **Aptos** design system. Start with semantic tokens and materials, then override only the parts your app needs. Open the [widget workbench](../../rouge-widgets-stories/README.md) with `mise run stories` to inspect themes, materials, and states interactively.

## Element styling and states

Every view that implements `Styled` accepts chained style methods and reactive state variants:

```rust,no_run
use rouge::prelude::*;

fn pill(active: Signal<bool>) -> impl View {
    div()
        .px(12.0)
        .py(6.0)
        .rounded(Corners::all(999.0))
        .bg(Ground::Surface)
        .border(1.0)
        .border_color(Ink::Border)
        .hover(|s| s.bg(Ground::SurfaceHover))
        .when(active, |s| s.bg(Ground::Accent).text_color(Ink::Text))
        .child(text("Active filter"))
}
```

Available state and context variants on `Styled` / `Div`: `.hover`, `.active`, `.focus`, `.focus_visible`, `.selected`, `.checked`, `.disabled`, `.group_hover(name, ...)`, `.compact`, `.touch`, `.pointer`, and `Div::when(reactive_bool, ...)`.

## Semantic tokens and palettes

Prefer semantic `Ground` and `Ink` tokens over raw hex colors so your UI follows light/dark appearance and theme switches automatically:

- **`Ground`** (backgrounds & fills): `Canvas`, `Surface`, `SurfaceHover`, `SurfaceSelected`, `Chrome`, `Elevated`, `Input`, `Sunken`, `Accent`, `AccentHover`, `AccentTint`, `Info`, `Positive`, `Warning`, `Destructive`, `Scrim`, `Glass`, `Deep`.
- **`Ink`** (text, icons, borders): `Text`, `Secondary`, `Muted`, `Border`, `BorderSubtle`, `Accent`, `Info`, `Positive`, `Warning`, `Destructive`, plus explicit `Color(Color)` and `Hue(Color)`. Semantic `Ink` values automatically adapt contrast against their enclosing `Ground`.

Each window starts with the green **Nisene** scheme and follows the system light or dark appearance:

- Switch schemes while keeping system appearance tracking: `rouge::core::scheme().set(rouge::core::Scheme::Rio)`.
- Override light/dark mode explicitly: `rouge::core::appearance_mode().set(AppearanceMode::Dark)` (`System`, `Light`, or `Dark`).
- Provide a fully custom palette: start from `Scheme::Nisene.palette(Appearance::Dark)`, modify fields, and call `Theme::provide(palette)` at mount (or `Theme::set(palette)` later). A custom palette stops following system appearance. `UiPalette::light()` and `UiPalette::dark()` construct Nisene palettes directly.

## Aptos design system (`UiStyle`, `Material`, `Elevation`)

Call `UiStyle::provide` inside the window's root view before building children to customize radii, materials, or font roles:

```rust,no_run
use rouge::prelude::*;

fn app() -> impl View {
    UiStyle {
        radii: Radii::SHARP,
        materials: Materials::Solid,
        ..UiStyle::default()
    }
    .provide();

    div()
        .size_full()
        .p(24.0)
        .material(Material::Shore)
        .child(
            div()
                .p(16.0)
                .rounded(Corners::all(12.0))
                .material(Material::Foam)
                .child(text("Opaque card with square defaults")),
        )
}
```

`UiStyle` is read at mount; the active palette and `MaterialExt::floating_panel` emphasis stay reactive.

| `Material` | Typical use |
|---|---|
| `Shore` | Page background |
| `Foam` | Cards and dialogs |
| `SeaGlass` | Menus, popovers, and toasts |
| `Mist` | Bars and controls |
| `Dew` | Clear refractive surfaces |
| `Deep` | Scrim behind a dialog |
| `Pigment` | Solid accent surface |
| `Bare` | No added background |

Additional design-system controls in `rouge::widgets`:

- **Elevation**: `ElevationExt::elevation(Elevation::Rest | Raised | Floating | Overlay)`.
- **Typography scale**: `UiStyles` methods (`.caption()`, `.small()`, `.label()`, `.body()`, `.body_strong()`, `.title()`, `.heading()`, `.display()`, `.code()`, `.reading()`) backed by `TypeScale` (`.provide()` to customize).
- **Spacing & radii tokens**: `rouge::widgets::tokens::{Space, Radius}` align layouts to the 4 px grid (`Space::X1` = 4 px through `Space::X24` = 96 px) and keep nested radii concentric.
- **Interface size**: `InterfaceSize::install(DEFAULT_INTERFACE_SIZE)` lets users scale the UI with standard zoom shortcuts via `InterfaceSize::bind`.
- **Reduced motion & ripples**: Call `rouge::widgets::tokens::MotionScale::None.provide()` to disable widget motion globally (menus, dialogs, sliding panes, ripples), or `.ripple(false)` on a single `button` / `icon_button` / `fab`.

## Glass and backdrop effects

Backdrop effects filter what is drawn behind an element:

```rust,no_run
use rouge::prelude::*;

fn frosted_panel() -> impl View {
    div()
        .p(16.0)
        .rounded(Corners::all(16.0))
        .backdrop(Glass::new().blur(24.0).refraction(0.4))
        .child(text("Frosted glass"))
}
```

See [Graphics, shaders and surfaces](graphics.md) for `Blur`, `BackdropBlur`, `ColorMatrix`, `Mask`, `BlendMode`, and custom WGSL shaders.

## Fonts and emoji

`App::new()` bundles **Lato** for UI text (`system-ui`), **Inter** for fallback symbols, **Inter Display** for display text, and **Lilex** for code. Register additional fonts with `App::fonts`:

```rust,no_run
use rouge::prelude::*;

fn configure(brand_bytes: &'static [u8], arabic_bytes: &'static [u8]) -> App {
    App::new().fonts([
        Font::new(brand_bytes).system_ui(),
        Font::new(arabic_bytes).fallback_for([Script::new(*b"Arab")]),
    ])
}
```

- `fallback_for` supplies glyphs for a script when the primary family lacks them.
- `Font::new(bytes).emoji()` supplies emoji for every family, including spans and code.
- Registered fonts always take precedence over system fonts.
- On macOS, Linux, iOS, and Android, text falls back to system fonts for native emoji. In the browser, Rouge cannot read system fonts directly. When the bundled fonts lack a standalone Unicode symbol, Rouge uses the browser's canvas to measure and draw it if available. This does not replace fonts for scripts that need contextual shaping. Enable the `emoji-font` feature on `rouge` to bundle Twemoji (~2 MB), which web builds register automatically. To draw identical emoji on every platform, register `rouge::widgets::emoji_font()` and disable system fallback with `.system_fonts(false)`.
- `ROUGE_SCRIPT`, `component_test()`, and `rouge-stories` ignore system fonts so screenshots match across machines; without `emoji-font`, they draw no emoji.
