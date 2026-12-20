# Motion and animation

Rouge runs springs, tweens, decay, and keyframes in the compositor using closed-form time sampling. Animating transforms (`translate_x`, `translate_y`, `scale`, `rotate`), `opacity`, or compositor effects updates layers at the display refresh rate (120 Hz target) with **zero layout and zero paint** per frame.

## Declarative transitions, keyframes, and presence

```rust,no_run
use rouge::prelude::*;

fn animated_toggle(on: Signal<bool>) -> impl View {
    let knob = div()
        .size(24.0)
        .m(2.0)
        .rounded(Corners::all(12.0))
        .bg(Color::WHITE)
        .translate_x(on.pick(28.0, 0.0))
        .transition(Spring::bouncy());

    div()
        .w(56.0)
        .h(28.0)
        .rounded(Corners::all(14.0))
        .bg(on.pick(Ground::Accent, Ground::Sunken))
        .on_click(move |_| on.toggle())
        .child(knob)
}
```

| Pattern | API |
|---|---|
| Property transitions | `.transition(Spring::snappy())` or `.transition(Tween::ms(200.0).ease(Ease::Out))` on `Div`. Smoothly animates pose, background, corners, and effect uniform changes. |
| Enter & exit animations | `.enter(Pose::new().opacity(0.0).scale(0.95), Spring::snappy())` and `.exit(Pose::new().opacity(0.0).translate_x(32.0), Tween::ms(180.0))` on `show`, `switch`, and `each`. |
| FLIP layout transitions | `.layout_transition(Spring::snappy())` or `LayoutTransition::new(Spring::smooth()).size()` on `Div` to smoothly glide items when siblings insert, remove, or reorder. |
| Continuous keyframes | `Keyframes::new().at(0.0, \|p\| p.rotate(0.0)).at(1.0, \|p\| p.rotate(360.0)).duration(1.2).ease(Ease::Linear).repeat()` attached via `.animate(keyframes)`. |

## Timing curves

| Type | Presets & constructors |
|---|---|
| `Spring` | `Spring::snappy()` (`400, 40`), `Spring::smooth()` (`170, 26`), `Spring::bouncy()` (`300, 14`), `Spring::new(stiffness, damping)`. |
| `Tween` | `Tween::ms(200.0)`, `Tween::new(0.25)`, `.ease(Ease::Linear \| In \| Out \| InOut \| Ease::cubic_bezier(x1, y1, x2, y2))`. |
| `Decay` | `Decay::new().rate(5.0).rest(0.5)` for momentum/fling gestures. |

## Imperative `Motion` values (gestures & physics)

For drag-and-fling or scroll-driven physics, create a `motion(initial)` value and pass it directly to `.translate_x(m)`, `.translate_y(m)`, `.scale(m)`, `.rotate(m)`, `.opacity(m)`, `.effect_at(fx, m)`, or `.backdrop_at(fx, m)`:

```rust,no_run
use rouge::prelude::*;

fn draggable_chip() -> impl View {
    let x = motion(0.0);
    let origin = signal(0.0f32);

    div()
        .px(16.0)
        .py(10.0)
        .rounded(Corners::all(16.0))
        .bg(Ground::Elevated)
        .translate_x(x)
        .on_drag(move |drag| match drag.phase {
            DragPhase::Start => origin.set(x.get()),
            DragPhase::Move => x.set(origin.get_untracked() + drag.translation.x),
            DragPhase::End => {
                x.decay(drag.velocity.x, Decay::new().rate(5.0));
            }
            DragPhase::Cancel => {
                x.animate_to(0.0, Spring::snappy());
            }
        })
        .child(text("Drag and fling"))
}
```

`Motion` methods: `.get()`, `.set(v)`, `.animate_to(target, timing)`, `.fling_to(target, velocity, timing)`, `.decay(velocity, Decay)`, `.stop()`, and `.map([in_lo, in_hi], [out_lo, out_hi])` (returns a `MappedMotion` that drives another property in lockstep without Rust callbacks). Each animation method returns an `Animation` future resolving to `true` on completion or `false` if interrupted.

## Reduced motion

- Disable Aptos widget motion globally (menus, dialogs, sliding panes, ripples): `rouge::widgets::tokens::MotionScale::None.provide()`.
- Disable the press ripple on one control: `.ripple(false)` on `button`, `icon_button`, or `fab`.

## Rules and common mistakes

- **Animate transforms and opacity, not width/margin/padding,** for 120 Hz zero-layout motion.
- **Verify zero-layout motion in tests** using `ui.measure(...)` and `work.at_most(&[("layouts", 0), ("paints", 0)])` — see [Testing and inspection](testing.md#diagnose-updates-pixels-and-rendering-cost).

See [Motion example](../examples/shared/motion_view.rs) and [Effects example](../examples/shared/effects_view.rs) for runnable demos.
