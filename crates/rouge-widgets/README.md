# rouge-widgets

The Aptos design system and widget set for [Rouge](https://docs.rs/rouge): bundled fonts, 105 Lucide icons, 4 px spacing and concentric radii tokens, materials, elevation, and adaptive desktop/phone controls.

Most apps depend on [`rouge`](https://docs.rs/rouge) and access widgets via `rouge::prelude::*` and `rouge::widgets::*`.

## Design system foundations

| Module / Type | Role |
|---|---|
| `UiStyle` | Window-level configuration for `Fonts`, `Radii` (`DEFAULT`, `SHARP`), and `Materials` (`Water`, `Solid`). Call `.provide()` in the root view. |
| `Material` / `MaterialExt` | Surface roles (`Shore`, `Foam`, `SeaGlass`, `Mist`, `Dew`, `Deep`, `Pigment`, `Bare`) and `.floating_panel(...)`. |
| `Elevation` / `ElevationExt` | Shadow tiers (`Rest`, `Raised`, `Floating`, `Overlay`). |
| `tokens` | `Space` (4 px grid), `Radius` / `Radii`, `Pace` motion timings, `Hold`, `tension()`, and `MotionScale` (`Full` / `None`). |
| `typography` | `TypeScale` and `UiStyles` (`.caption()`, `.label()`, `.body()`, `.title()`, `.heading()`, `.display()`, `.code()`, `.reading()`). |
| `Icon` / `IconName` | Vector icons rendered through `rouge-core`. |
| `InterfaceSize` | User-adjustable interface scaling with keyboard shortcuts. |
| `testing::component_test()` | Pre-configured `TestUiBuilder` using deterministic bundled fonts (non-WASM). |

## Widget groups

- **Actions:** `button`, `icon_button`, `fab`, `action_bar`, `row_action`.
- **Inputs:** `text_input`, `search_field`, `number_field`, `inline_edit`, `code_input`, `tag_input`, `field`, `checkbox`, `toggle`, `radio`, `segmented_control`, `slider`, `select`, `date_picker`, `wheel`.
- **Feedback:** `alert`, `badge`, `count_badge`, `unread_dot`, `notification`, `empty_state`, `progress`, `progress_ring`, `spinner`, `skeleton`, `toast` / `Toasts`.
- **Overlays:** `modal`, `sheet`, `popover`, `tooltip` / `Hint`, `hover_card`, `context_menu`, `search_picker`, `picker_list`, `emoji_picker`, `keyboard_bar`.
- **Navigation & layout:** `tabs`, `nav_bar`, `nav_stack`, `split_view`, `resizable_panel`, `breadcrumb`, `pager`, `column_browser`, `menu_bar`, `window_chrome`, `scroll_view`, `disclosure`, `section_header`, `separator`.
- **Collections & content:** `list_group`, `list_row`, `data_table`, `tree_row`, `sortable`, `avatar`, `chip`, `file_card`, `lightbox`, `composer`, `kbd`.

## Feature flags

| Feature | Default | Enables |
|---|---|---|
| `all-languages` | Yes | All Tree-sitter grammars when `syntax` or `markdown` is enabled. |
| `syntax` | No | `code_editor`, `document_highlights`, `syntax_theme`, and syntax highlighting inside `composer`. |
| `markdown` | No | `markdown`, `MarkdownRows`, and `transcript` (implies `syntax`). |
| `webview` | No | `web_card`, `board`, `PageChrome`, and `Chromed`. |
| `emoji-font` | No | `emoji_font()` bundling Twemoji. |

See the [Rouge Widgets guide](https://docs.rs/rouge/latest/rouge/guide/widgets/) and [Styling guide](https://docs.rs/rouge/latest/rouge/guide/styling/) for examples and adaptive phone behavior.
