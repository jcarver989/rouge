# Rouge Compositor, Renderer & Widget Architecture Refactor Plan

## Purpose & Goals

This plan refactors Rouge from its current transitional demand-driven compositing branch into its long-term, first-principles architecture while cutting **~1,800–2,500 net lines of code** across `rouge-core`, `rouge-render`, `rouge-widgets`, and `rouge` without sacrificing functionality or platform support (macOS, Linux, Windows, iOS, Android, WebGPU, WebGL2).

### Core Architectural Outcomes
1. **Property-Tree Compositing & Single-Tier Display Retention:** Replace the four overlapping retention/caching mechanisms (`Pieces` in `tree/paint.rs`, `DrawLists` removal logs in `rouge-render/src/scene.rs`, window-space `Retained` slices in `compositor/retain.rs`, and CPU-flattened `Command` summaries) with flat compositor property trees (`TransformTree`, `ClipTree`, `EffectTree`, `ScrollTree`) and local-space `DisplayChunk`s indexed into GPU uniform records. Scrolling or animating a container with thousands of promoted child layers becomes $O(1)$ in command emission instead of busting descendant caches.
2. **Ephemeral Layer Promotion & Native Compositor Interaction Styles:** Separate persistent repaint/surface boundaries from ephemeral transform/opacity promotion, and add compositor properties (`Scale`, `Opacity`, `Translate`) directly to `StyleDelta` (`:hover`, `:active`, `:disabled`, `:focused`, `:selected`). Idle buttons drop from **2 permanent compositor layers + ~8 reactive nodes** to **0 layers + 0 signals**.
3. **Public 2D Fences & Closed-Form Curve Crossings:** Promote `Fence` from a private, vertical-only, 2,400-sample loop into a public, 2D analytical threshold primitive on `ScrollHandle` and `Anchor`, fixing accidental 120 Hz UI-thread wakeups during flings in `ScrollView` (pull-to-refresh), `Transcript` (`at_top`), `VirtualListHandle::top`, and diff sticky headers.
4. **Unified UI-Thread Overlay Solver + Safe-Scroll Wake Fences:** Remove split-brain `Link::Place`, `Placement`, and `occlusions: Vec<Rect>` from `LayerModel`. Solve collision/flip and `max_w`/`max_h` atomically on the UI thread while handing the compositor a pure geometric offset link + a 2D safe-scroll `RectFence` (modeled on Chromium's `AnchorPositionScrollData`), fixing stale `max_h` on scroll-induced flips and deleting `popover.rs`'s `.invisible()` relayout hack.
5. **Single Virtual Data Abstraction & Lean `VirtualList`:** Delete `TableRows<T>` / `IndexedRows<T>` in `data_table.rs` in favor of `VirtualSource` + `Selector`, collapse `Heights`'s dual Fenwick representations into one paged Fenwick tree, and replace `VirtualList`'s 4-effect `Signal<FxHashMap<K, Anchor>>` measurement choreography with direct post-layout size reporting from `Tree`.
6. **Lazy Backdrop Copies & Streamlined Partial Present:** Stop allocating `BackdropTarget::clean` and running `BlurKind::Copy` passes when backdrops are cached or when `Attachment::Scene` is drawn unclipped.
7. **Sequence-Numbered Frame Synchronization:** Replace the 11 overlapping resize/token/handoff booleans and enums across `Driver` and `CompositorActor::Window` with a single monotonic `(commit_seq, presented_seq, target_size)` protocol.

---

## Mandatory Workspace Rules (Read Before Writing Any Code)

Every phase **must** strictly follow `AGENTS.md`:
1. **Imports:** Import types at the top of the file (`use foo::Bar;`) and write `Bar` rather than qualified paths in bodies.
2. **Generics:** Name generic type parameters `T`, `U`, `V`, ... always starting with `T`.
3. **Errors:** Use `thiserror` for error types.
4. **Concurrency:** Never introduce `Mutex`, `Arc<Mutex>`, `RwLock`, or `Semaphore`. Keep task/thread ownership isolated and communicate via channels / actor messages.
5. **Cohesive API ("One Way to Do Something"):** Breaking public APIs is explicitly allowed and encouraged when unifying duplicate abstractions (e.g., deleting `TableRows` in favor of `VirtualSource`, unifying overlay builders, unifying handles). Do not leave deprecated shims behind.
6. **No Comments:** **Never add comments (`//` or `///`) in Rust files** unless explicitly instructed by the user. When refactoring files, do not add new doc comments or inline explanatory comments.
7. **Testing Rules:**
   - Test **only public APIs**; never add private `#[cfg(test)] mod tests` unit tests inside `src/`.
   - Place integration tests in each crate's `tests/` directory mirroring `src/` paths (e.g., `src/foo/bar.rs` -> `tests/foo/bar_test.rs`).
   - Return `Result<(), ...>` from tests and use `?`—**never use `.unwrap()` or `.expect()` in tests**.
   - Extend existing test builders (`TestUi`, scenario builders) rather than inventing one-off helpers; place any file-local test helpers at the **bottom** of the test file, below all `#[test]` functions.
8. **Verification Gate:** Before completing *any* phase, run:
   - `mise run verify` (`fmt-check`, `lint`, `test`, `doc-check`, `framer-check`)
   - `mise run platform:web:lint` (ensures `wasm32-unknown-unknown` stays warning-free)
   - `mise run stories -- --check` (when widget/render changes are touched)
   - `mise run perf:bench` on the phase's target scenarios compared against baseline JSON (`mise run perf:compare baseline.json after.json`).

---

## Baseline Capture (Step 0)

Before making any code edits:
1. Capture a baseline benchmark report so every phase is measured against the current branch state:
   ```sh
   mise run perf:bench -- --output /tmp/rouge-refactor-baseline.json
   ```
2. Confirm `mise run verify` passes cleanly on the starting tree.

---

## Target Architecture Overview

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ UI Thread (`rouge-reactive` + `rouge-core::Tree` + `rouge-widgets`)          │
│                                                                              │
│  Handles (`HandleCore` + `Demand<T>`)                                        │
│   ├─ Anchor / ScrollHandle / Motion / FocusHandle (1 Stored node each)       │
│   └─ 2D `RectFence` / `SpanFence` (analytical crossings, 0 wakeups inside)   │
│                                                                              │
│  Style & Layout (`Tree`)                                                     │
│   ├─ `Declaration` includes `Scale`, `Opacity`, `Translate` for interactions │
│   ├─ Overlay solver computes `(side, offset, max_size, safe_scroll_fence)`   │
│   ├─ Direct post-layout row-height sink feeds `VirtualList` paged Fenwick    │
│   └─ Ephemeral promotion: identity elements emit into parent `DisplayChunk`; │
│      active curves/effects/links attach `TransformId` / `ClipId` / `EffectId`│
└───────────────────────────────┬──────────────────────────────────────────────┘
                                │ `Commit { seq, target_size, PropertyDelta, ChunkDelta }`
                                ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│ Compositor (`CompositorActor` + `LayerModel` Property Trees)                 │
│                                                                              │
│  Flat Arenas: `TransformTree` | `ClipTree` | `EffectTree` | `ScrollTree`     │
│   ├─ Sparse `BTreeMap<TrackKey, Track>` (`Spring`, `Tween`, `Bounce`)        │
│   ├─ Pure geometric `Link`s (`Sticky`, `Linear`, `Fixed`, `Offset`)          │
│   ├─ Closed-form `RectFence::crossing` wakes UI only on threshold exit       │
│   └─ Retained `Vec<DisplayChunk>` (never invalidated by ancestor scroll!)    │
└───────────────────────────────┬──────────────────────────────────────────────┘
                                │ `Scene { nodes: &[GpuNode], chunks: &[ChunkCmd], lists }`
                                ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│ GPU Renderer (`rouge-render::Renderer`)                                      │
│                                                                              │
│   ├─ `Instances` slot cache keyed by `(list_id, revision)` + `Stamp` expiry  │
│   ├─ `GpuNode` UBO/storage table (chunked <= 16 KiB for WebGL2)              │
│   ├─ Lazy `BackdropTarget::clean` (allocated only on sub-rect partial clip)  │
│   └─ Single-pass instanced `primitive.wgsl` + cached `GroupTarget`s          │
└──────────────────────────────────────────────────────────────────────────────┘
```

---

## Phase 1: Consolidate Reactive Handles & Generalize Analytical 2D Fences

### Problem
1. `Anchor` (`crates/rouge-core/src/anchor.rs`), `Motion` (`crates/rouge-core/src/motion.rs`), `ScrollHandle` (`crates/rouge-core/src/scroll.rs`), and `FocusHandle` (`crates/rouge-core/src/focus.rs`) duplicate `Stored` + `Bound` + `Optimistic` + `Demand` lifecycle glue, while `ScrollHandle::extent` eagerly allocates a `Signal<ScrollExtent>` even when unread and `FocusHandle` eagerly allocates both `Signal<bool>` and `Stored<Queue>`.
2. `Fence` (`crates/rouge-core/src/compositor/model.rs`) is `pub(crate)`, 1D (`y`-only), and steps spring curves up to `FENCE_SAMPLES = 2400` times at 240 Hz in `Fence::crossing`.
3. Because fences are private to `VirtualList`, `ScrollView` (`crates/rouge-widgets/src/scroll_view.rs`), `Transcript` (`crates/rouge-widgets/src/transcript.rs`), `VirtualListHandle::top` (`crates/rouge-core/src/scroll.rs`), and the diff example (`crates/rouge/examples/shared/diff/mod.rs`) read `scroll.offset().y` inside memos/effects, forcing 120 Hz UI-thread wakeups on every fling frame.

### Design & File-by-File Changes

1. **Unify Handle Storage (`crates/rouge-core/src/handle.rs`, `anchor.rs`, `motion.rs`, `scroll.rs`, `focus.rs`):**
   - Introduce a shared internal `HandleCore<T>` (or helper methods on `Bound` + `Demand<T>`) encapsulating `Stored<T>` lookup, `UiContext` attachment, and alive-checked demand reads.
   - In `ScrollHandle` (`crates/rouge-core/src/scroll.rs`):
     - Move `extent` inside `ScrollShared` as `extent: Demand<ScrollExtent>`.
     - Change `ScrollHandle::extent(&self) -> ScrollExtent` (breaking API cleanup: direct pull-on-read value just like `Anchor::size()`, `Anchor::bounds()`, and `ScrollHandle::offset()`, so `ScrollHandle` is a single `Stored<ScrollShared>` copy handle allocating 1 arena slot instead of 2). Update callers (`scroll_view.rs`, `transcript.rs`, `code_editor.rs`, tests) from `handle.extent().get()` to `handle.extent()`.
   - In `FocusHandle` (`crates/rouge-core/src/focus.rs`):
     - Replace `{ focused: Signal<bool>, queue: Stored<Queue> }` with a single `Stored<FocusShared>` containing `bound: Bound` and `focused: Demand<bool>`. `is_focused(&self) -> bool` reads via `Demand<bool>`, allocating a `Signal<bool>` only if observed in an effect/memo.

2. **Analytical 2D `RectFence` & `SpanFence` (`crates/rouge-core/src/animation.rs`, `crates/rouge-core/src/compositor/model.rs`):**
   - Replace `pub(crate) struct Fence { lo: f32, hi: f32 }` with public types in `rouge_core`:
     - `SpanFence { pub lo: f32, pub hi: f32 }` (`OPEN`, `above(threshold)`, `below(threshold)`, `between(lo, hi)`, `contains`, `intersect`, `around`).
     - `RectFence { pub x: SpanFence, pub y: SpanFence }` (`OPEN`, `contains(Point)`, `intersect`, `around(Point)`).
   - Replace the `0..FENCE_SAMPLES` loop in `Fence::crossing` (`crates/rouge-core/src/compositor/model.rs`) with an exact analytical/bounded solver on `Animated` in `crates/rouge-core/src/animation.rs`:
     - **Tween / Linear / CubicBezier:** Monotonic between `[start, end]` (for standard easing curves without overshoot, check endpoints first and bisect in 12 iterations if `SpanFence` boundary lies between `start_val` and `end_val`; for overshooting beziers, split at analytical derivative roots $B'(t) = 0$, a quadratic equation).
     - **Glide / Decay (`Bounce` glide phase):** Keep existing exact logarithmic `curve.crossing(limit)`.
     - **Spring (`Spring` / `Bounce` return phase):** Solve $v(t) = 0$ analytically in closed form:
       - Critically damped / overdamped: at most 1 extremum $t^*$ from linear/exponential root; evaluate $x(t^*)$ and `target`—if neither exits `[lo, hi]`, return `None` in $O(1)$! Otherwise bisect `[from, t^*]` or `[t^*, end]` in 12 steps ($\approx 0.1\text{ ms}$ precision).
       - Underdamped ($x(t) = \text{target} + e^{-\zeta \omega_n t}(A \cos \omega_d t + B \sin \omega_d t)$): first peak is $t_0 = \frac{1}{\omega_d} \operatorname{atan2}(\omega_d B - \zeta \omega_n A, \omega_d A + \zeta \omega_n B)$ with period $\pi / \omega_d$. Since envelope amplitude decays monotonically, if $x(t_0)$ and $x(t_0 + \pi/\omega_d)$ stay inside `[lo, hi]` (and $x(\text{from})$ is inside), **no later oscillation can ever exit `[lo, hi]`**—return `None` in $O(1)$! When an extremum does exit, bisect that single monotonic half-wave in 12 iterations.
     - Delete `FENCE_SAMPLES` and `FENCE_STEP`.

3. **Public Fenced Observation API on `ScrollHandle` (`crates/rouge-core/src/scroll.rs`):**
   - Expose:
     - `pub fn watch_fenced(&self, reader: &mut FenceSlot, fence: RectFence) -> Point` (or `pub fn fenced_memo<T: Clone + PartialEq + 'static>(&self, compute: impl Fn(Point) -> (T, RectFence) + 'static) -> Memo<T>`), which automatically registers a per-memo `Fence` reader cleaned up on scope disposal!
     - Convenience helpers built on `fenced_memo`:
       - `pub fn y_below(&self, threshold: f32) -> Memo<bool>` (fences `(-inf, threshold]` when true, `[threshold, +inf)` when false)
       - `pub fn y_above(&self, threshold: f32) -> Memo<bool>`
   - Store `RectFence` in `LayerModel`'s `ScrollEntry` so both horizontal and vertical flings wake the UI thread on crossing.

4. **Migrate Widget & App Scroll Readers (`crates/rouge-widgets`, `crates/rouge/examples`):**
   - `crates/rouge-widgets/src/scroll_view.rs` (`refresher`): Only read continuous `handle.offset().y` when `handle.y_below(0.0).get()` is `true`! While `scroll.y > 0.0`, fence is `[0.0, +inf)`—zero UI wakeups during normal scrolling/flings, and smooth continuous pull tracking the instant overscroll enters `y < 0.0`.
   - `crates/rouge-widgets/src/transcript.rs` (`at_top`): Replace `memo(move || scroll.offset().y <= extent.get().viewport.height)` with `fenced_memo` returning `(is_at_top, SpanFence)` around `viewport.height`.
   - `crates/rouge-core/src/scroll.rs` (`VirtualListHandle::top`): Allocate `top` lazily (using `OnceCell<Memo<usize>>` or `fenced_memo` bounded by `[row_top(idx), row_bottom(idx)]`) instead of unconditionally creating an eager `memo` calling `scroll.offset().y` inside `virtual_list_handle()`! (**Critical bug fix:** today, merely calling `virtual_list_handle()` creates a `Memo` in `top`, though detached until `.top()` is observed; when `.top()` *is* observed, fencing it to the current top row's `[top, bottom]` cuts wakeups from every pixel to once per row!)
   - `crates/rouge/examples/shared/diff/mod.rs` (`active_file`): Fence `active_file` on `[current_file_top, next_file_top]`.

### Phase 1 Verification
- Add integration tests in `crates/rouge-core/tests/` verifying:
  - `ScrollHandle` with `y_below` / `fenced_memo` causes **0 reactive effect runs** while flinging inside the fence and wakes on exact frame of threshold crossing (including overshooting spring bounce).
  - `virtual_list_handle()` / `ScrollView` with `.refresh(...)` / `Transcript` with `Earlier::More` run compositor flings with `ui.measure(...)` reporting `0` layouts and `0` paints across non-crossing frames.
- Run `mise run verify` and compare `scroll_fling` and `data_table_scroll` benchmarks.

---

## Phase 2: Unified UI-Thread Overlay Solver & Safe-Scroll Wake Fences

### Problem
- `Link::Place` (`crates/rouge-core/src/compositor/follow.rs`) duplicates placement logic inside `LayerModel`, requires replicating window `occlusions: Vec<Rect>` to the compositor, allocates a `Vec<Rect>` per spatial link in `LayerModel::follow`, and leaves `Placement::limit` (`max_w`/`max_h`) stranded on the UI thread (`crates/rouge-widgets/src/popover.rs:41-70`) where `max_h` goes stale if scrolling flips a popover's side, while requiring an `.invisible()` two-frame measurement hack.
- Overlay widgets (`Popover`, `HoverCard`, `Tooltip`, `ContextMenu`, `Backdrop`, `Modal`) duplicate chrome/dismiss/positioning setup, `Backdrop::anchor_below` (`crates/rouge-widgets/src/components.rs:1458-1531`) is dead code, `Backdrop` nests two `<show when={|| true}>` nodes with no exit animation, and `Modal` (`components.rs:1639`) reads `is_compact().get_untracked()` non-reactively.

### Design & File-by-File Changes

1. **Make Compositor `Link` Purely Geometric (`crates/rouge-core/src/compositor/follow.rs`, `model.rs`, `tree/layers.rs`):**
   - Remove `Link::Place`, `Placement` (move `Placement` to `rouge_core::anchor` or `rouge_core::overlay`), and `occlusions: Vec<Rect>` from `compositor/follow.rs` and `LayerModel`.
   - Keep `Link` strictly affine/clamped:
     - `Link::Sticky { lo: f32, hi: f32 }`
     - `Link::Linear { factor: f32, max: f32, horizontal: bool }`
     - `Link::Fixed { x: bool, y: bool }`
     - `Link::Offset { x: f32, y: f32 }` (replaces `Align` + `Place`: positions follower at `leader_origin + Offset`, with optional viewport clamp rect if desired).
   - Add a `RectFence` support for anchored/linked leaders in `LayerModel` (or reuse `Anchor` bounds fencing): when a leader's window-space origin leaves a specified `RectFence`, `CompositorEvent` notifies the UI thread just like scroll fence crossings.

2. **Single-Source Placement + Safe-Scroll Fence Solver (`crates/rouge-core/src/anchor.rs` or `overlay.rs`):**
   - Implement `Placement::solve(self, target: Rect, measured: Size, within: Size, gap: f32, avoid: &[Rect]) -> Placed` on the UI thread, returning:
     - `side: Placement`
     - `offset: Point` (relative to `target.origin`, fed into `Link::Offset`)
     - `max_size: Size` (`max_w`, `max_h` for the chosen `side`)
     - `safe_target_origins: RectFence` — the exact 2D range of `target.origin` in window coordinates for which `side` continues to fit inside `within` without hitting viewport edges or `avoid` (`Occlusions`) rects!
   - Wire `Anchor` so an overlay's placement `memo` subscribes to `(anchor.layout(), measured.size(), host.size(), occlusions.rects(), anchor.watch_origin_fenced(safe_target_origins))`:
     - At rest or during compositor-thread scroll *inside* `safe_target_origins`: the compositor translates the popover at 120 Hz via `Link::Offset` with **zero UI-thread wakeups**.
     - The moment scroll pushes the trigger across a flip/occlusion boundary (`safe_target_origins` crossed): the UI thread wakes once, flips `side`, updates `max_w`/`max_h` *together*, and commits the new `(Link::Offset, safe_target_origins)`!
   - Eliminate the `.invisible()` feedback-loop hack in `popover.rs` by running initial overlay layout before first paint commit in `Tree::update` (layout already runs in a loop/pass before paint when dirty; if `max_size` settles in layout, no frame is ever painted oversized).

3. **Unify Overlay Components (`crates/rouge-widgets/src/popover.rs`, `components.rs`, `menu.rs`, `sheet.rs`):**
   - Delete `Backdrop::anchor_below` (`components.rs:1458, 1481-1484, 1530-1531`).
   - Collapse `Backdrop`'s double `<show when={|| true}>` into a single presence-aware modal/dialog shell shared with `Popover` / `Sheet`.
   - Make `Modal` (`components.rs:1637-1682`) switch reactively on `Container::overlay_host().is_compact()` using the same adaptive desktop-dialog / mobile-`Sheet` presenter mechanism as `popup` (`popover.rs:110-127`).
   - Consolidate `Popover`, `HoverCard`, `Tooltip`, and `ContextMenu` positioning/dismiss/hover-intent builders in `popover.rs` so there is one `AnchoredOverlay` builder parameterized by trigger mode (click, hover-delay, context-point, controlled `Signal<bool>`).

### Phase 2 Verification
- Update/add integration tests in `crates/rouge-widgets/tests/` covering:
  - Opening a `Popover` near the bottom of a `ScrollView`, scrolling the trigger upward until it has room below (and back down until it flips above), asserting via `ui.outline()` and `ui.render_of(...)` that both position *and* `max_h` update accurately on flip while non-flipping scroll steps run 0 layouts/paints.
  - Resizing a window with an open `Modal` across the compact breakpoint transitions cleanly between `Dialog` and `Sheet`.
- Run `mise run verify`, `mise run stories -- --check`, and `mise run platform:web:lint`.

---

## Phase 3: Compositor Style Declarations & Ephemeral Layer Promotion

### Problem
- `.transition(...)`, `.scale(...)`, `.opacity(...)` permanently allocate `Element::layers[Slot::Own]` (`crates/rouge-core/src/view.rs:454-460, 884-887`), splitting parent `DrawList`s even when sitting at identity (`scale = 1.0`, `opacity = 1.0`, no active animation).
- `StyleDelta` (`crates/rouge-core/src/style.rs`) cannot express `scale`, `opacity`, or `translate`, forcing `Button` (`crates/rouge-widgets/src/components.rs:241, 1718-1761`), `util::pressable`, and `util::fade_when_disabled` (`crates/rouge-widgets/src/util.rs:19-44`) to allocate `Pointer { hovered, pressed }` signals and wrap static booleans in `Rc<Prop<bool>>` closures.
- `sortable` (`crates/rouge-widgets/src/sortable.rs:256-285`) wraps every row in two permanent nested layers + `motion(0.0)` and reads world-space `spot.bounds()`.

### Design & File-by-File Changes

1. **Add Compositor Declarations to `Style` & `StyleDelta` (`crates/rouge-core/src/style.rs`, `tree/cascade.rs`):**
   - Add non-layout `Declaration` variants:
     - `Declaration::Opacity(f32)`
     - `Declaration::Scale(Point)` (with `.scale(f32)` and `.scale_xy(f32, f32)` helpers on `Styled`)
     - `Declaration::Translate(Point)` (with `.translate_x`, `.translate_y`, `.translate` on `Styled`)
   - In `Declaration::is_layout(&self)`, classify `Opacity`, `Scale`, and `Translate` as non-layout (`Dirty::Composite` when changed, zero Taffy relayout and zero `DrawList` repaint!).
   - Now any `Styled` element supports `.active(|s| s.scale(PRESS_SCALE))`, `.disabled(|s| s.opacity(DISABLED_OPACITY))`, `.hover(|s| s.translate_y(-1.0))` natively through `Tree`'s existing `Interaction` bitflags (`Hovered`, `Active`, `Focused`, `Disabled`, `Selected`) with **zero `Signal`s or `Effect`s**!

2. **Ephemeral Layer Promotion (`crates/rouge-core/src/tree/layers.rs`, `tree/paint.rs`, `view.rs`):**
   - Distinguish **pinned layer reasons** from **ephemeral promotion**:
     - **Pinned (`PinnedReasons` bitflags):** explicit `.layer()`, `.rasterize()`, `.surface(...)`, `.scrollable()`, `.animate(keyframes)`, `.linked(...)`, active `Motion` binding (`MotionProp::Motion` / `Mapped`), non-empty `EffectSlot` (`backdrop`, `effect`, `mask`, `blend`), or `Presence` exit in flight.
     - **Ephemeral:** `.transition(timing)` or `Style` `opacity != 1.0` / `scale != (1.0, 1.0)` / `translate != ZERO` or `layout_transition` FLIP delta in flight.
   - Rules:
     - At rest with identity pose (`opacity == 1.0`, `scale == (1.0, 1.0)`, `translate == ZERO`) and no pinned reason, an element with `.transition(Pace::Press)` has **`element.layers[Slot::Own] == None`**. It paints straight into its parent's `DrawList`!
     - When `Style` changes to non-identity (e.g., user presses a button -> `Interaction::Active` sets `scale = 0.97`, or `loading` sets `opacity = 0.0`, or `layout_transition` detects a layout move), `Tree` promotes `Slot::Own` on the fly, seeds the `Layer` from identity, and starts the transition curve on `LayerModel`.
     - When `CompositorEvent` reports settled tracks (or on the next commit after `model.varies(id)` becomes false and target pose is back at identity with no pinned reason), `Tree` demotes `Slot::Own` cleanly.
     - *(Note: Once Phase 4 lands Property Trees, promoting/demoting `TransformNode` won't even require splitting `DrawList`s unless an offscreen `EffectNode` group is needed—Phase 3 and Phase 4 reinforce each other directly.)*

3. **Simplify Widgets & Preserve `Prop::Static` (`crates/rouge-widgets/src/components.rs`, `util.rs`, `sortable.rs`):**
   - Delete `Pointer` in `crates/rouge-widgets/src/components.rs` (`1718-1761`), `fade_when_disabled` in `util.rs` (`19-28`), and `pressable` in `util.rs` (`39-44`).
   - Refactor `Button::build` (`components.rs:195-290`):
     - Express hover/active/disabled/selected fills, text colors, press scale (`.active(|s| s.scale(tokens::PRESS_SCALE))`), and disabled opacity (`.disabled(|s| s.opacity(tokens::DISABLED_OPACITY))`) directly via `Styled` state deltas + `.transition(Pace::Press)`.
     - Only build the inner loading wrapper / spinner reactive closure when `self.loading` is not `Prop::Static(false)`. When `disabled` and `loading` and `selected` are `Prop::Static(false)` (95% of buttons), `Button::build` allocates **zero `Signal`s, zero `Memo`s, zero `Effect`s, and zero idle `Layer`s**!
   - Refactor `sortable` (`crates/rouge-widgets/src/sortable.rs:256-285`):
     - Track slot centers using container-local `spot.layout()` instead of window-space `spot.bounds()` so parent scrolling never invalidates slot positions.
     - Allocate `Motion` and drag layer promotion **only** on the single actively dragged row (`Session`), not on every idle slot; non-dragged rows use declarative `.translate_y(shift).transition(Pace::Layout)` which stays demoted (0 layers) when `shift == 0.0`.

### Phase 3 Verification
- Verify via `TestUi` that mounting 1,000 static `button("Click")` widgets creates **0 reactive effects** and **1 root layer** at rest, while clicking/pressing still animates `PRESS_SCALE` smoothly (`ui.film(...)` / `ui.explain(...)`).
- Run `mise run verify` and benchmark `theme_switch@2000`, `enabled_toggle`, `mount@10000`, and `rows_create@10000` (expect substantial memory and mount/theme-switch speedups).

---

## Phase 4: Property-Tree Compositing & Single-Tier Display Retention

### Problem
- `Compositor::emit` (`crates/rouge-core/src/compositor.rs:185-355`) multiplies `parent.transform` and device-space `scissor` down the tree into every `Command`. Because `Retained` (`crates/rouge-core/src/compositor/retain.rs`) keys slices on `Inputs { transform, opacity, scissor, clip }`, scrolling a container invalidates `Retained` for **every promoted child layer inside it**.
- Meanwhile, `Pieces` (`crates/rouge-core/src/tree/paint.rs:145-262`), `Retained` (`compositor/retain.rs:1-183`), and `DrawLists`'s removal ring-log (`crates/rouge-render/src/scene.rs:25-97`, `renderer/cache.rs:144-167`) form three redundant CPU caches.

### Design & File-by-File Changes

1. **Introduce Flat Property Trees in `LayerModel` (`crates/rouge-core/src/compositor/model.rs`, new `compositor/trees.rs`):**
   - Organize compositor state into four compact flat arenas (`SlotMap` or dense `Vec` with parent index `u32`, topological root-first order so evaluation is a single forward slice loop):
     - **`TransformTree` (`TransformId`):** `parent: TransformId`, `local: Affine`, `origin: Point`, `scroll_id: Option<ScrollId>`, `link: Option<(Lead, Link)>`, cached world `world: Affine`, `change_generation: u64`.
     - **`ClipTree` (`ClipId`):** `parent: ClipId`, `transform_id: TransformId`, `local_clip: Rect`, cached device `scissor: Option<Rect>`.
     - **`EffectTree` (`EffectId`):** `parent: EffectId`, `transform_id: TransformId`, `clip_id: ClipId`, `opacity: f32`, `backdrop: Option<EffectDraw>`, `stages: SmallVec<[EffectDraw; 1]>`, `rasterize: bool`, cached world `effective_opacity: f32`.
     - **`ScrollTree` (`ScrollId`):** `transform_id: TransformId`, `offset: Point`, `viewport: Size`, `content: Size`, `fence: RectFence`.
   - **Per-frame update cost:** Advancing active `tracks` (`BTreeMap<TrackKey, Track>`) and scroll flings mutates only affected `TransformNode` / `EffectNode` / `ScrollNode` entries, then updates `world: Affine` and `scissor: Option<Rect>` in one linear sweep over the flat node arrays (typically $< 100$ nodes, a few hundred nanoseconds).

2. **Retained `DisplayChunk` Stream Instead of CPU-Flattened `Retained` (`crates/rouge-core/src/compositor.rs`, `crates/rouge-render/src/scene.rs`):**
   - Replace window-space `Command::Draw(LayerDraw { transform, scissor, ... })` with node-indexed commands in `Scene`:
     - `SceneNode` (`GpuNode`): `{ world: Affine, opacity: f32, scissor: Option<Rect> }` uploaded once per frame per active `(TransformId, ClipId, EffectId)` tuple.
     - `Chunk` / `Command`: references `node_index: u32` + `ListKey` (or `SurfaceDraw` / `Group` stage).
   - Because `Chunk`s store `node_index` + local `ListKey` (and **not** flattened `world: Affine` or `scissor`), **the `Vec<Command>` chunk list does not change at all during pure scroll or transform animations** unless:
     - `Tree` commits structural `ChunkDelta` changes,
     - A layer crosses `opacity <= 0.0` <-> `> 0.0` or presence exit completion, or
     - A layer transitions between ungrouped (`opacity == 1.0`) and offscreen-grouped (`0.0 < opacity < 1.0 && overlaps`).
   - **Delete `crates/rouge-core/src/compositor/retain.rs` (183 LOC) completely!**

3. **Delete `Pieces` Chunked Paint Cache (`crates/rouge-core/src/tree/paint.rs`):**
   - Delete `Pieces`, `Piece`, `Run`, `RUN`, and `CACHED` (`tree/paint.rs:145-262, 374-444`, ~190 LOC).
   - Why it is no longer needed:
     - Virtualized containers (`VirtualList`, `DataTable`, `CodeEditor`) already mount only visible + overscan rows.
     - Non-virtual large containers with static subtrees either keep their `DrawList` clean via per-layer dirty tracking or isolate dynamic children via lightweight `RepaintBoundary` / ephemeral promotion without re-splicing sibling `DrawList`s in 32-child chunks.
     - Verify against `static_change@2500` and `selection_change@1000`: if a non-layered container has $> 64$ children and 1 child repaints, keep a simple per-container segmented `Vec<DrawList>` (one `DrawList` per clean run or per child range) directly on `LayerTarget` in ~30 lines instead of the 190-line `Pieces`/`Run` hash-map machinery.

4. **Delete `DrawLists` Removal Log & `Instances::seen` (`crates/rouge-render/src/scene.rs`, `renderer/cache.rs`):**
   - Delete `removed: Vec<u64>`, `forgotten: u64`, `consumed: Cell<u64>`, `REMOVED_LOG`, `forget_consumed`, and `removed_since` from `DrawLists` (`scene.rs:28-97`), and delete `seen: FxHashMap<u64, u64>` + `release_removed` from `Instances` (`renderer/cache.rs:144-167`).
   - Instead, `Compositor::apply` returns (or queues on `Compositor`) `retired_lists: Vec<u64>` passed straight to `Renderer::release_lists(&[u64])` on the window's renderer, backed up by `Instances::expire` (`Stamp` frame/time eviction) for `Capture` or detached renderers.

5. **GPU `SceneNode` Table & Damage Fingerprinting (`crates/rouge-render/src/renderer.rs`, `records.rs`, `damage.rs`):**
   - `records.rs` *already* packs `Layer { matrix, placement, surface, radii }` into `Uniforms<DrawRecord>` chunked within WebGL2's 16 KiB UBO binding limit! Compute `DrawRecord::layer` inside `Renderer` by indexing `scene.nodes[cmd.node_index as usize]` instead of reading pre-multiplied `Affine` off each `Command`.
   - Update `Damage` (`damage.rs`) to combine `chunk.content_fingerprint` (invariant under scroll/transform!) with `scene.nodes[chunk.node_index].state_fingerprint` so unchanged nodes skip even hashing `DrawList` metadata, and moved nodes emit old + new device extents directly from `(node_prev.world, node_curr.world) * list.local_extent()`.

6. **Add `nested_layers_fling` Benchmark (`crates/rouge-bench/src/scenarios.rs`):**
   - Alongside `static_layers_fling` (where 5,000 layers are *siblings* of a scroller), add `nested_layers_fling` (where 1,000 promoted layers are *children inside* the scrolling container) to lock in the $O(1)$ property-tree scroll guarantee permanently.

### Phase 4 Verification
- Run `mise run verify`, `mise run platform:web:lint`, `mise run stories -- --check`.
- Benchmark `static_layers_animation@5000`, `static_layers_fling@5000`, `nested_layers_fling@1000`, `layers_animation@1000`, `static_change@2500`, `selection_change@1000`, and `code_editor_typing@100000`.

---

## Phase 5: `VirtualList` & `DataTable` Consolidation ("One Way to Do Virtual Data")

### Problem
- `DataTable` defines its own 90-line `TableRows<T>` + `IndexedRows<T>` + `table_rows` (`crates/rouge-widgets/src/data_table.rs:16-106`) duplicating `VirtualSource` (`crates/rouge-core/src/scroll/source.rs`), and subscribes every mounted row twice to `selection: Signal<Option<Key>>` (`data_table.rs:254-275`) instead of using `Selector`.
- `Heights` (`crates/rouge-core/src/scroll/heights.rs:1-181`) maintains two parallel Fenwick implementations (`Base::Uniform` vs `Base::Each`).
- `VirtualList` (`crates/rouge-core/src/scroll.rs` + `scroll/geometry.rs`, ~1,240 LOC) coordinates 4 separate `effect`s and a shared `Signal<FxHashMap<K, Anchor>>` mutated on every row mount and cleanup.

### Design & File-by-File Changes

1. **Unify `DataTable` onto `VirtualSource` + `Selector` (`crates/rouge-core/src/scroll/source.rs`, `crates/rouge-widgets/src/data_table.rs`):**
   - Add an item-access subtrait `pub trait VirtualItems<T>: VirtualSource { fn with_item<U>(&self, index: usize, f: impl FnOnce(&T) -> U) -> Option<U>; }` implemented for:
     - `KeyedList<T, U>` (`Key = T` or `(T, u64)` cleanly unified)
     - `Signal<Vec<T>>` / `ReadSignal<Vec<T>>`
     - ` VirtualFn<T>` constructed via `virtual_items(count_fn, item_fn)` in `rouge_core::scroll` (one shared adapter for both `virtual_list` and `data_table`!).
   - **Delete `TableRows`, `IndexedRows`, and `table_rows`** from `crates/rouge-widgets/src/data_table.rs` (update `crates/rouge-bench/src/scenarios.rs`, `crates/rouge-stories`, and examples to pass `KeyedList`, `Signal<Vec<T>>`, or `virtual_items(...)`).
   - Replace `selection.with(|held| *held == chosen)` in `data_table.rs:254-275` with `rouge_reactive::Selector` (`let is_selected = selector(selection);`) + `.selected(|s| s.bg(Role::Accent).text_color(Role::AccentForeground))` + `.is_selected(move || ...)` so changing row selection wakes **at most 2 rows** (old + new) instead of $2 \times \text{mounted rows}$!

2. **Single Paged Fenwick Tree in `Heights` (`crates/rouge-core/src/scroll/heights.rs`):**
   - Replace `enum Base { Uniform { ... }, Each { ... } }` + `measured: FxHashMap<usize, f32>` with a single sparse paged Fenwick structure (`PAGE = 64` rows):
     - Untouched pages have implicit height `64 * default_height` (so 10,000,000 uniform rows allocate **0 pages** and answer `top(i)` / `starting_before(y)` in $O(1)$ when `pages.is_empty()`!).
     - Only pages with custom estimates or measured rows allocate a `[f32; 64]` leaf array, with a compact Fenwick summary over active page deltas + in-page prefix scan (64 `f32`s = 1 cache line!).
     - Cuts `heights.rs` by ~45% while keeping $O(1)$ unmeasured uniform lists, $O(\log N)$ mixed/measured lists, and tiny memory for 100k+ partially measured lists.

3. **Direct Post-Layout Row Measurement (`crates/rouge-core/src/tree/layout.rs`, `scroll.rs`, `scroll/geometry.rs`):**
   - Instead of attaching an `Anchor` to every variable-height row, inserting/removing `(key, anchor)` in a `Signal<FxHashMap<K, Anchor>>` (`scroll.rs:559-570`), and running `observe_measurements` + `sample_estimates` + `configure_rows` + `track_keys`:
     - Register a lightweight `RowMeasureSink` (`Rc<RefCell<Rows>>`) on the virtual container element in `Tree` (similar to existing `RowSource` in `tree`).
     - Tag mounted virtual item elements with `(sink_element_id, row_key)`. At the end of `Tree::layout`, any laid-out virtual item whose height changed pushes `(row_key, new_height)` directly into its container's `Rows` in the same layout pass—**before paint**, with zero `Anchor` allocations, zero `Signal<FxHashMap>` churn, and immediate scroll-anchoring adjustment in the same turn!
     - Collapse the 4 reactive effects in `scroll/geometry.rs` + `scroll.rs` into a single reactive window computation (`window` memo reading `scroll.fenced` + `source.len()` + `Rows` revision).

### Phase 5 Verification
- Run all existing `scroll`, `virtual_list`, `transcript`, `code_editor`, and `data_table` integration tests (updating call sites from `table_rows(...)` to `virtual_items(...)`).
- Benchmark `scroll_list@100000`, `keyed_prepend@1000`, `keyed_prepend@100000`, `row_identity_prepend@100000`, `data_table_scroll@100000`, and `rows_select@1000`.

---

## Phase 6: Renderer Lazy Backdrop Copies & Partial-Present Streamlining

### Problem
- In `Renderer` (`crates/rouge-render/src/renderer.rs:1568-1628`), every active backdrop unconditionally allocates **two** textures (`BackdropTarget::target` AND full-resolution `BackdropTarget::clean`)—even when `cached == true` (`existing.signature == signature`), and even on unclipped/direct frames where `Attachment::Scene` already holds clean undamaged background pixels over the entire backdrop footprint!
- `Renderer`'s `direct` / `stale` / `large` mode-switching state machine (`renderer.rs` + `damage.rs`) carries tricky edge cases around partial damage restoration.

### Design & File-by-File Changes

1. **Lazy `BackdropTarget::clean` Allocation & Copy Elision (`crates/rouge-render/src/renderer.rs`, `renderer/blur.rs`):**
   - When `existing.signature == signature` and `existing.target.is_some()`: reuse `Attachment::Backdrop(index)` immediately **without** calling `textures.ensure(&mut existing.clean, ...)`!
   - When `cached == false` and the current frame is drawing `Attachment::Scene` **unclipped** (`clips.is_none()`): skip allocating `existing.clean` and skip pushing `BlurKind::Copy` (`Attachment::Scene -> Attachment::Clean(index)`); feed `Attachment::Scene` directly as the source into `geometry.passes(...)` -> `Scratch(0)` downsample!
   - Allocate `existing.clean` and run scissored `BlurKind::Copy` **only** when `cached == false` AND `clips.is_some()` AND the damaged clip union does not already cover `geometry` (`!clip_covers_geometry`). Release `existing.clean` back to the texture pool when no longer needed.

2. **Simplify `Scene` vs Direct Surface Rendering (`crates/rouge-render/src/renderer.rs`, `damage.rs`):**
   - Encapsulate persistent scene state into a single enum on `Renderer`:
     - `CanvasState::Direct` (no valid `Attachment::Scene` history: renders directly to swapchain target when `backdrops == 0`, avoiding both the full-window `Attachment::Scene` allocation and the final fullscreen blit pass!)
     - `CanvasState::Retained { valid_size: (u32, u32) }` (renders scissored damage clips to `Attachment::Scene`, then blits to swapchain).
   - Transition cleanly:
     - Stay in `CanvasState::Direct` during window resize (`size != prev_size`) and sustained full-window animations ($\ge 70\%$ damage with 0 backdrops), freeing `Attachment::Scene` back to the pool or skipping the extra fullscreen blit completely!
     - Enter `CanvasState::Retained` on the first partial-damage frame ($< 70\%$ damage) or whenever a backdrop filter is present.

### Phase 6 Verification
- Run visual/pixel tests in `crates/rouge-render/tests/` and `crates/rouge/tests/` (specifically backdrop blur / glass partial-damage tests, ensuring blinking a small cursor behind a `Material::Glass` panel still preserves undamaged pixels behind the rest of the glass panel!).
- Run `mise run stories -- --check`.
- Benchmark `glass_scroll`, `glass_panels`, `editor_caret@2000` (small cursor blink partial damage), and `resize@2500`.

---

## Phase 7: Monotonic Frame-Sequence Protocol (`Driver` & `CompositorActor`) + `design.md` Sync

### Problem
- `CompositorActor::Window` (`crates/rouge-core/src/compositor/actor.rs:56-108`) tracks 6 state fields (`handoff: Handoff`, `resize: Resize::{Idle, Held, Owed, Drawn(f64)}`, `owed: bool`, `surfaced: bool`, `unshown: bool`, `change: Option<f64>`) while `Driver` (`crates/rouge/src/driver.rs:209-235`) tracks 5 more (`token: bool`, `unsent: bool`, `shown: (u32, u32)`, `pixels: (u32, u32)`, `inspection.uncommitted: bool`). Reasoning about WebGPU device-loss recovery (`Message::Reconnect`), live resize holds, and frame backpressure requires tracing combinations across all 11 fields.

### Design & File-by-File Changes

1. **Sequence-Numbered Commit / Present Protocol (`crates/rouge-core/src/compositor/commit.rs`, `actor.rs`, `crates/rouge/src/driver.rs`):**
   - Give every `Commit` a monotonically increasing `seq: u64` and `size: (u32, u32)`:
     - **`Driver` side (`driver.rs`):** Replace `token`, `unsent`, `shown`, and `inspection.uncommitted` with:
       - `next_seq: u64` (incremented on each `Commit` sent)
       - `acked_seq: u64` (updated from `Frame { seq, size, ... }` in `CompositorEvent`; UI has frame credit iff `next_seq == acked_seq` or resize overrides!)
       - `dirty_since_commit: bool` (single boolean covering both `ui` and `#[cfg(devtools)] overlay` changes!)
       - On `Driver::reconnect` (WebGPU/WebGL context recovery): bump `next_seq`, set `acked_seq = next_seq`, and send full `Commit`—no special `token = true` recovery edge cases needed.
     - **`CompositorActor::Window` side (`actor.rs`):** Replace `handoff`, `owed`, `surfaced`, `unshown`, and `Resize` with:
       - `latest_commit: (u64, (u32, u32))`
       - `presented_commit: u64`
       - `surface_dirty: bool` (foreign `SurfaceOp` arrived since last present)
       - `target_size: (u32, u32)` + `hold_until: Option<f64>` (when `target_size != latest_commit.1`, hold presentation until matching-size `Commit` arrives or resize deadline expires).
       - A frame is due immediately iff `presented_commit < latest_commit.0 || surface_dirty`, otherwise at `change` (next active track / fling timestamp), gated by `target.is_some() && config.visible && hold_until.is_none()`.

