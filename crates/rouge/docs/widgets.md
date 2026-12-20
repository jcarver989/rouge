# Widgets and adaptive UI

`rouge::widgets` (re-exported from [`rouge-widgets`](../../rouge-widgets/README.md)) provides a complete widget set built on the Aptos design system. The most common controls are included in `rouge::prelude::*`; import specialized widgets from `rouge::widgets::*`.

```rust,no_run
use rouge::prelude::*;
use rouge::widgets::{ControlSize, IconName, field};

fn profile_form() -> impl View {
    let name = signal(String::new());
    let notifications = signal(true);

    div()
        .flex()
        .col()
        .gap(16.0)
        .p(24.0)
        .child(field("Display name".into(), text_input(name).placeholder("Ada Lovelace")))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(text("Email notifications"))
                .child(toggle(notifications).access_label("Email notifications")),
        )
        .child(
            button("Save")
                .variant(ButtonVariant::Primary)
                .control_size(ControlSize::Medium)
                .icon(IconName::Check)
                .on_click(move || {
                    let _ = name.get_untracked();
                }),
        )
}
```

## Widget catalog

### Actions
- `button(label)` — `.variant(ButtonVariant::{Primary, Secondary, Destructive, Ghost})`, `.control_size(ControlSize)`, `.icon(IconName)`, `.loading(prop)`, `.disabled(prop)`, `.selected(prop)`, `.confirm(Hold)`, `.tooltip(...)`, `.ripple(bool)`, `.on_click(...)`.
- `icon_button(IconName, access_label)` — icon-only button with `.icon_size(f32)`, `.color(Ink)`, `.shortcut(chord)`.
- `fab(IconName, label)` — floating action button (`.on_click(...)`, `.action(RowAction)`).
- `action_bar()` + `row_action(label, on_select)` — contextual action strips with `.icon(...)`, `.destructive()`, `.icon_only()`.

### Inputs
- `text_input(Signal<String>)` — `.placeholder(...)`, `.multiline()`, `.min_rows(n)`, `.max_rows(n)`, `.submit_on_enter()`, `.input_hints(...)`, `.on_submit(...)`.
- `search_field(Signal<String>)` — search input with clear action and optional `.scopes(selected, labels)`.
- `number_field(Signal<f64>)` — `.label(...)`, `.range((min, max))`, `.step(f64)`, `.suffix(...)`.
- `inline_edit(Prop<String>)` — click-to-edit text (`.on_commit(...)`, `.on_cancel(...)`).
- `code_input(Signal<String>, len)` — OTP / verification code boxes (`.on_complete(...)`).
- `tag_input(KeyedList<String, String>)` — token/tag editor.
- `field(label, child)` — labeled form wrapper with `.hint(...)` and reactive `.error(Option<String>)`.
- `checkbox(Signal<bool> | Signal<CheckState>)`, `toggle(Signal<bool>)`, `radio(Signal<T>, value)`.
- `segmented_control()` + `segment(label)` — mutually exclusive option bars.
- `slider(Signal<f32>)` — `.range((min, max))`, `.step(f32)`, `.format(\|v\| ...)`.
- `select(Signal<T>, options)` — dropdown / sheet option selector.
- `date_picker(Signal<Date>)` and `wheel(Signal<usize>, labels)`.

### Feedback
- `alert(open, title)` — confirmation dialog with `.message(...)`, `.action(RowAction)`, `.cancel(...)`.
- `badge(label, NoticeTone)`, `count_badge(count)`, `unread_dot()`.
- `notification(message, NoticeTone, title)` and `empty_state(IconName, title, detail)`.
- `progress(fraction)`, `progress_ring(fraction, color)`, `spinner()`, `skeleton()`.
- `Toasts::install()` + `toast(msg).detail(...).tone(...).action(...).show()`.

