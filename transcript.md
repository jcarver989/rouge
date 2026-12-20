# Rouge — Aim higher.

*Launch film · 2:30 · ContextBridge · Narration in plain text. Picture, sound, and on-screen copy in italics.*

## 0:00–0:18 · The software you’d never build in React

*Dark emerald-obsidian frame. A quiet low pulse. Three real interfaces glide across the stage: a 120 Hz shader-driven color canvas, a three-person multiplayer rich-text document with live cursors, and Ampere — a real-time neural guitar amp workstation streaming a live GPU harmonic waveform under frosted glass.*

Think about the software that made you fall in love with computers.

Photoshop. Figma. Google Docs. A real-time guitar amp modeler running neural audio processing while waveforms, glass, and shaders respond at a hundred and twenty frames a second.

*Cut to black. Center title: “Would you ever build these in React?” Beat: “Never.”*

Now ask yourself honestly: would you ever build software like that in React?

Never. The DOM was built for documents and forms—not instruments. Google Docs had to abandon DOM layout and build its own canvas renderer. Figma wrote a custom C++ and WebGL engine from scratch, and only used React around the edges.

## 0:18–0:46 · The two axes & ContextBridge

*A crisp dot grid appears. Two axes draw across the frame: Easy to use → and Powerful ↑.*

For twenty years, every team starting an ambitious product has been forced to pick a corner on this chart.

*Bottom right lights up in ice blue: Web UI · React & DOM.*

In the bottom right, web UI frameworks make it effortless to declare views and ship fast—until you need a hundred and twenty hertz, custom shaders, or real-time threads, and slam straight into a glass ceiling.

*Upper left lights up in coral: Native Graphics · C++, Metal & Vulkan.*

In the upper left, native graphics APIs give you total control over every thread and every pixel on the GPU—at the cost of months of low-level plumbing before you ship a single screen.

*Hold on the empty upper-right quadrant. The ContextBridge twin-plane mark and wordmark illuminate.*

Right now, the whole industry is telling developers to just ship the same CRUD apps faster.

At ContextBridge, we want developers to aim *higher*. Not just to build faster—to be more ambitious. To build better software, without choosing between power and ease of use.

*Projections from both corners glide into the upper right, interlocking like the two planes of the ContextBridge mark and igniting in emerald green.*

We built the tool for that upper-right corner.

*Monumental reveal: Rouge · Declarative UI. GPU power. Built in Rust.*

Introducing Rouge.

## 0:46–1:06 · Familiar DX → Run-once fine-grained signals

*Split stage: declarative Rust `view!` code on the left beside Ampere, the running neural guitar amp studio app, on the right.*

Start with the developer experience. If you know React, you can already read Rouge. You compose declarative components with `view!` markup or Rust builders, and model state with signals.

*Drag the Drive control from 35% to 88%. A clean studio guitar chord warms into rich tube overdrive. Luminous signal paths trace from `drive` directly to the dB readout and the tube-stage curve—skipping every other node in the component tree.*

Now work backwards to the technology underneath. In Rouge, components run *once*. There is no Virtual DOM, no re-render pass, and no tree diffing. Moving that dial at a hundred and twenty hertz patches only the exact glyph and shader uniform that read the signal—in under a millisecond.

*Release the control. On-screen counter settles cleanly: At rest · 0 frames · 0% CPU.*

And the instant you let go? Zero frames drawn. Zero percent CPU.

## 1:06–1:32 · Surfaces, glass, and shaders → Split-replica GPU compositor

*Ampere tilts in 3D into five ray-traced glass planes, separating the live DSP GPU surface at the back, the custom WGSL tube-glow shader, the refractive liquid-glass control deck, and crisp subpixel typography.*

Look behind those controls. A dedicated audio and DSP thread is streaming a real-time waveform straight to the GPU, while frosted liquid glass refracts the moving signal underneath.

In your code, mounting an external GPU thread is one `surface` element. Refractive glass is one modifier.

*A frosted glass lens glides smoothly across a live WGSL wave field. Build-verified counter: 0 CPU pixel copies · 0 layouts · 0 paints.*

Underneath sits a `wgpu` renderer and a split-replica compositor. Audio, video, and 3D viewports render directly into shared GPU memory with zero CPU pixel copies and zero UI-thread locks. Animations and transitions sample entirely in the compositor—zero layouts, zero paints.

*Show the eight-line `ShaderEffect` trait beside full-frame emerald harmonic waves.*

And when you want pixel-level art direction beyond the built-in materials, you write WGSL shaders right inside your UI.

## 1:32–1:52 · Pro-tool scale, multiplayer & every platform

*Open the Cabinets browser in Ampere: 10,000,000 impulse response files. Click Jump to 9M; `ir_9000000.wav` appears at once with 18 rows mounted.*

The hard primitives ambitious apps need are built in from day one. Virtual lists that jump across ten million studio files with eighteen nodes mounted.

*Cut to three live panes editing a rich-text studio session sheet simultaneously with colored cursors and latency controls.*

Incremental Tree-sitter code editors, and multiplayer rich-text documents with offline sync built straight into the core.

*Resize Ampere fluidly from a 1440px desktop workstation down to a touch phone; the desktop Cabinets popover automatically becomes a touch bottom sheet.*

And one Rust codebase runs natively on macOS, Linux, iOS, and Android—and compiles to WebAssembly with WebGPU and WebGL2 in the browser.

## 1:52–2:12 · Agent-native engineering leverage

*Select Preset 14 in Ampere, click Solo, and watch the footer lose the preset selection. Prompt: “Fix the bug I just showed you — and keep it within 1 paint.”*

Because Rouge owns the entire stack from input to pixels, a small team gets the leverage of a forty-person graphics org.

*Show `rouge ui history` and `rouge ui export` turning the live clicks into a deterministic headless GPU test, fixing the signal reset, replaying live via `rouge ui do`, and passing `work.at_most(&[("layouts", 1), ("paints", 1)])?`.*

Every interaction, signal change, layout, and paint lands in one deterministic journal. Your AI coding agent sees exactly what you clicked, turns it into a headless GPU test in milliseconds, verifies the fix on the live app, and enforces strict frame budgets in CI.

## 2:12–2:30 · The reveal & Aim higher

*The Two Axes chart from the opening returns as the upper-right emerald point ignites. Pull back to reveal the chart running live inside a Rouge window beside the Rust `view!` code that built it.*

Remember the chart that introduced Rouge? We built that in Rouge, too.

*The warm overdriven guitar from Ampere joins the full synth score. The creative canvas, multiplayer editor, and neural amp studio glide past as the emerald point rises beyond the frame of the chart.*

Every team has ambitious ideas they quietly took off the roadmap—assuming they were too slow for the web, or too hard for a team their size.

That ceiling is gone.

You, your team, and your organization are capable of so much more than you think you are. Don’t just build the same software faster. Build something extraordinary.

Aim higher.

*Hold four seconds: ContextBridge mark and wordmark · Rouge · Aim higher. · github.com/contextbridge/rouge.*