2. **Update `design.md` (`design.md` in workspace root):**
   - Update the Compositor, Reactive Handles, Scrolling/Fences, Overlays, and Renderer sections of `design.md` so they accurately describe:
     - Property trees (`TransformTree`, `ClipTree`, `EffectTree`, `ScrollTree`) + node-indexed `DisplayChunk`s,
     - Ephemeral layer promotion + compositor `Declaration`s (`Scale`, `Opacity`, `Translate`),
     - Public 2D `RectFence` / `SpanFence` + analytical spring crossing,
     - UI-thread `Placement::solve` + safe-scroll wake fences,
     - Unified `VirtualSource` / `VirtualItems` + paged Fenwick `Heights`,
     - Lazy `BackdropTarget::clean` and `Direct` vs `Retained` canvas state,
     - Monotonic `seq` commit/present synchronization.

### Phase 7 Verification
- Run full test suite including web/host reconnect & resize tests (`mise run verify`, `mise run platform:web:lint`, and `mise run platform:web:test` if ChromeDriver is installed; on macOS optionally `mise run perf:resize-proof check 5 component_gallery`).

---

## Final Acceptance Checklist

Before declaring the refactor complete, verify **all** of the following:

- [ ] **All verification gates pass:**
  - `mise run verify` (`fmt-check`, `lint`, `test`, `doc-check`, `framer-check`) exits `0` with zero warnings.
  - `mise run platform:web:lint` exits `0`.
  - `mise run stories -- --check` exits `0`.
