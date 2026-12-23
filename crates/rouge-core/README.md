# rouge-core

The core UI runtime for [Rouge](https://docs.rs/rouge): element tree, Taffy layout, reactive views, styling, text shaping, input/focus/keymaps, compositor motion, virtual lists, and headless `TestUi`.

Most apps depend on [`rouge`](https://docs.rs/rouge) and access this crate via `rouge::prelude::*` or `rouge::core`.

## Quick start (headless `TestUi`)

```rust
use rouge_core::testing::{TestResult, TestUi};
use rouge_core::{Styled, View, div, text};
use rouge_reactive::signal;

fn check_label() -> TestResult {
    let runtime = rouge_reactive::Runtime::new();
    let _entered = runtime.enter();

    let count = signal(0);
    let mut ui = TestUi::new(move || {
        div()
            .size_full()
            .on_click(move |_| count.update(|c| *c += 1))
            .test_id("box")
            .child(text(move || format!("Count: {}", count.get())).test_id("label"))
    });
    ui.play("expect text label \"Count: 0\"")?;
    ui.click_on("box")?;
    ui.play("expect text label \"Count: 1\"")?;
    Ok(())
}

check_label().expect("headless test passes");
```

## Subsystems

| Area | Key APIs |
|---|---|
| Views & control flow | `View`, `AnyView`, `div`, `text`, `rich_text`, `image`, `icon`, `canvas`, `show`, `switch`, `each`, `dynamic`, `overlay`, `summon`, `IntoProp`, `Apply`. |
| Layout & responsive | `Styled` (Taffy flex/grid/sizing/spacing), `Length` (`px`, `pct`, `auto`), `anchor()`, `window_size`, `container_size`, `is_compact`, `input`, `safe_area`, `keyboard_inset`, `zoom`. |
| Scrolling & virtual lists | `scroll`, `ScrollHandle`, `ScrollExtent`, `Div::linked`, `virtual_list`, `virtual_items`, `VirtualSource`, `VirtualListHandle`, `RowHeight`. |
| Input, focus & shortcuts | `PointerEvent`, `KeyEvent`, `DragEvent`, `FocusHandle`, `FocusPolicy`, `Div::bind_key`, `Div::on_action`, `use_binding`, `Chord`, `on_back`, `WindowHandle`, `Menu`, `Clipboard`, `route`, `haptic`, `locale`. |
| Text & editing | `Text`, `TextStyle`, `SpanStyle`, `Font`, `editable`, `editable_document`, `editor` (`rouge-editor`). |
| Motion & animation | `motion()`, `Spring`, `Tween`, `Ease`, `Decay`, `Pose`, `Keyframes`, `LayoutTransition`, `RectFence`, `SpanFence`. |
| Graphics & surfaces | `surface()`, `Painter`, `Path`, plus re-exported effects (`Blur`, `Glass`, `Mask`, `BlendMode`, `ShaderEffect`) from `rouge-render`. |
| Testing & inspection | `testing::TestUi`, `testing::TestUiBuilder`, `Outline`, `Explanation`, `inspect`, `access`, `#[test]`. |

For full guides, see the [Rouge Guide](https://docs.rs/rouge/latest/rouge/guide/).