### Overlays
- `modal(open, title, \|\| body)` — `.modal_size(ModalSize::{Compact, Medium, Wide})`, `.hint(...)`, `.height(...)`.
- `sheet(open, \|\| body)` — bottom sheet with `.detents([Detent::Content, Detent::Medium, Detent::Large])`.
- `popover(open, trigger, \|\| body)` — anchored floating panel (`.placement(Placement)`, `.material(Material)`).
- `tooltip(child, label)` or `.tooltip(label)` via the `Hint` trait; `hover_card(open, anchor_rect, \|\| body)`.
- `context_menu(child, items)` — right-click or `.dropdown()` menu.
- `search_picker(SearchPickerHandle)` — fuzzy command palette / picker (`.spotlight()`, `.scopes(...)`, `.preview(...)`) plus `picker_list` and `fuzzy_filter`.
- `emoji_picker(...)` and `keyboard_bar()` (mobile soft-keyboard accessory bar).

### Navigation and layout
- `tabs(selected)` — `.tab(label, content)`, `.icon_tab(icon, label, content)`, `.bar()`, `.badge(count)`.
- `nav_bar(title)` and `nav_stack().page("/items/:id", \|params\| ...)` — route-driven mobile/desktop navigation stacks.
- `split_view(\|\| primary)` with `.leading(pane(...))` and `.trailing(pane_for(...))` — adaptive multi-pane layout (`pane_place()`, `pane_nav(...)`).
- `resizable_panel(Side, width_signal)` + `panel_toggle(Side, open, name)`.
- `breadcrumb()`, `pager(page)` + `page_dots`, `column_browser(...)`, `menu_bar(menus)`, `window_chrome(title, child)`.
- `scroll_view(scrollable)`, `edge_fade(...)`, `disclosure(expanded)`, `section_header(title)`, `separator()`.

### Collections
- `list_group().title(...)` + `list_row()` — grouped settings/navigation lists (`.leading`, `.trailing`, `.detail`, `.chevron()`, `.selection(...)`, `.action(...)`).
- `data_table(virtual_items)` + `column(title, cell)` — virtualized sortable/selectable tables.
- `tree_row(label)` + `indent(depth)` — hierarchical tree items.
- `sortable(keyed_list, row)` / `sortable_by(...)` — drag-to-reorder lists.
- `avatar(name)` + `avatar_group(...)`, `chip(label)` + `chip_row()`, `file_chip`, `file_card`, `thumbnail`, `lightbox`, `link_preview`, `profile_card`.

### Content and feature-gated widgets
- Always available: `composer(ComposerDraft)` (rich Markdown composer with `Trigger` mentions/emoji completions), `kbd`, `key_hints`, `muted_text`.
- Feature `syntax`: `code_editor((editor, view))` with `document_highlights` and `syntax_theme`.
- Feature `markdown`: `markdown(document_or_stream)` and `transcript(messages, row)` (virtualized chat/streaming transcript).
- Feature `webview`: `web_card(page, name)` and `board(artboards, name)`.

## Adaptive phone and desktop behavior

You do not need a second view tree for phones. On a compact touch window (`is_compact()` and `input().is_touch()`):

- `popover`, `context_menu`, `select`, and `modal` present as bottom sheets.
- `tabs` with `.bar()` adapts into a floating tab bar; `split_view` panes collapse into drawers or stacked pages.
- Controls automatically adopt touch-friendly hit targets (`ControlSize::of(InputKind::Touch)`).

Test phone adaptation from desktop with `ROUGE_SCRIPT` (`size 390 844`, `input touch`, `safe-area 47 0 34 0`, `keyboard 336`, `expect fit`) or `mise run stories`.

## Accessibility and testing rules

- **Name every interactive control.** Icon buttons, toggles, sliders, and custom clickable divs need `.access_label("...")` so screen readers and `rouge-stories --check` can identify them.
- **Add stable `.test_id("...")`** to interactive elements you want to target in `TestUi`, `ROUGE_SCRIPT`, or `rouge ui`.
- **Preview and verify your own components** with [`rouge-stories`](../../rouge-stories/README.md) — its `Stories::check()` catches stale signal reads, missing accessibility labels, and phone overflow automatically.