- [ ] **Deleted modules & dead abstractions are completely gone:**
  - `crates/rouge-core/src/compositor/retain.rs` is deleted.
  - `Pieces` / `Piece` / `Run` in `crates/rouge-core/src/tree/paint.rs` are deleted.
  - `DrawLists::removed` / `forgotten` / `consumed` in `crates/rouge-render/src/scene.rs` and `Instances::seen` in `crates/rouge-render/src/renderer/cache.rs` are deleted.
  - `Link::Place` and compositor `occlusions: Vec<Rect>` are deleted from `LayerModel`.
  - `TableRows<T>`, `IndexedRows<T>`, and `table_rows` in `crates/rouge-widgets/src/data_table.rs` are deleted.
  - `Pointer` and `Backdrop::anchor_below` in `crates/rouge-widgets/src/components.rs`, plus `pressable` and `fade_when_disabled` in `crates/rouge-widgets/src/util.rs`, are deleted.
  - `FENCE_SAMPLES` numerical loop in `Fence::crossing` is deleted.
- [ ] **Coding & testing conventions audited:**
  - Zero comments added in `.rs` files (`git diff origin/main -- '*.rs' | grep -E '^\+\s*//'` returns nothing).
  - Zero private unit tests added in `src/`; all new tests live in `crates/*/tests/` and return `Result` using `?` with zero `.unwrap()` / `.expect()`.
  - Zero `Mutex` / `Arc<Mutex>` / `RwLock` / `Semaphore` introduced.
- [ ] **Quantitative LOC & Benchmark Targets:**
  - `git diff --shortstat` vs starting working tree shows **$\ge 1,800$ net lines removed** across `crates/`.
  - `mise run perf:compare /tmp/rouge-refactor-baseline.json /tmp/rouge-refactor-final.json` shows:
    - **No material regressions** across the benchmark suite.
    - **Material improvements** on `nested_layers_fling@1000`, `theme_switch@2000`, `mount@10000`, `rows_select@1000`, and `glass_scroll` / `resize@2500`.
