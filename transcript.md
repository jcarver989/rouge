# Rouge — Aim higher.

*Launch film · 2:42 · Narration in plain text. Picture and sound in italics. The film is built from this script by `film/produce.sh`; the narration lives in `film/narration.py`.*

## 0:00–0:38 · The ceiling

*Two axes draw in. Easy to use →. Powerful ↑.*

Every interface you've built started with a choice of tool.

*Lower right: a cluster of UI frameworks, React named. "A working screen by lunch."*

Down here, the tools are easy. You have a working screen by lunch.

*Upper left: graphics APIs. "Every pixel is yours · it takes years."*

Up here, they're powerful. Every pixel is yours, and you pay for it in years.

*The chart clears. Three line drawings appear, one with each sentence: a stack of layers, a page with several cursors typing, an amp with a moving waveform.*

Now think about the software you admire.

A canvas with ten thousand layers.

A document a hundred people are typing in.

An amp that models a tube circuit while you play.

*The three shrink to points and land in the upper left, beside the graphics APIs. A dashed line draws across the chart above React: the ceiling.*

None of those teams got there with an easy tool. Each of them built its own engine first.

*A bright point appears in the empty upper right: your idea. It sinks through the ceiling, shrinks, and settles beside React. A dashed ring is left where it was.*

So most of us never try. We pick the easy tool and, without saying so, we make the idea smaller.

## 0:38–0:48 · The upper right

*The chart dims. The ContextBridge mark and wordmark.*

At ContextBridge, we don't think you should have to choose.

*A line rises from React; a line runs right from the graphics APIs. They meet in the ring. It lights up green.*

This is Rouge.

*Rouge · A UI framework for Rust. · macOS · Linux · Web*

## 0:48–1:10 · The photo editor

*Tide Photo, full frame: Aoraki before sunrise, underexposed. The pointer drags Exposure up. No cut.*

Start with how it should feel. You drag, and the picture answers.

*The app moves aside. Its component source, `develop`, appears beside it. A badge on the function: runs once.*

Here's the whole component. It reads like React, and it runs once.

*The exposure signal lights up. Lines run from the three places that read it to the slider, the readout and the photograph, and pulse while the pointer drags. Below: 5 patches · 1 layout · 1 paint.*

When exposure changes, Rouge updates only what reads it: the slider, this number, and the image. Nothing else.

*The source gives way to `develop.wgsl`.*

And the adjustment is a shader you wrote.

## 1:10–1:32 · The canvas

*Tide Canvas: a design file of 10,000 layers. Zoom out until all forty artboards are in view, then back in. Under the window: layers 10,000 · layouts 0 · paints 0, and a count of frames drawn.*

Ten thousand layers should move like one.

*Drag to pan. Then the window comes apart: the app underneath, the document as one large painted layer sliding in the middle, and the frame you look through on top.*

When you pan, the compositor moves layers that are already painted. No layout. No repaint.

*Fling the layers panel, then click a card on the canvas; the panel jumps to its row. rows 10,000 · built 22.*

Ten thousand rows in the layers panel? Rouge builds the few on screen.

*The pointer stops. The frame count stops. at rest 0 frames. The music stops with it.*

And when you stop, it stops.

## 1:32–1:54 · The amp

*Cut on the first note. Tide Amp: a guitar through a crunch tone. The pointer turns Gain from 3 to 8 and the trace on the scope squares up.*

An audio thread can't wait. Not for a garbage collector. Not for your interface.

*one audio block 5.3 ms · this amp needs 0.04 ms*

Here, the amp and the interface are one Rust program.

*The app moves aside. One box, tide-amp, holds three: audio thread → lock-free ring → scope thread → 0 bytes copied → interface.*

The audio has its own thread. So does the scope, and Rouge puts its frames on screen without a copy.

No bridge. No second language.

## 1:54–2:14 · The team

*Back in Tide Canvas. Click a card: Layer 5,027. Click Focus. The status bar reads No selection.*

That's a bug. Here's my whole report.

*Typed to a coding agent: "Fix the bug I just showed you."*

*`rouge ui history`: you · click layer-5027; you · click focus; selection: Layer 5,027 → No selection.*

Rouge records what I did and what changed, and my coding agent can read it.

*The exported steps with an expectation. FAIL. One line struck out: `selection.set(0);`. PASS. The same two clicks in the fixed app; the selection stays.*

It replays my clicks, writes the failing test, and fixes it.

That's how a small team takes on a big idea.

## 2:14–2:42 · Aim higher

*The chart returns: the ceiling, Rouge in the upper right, the small idea beside React.*

For years, the question was: what can we build with the tools we have?

*The ceiling breaks apart and drifts away. The idea brightens and climbs to Rouge. The guitar comes back, muted, under the score.*

Ask a better one. What would you build if nothing were out of reach?

*The point keeps climbing and the chart falls away. The three apps rise past it, each larger than the last, all running.*

You, your team, your company: you're capable of more than your tools have let you believe.

*Aoraki again, dark, then developing toward dawn. The point comes to rest above the summit. The guitar opens up and climbs.*

Don't ship the same software sooner. Build the software you thought you couldn't.

*The music resolves.*

Aim higher.

*Hold: Rouge. Aim higher. The ContextBridge mark and wordmark. github.com/jcarver989/rouge.*
