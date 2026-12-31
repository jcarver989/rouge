# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.23.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.22.0...rouge-core-v0.23.0) - 2026-12-31

### Added

- *(macros)* generate widget builders from structs

### Fixed

- restore mobile editing and keep web previews within their bounds ([#88](https://github.com/jcarver989/rouge/pull/88))
- *(core)* skip hidden root hosts when routing unfocused keys
- *(input)* release interrupted pans and isolate trackpad scrolling
- *(core)* preserve style precedence across reactive updates

### Other

- *(input)* capture drag cancellation and touch journal behavior

## [0.22.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.21.0...rouge-core-v0.22.0) - 2026-12-23

### Added

- *(widgets)* align list and tree rows with custom leading views
- *(menu)* show reasons for disabled menu items
- *(text)* show tooltips for inline images and Markdown shortcodes
- *(text)* render inline images and edit Markdown shortcodes as atoms
- *(markdown)* parse rich text on paste and edit fenced code blocks
- *(haptics)* add mobile feedback to shared controls
- *(locale)* format dates and times using platform preferences
- *(core)* capture and restore scroll offsets within virtual rows
- make sleep follow the TestUi clock by default

### Fixed

- *(focus)* respect the active focus scope on view activation
- *(web)* draw missing Unicode symbols with browser fonts
- *(text)* disable font hinting on Macs, including in browsers
- *(input)* let touch drags yield to scrolling until armed
- *(webview)* hide embedded surfaces behind split view overlays
- *(text)* prefer Apple Color Emoji on macOS and Apple browsers
- *(text)* refine reading typography and glyph snapping at fractional scales
- *(webview)* hide embedded pages behind modal dialogs
- allow typing in web modals while blocking shortcuts behind them
- keep the picker highlight within one row under rapid arrow keys
- position text inputs above the mobile browser keyboard
- support redirects that replace the current browser history entry
- constrain virtual lists to a single scroll axis

### Other

- *(web)* animate scenes in an optional compositor worker
- Update repo docs
- address Clippy warnings in text, widgets and webview
- *(locale)* replace Chrono with Jiff for date and time handling

## [0.21.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.20.1...rouge-core-v0.21.0) - 2026-12-12

### Added

- attach files to messages in channel chat ([4d7422e](https://github.com/jcarver989/rouge/commit/4d7422e8009d786391100141cf639f59c53e1569))
- link to agent sessions with ! and show the ones a channel agent starts ([01891a2](https://github.com/jcarver989/rouge/commit/01891a27fbaa26318567d277c14ba41288e18653))
- show artifact variations one at a time and compare them in full screen ([7f66864](https://github.com/jcarver989/rouge/commit/7f66864b55753e3320e00770bff149a66f6ab5ac))

### Fixed

- cover column browser and shimmer in the workbench and address pedantic lints
- keep workspace lists and desktop interactions stable during sync ([46b757d](https://github.com/jcarver989/rouge/commit/46b757d3a99bc869f1b5a9e047440d8395887ebc))
- stop the web app crashing when it opens an agent session's files ([4787cd7](https://github.com/jcarver989/rouge/commit/4787cd7967b4194b82bca305f11bd38ad1c412ab))

### Other

- make mise run verify about 7x faster ([31864bf](https://github.com/jcarver989/rouge/commit/31864bfc7cac8188ed9e60e91258e616615fe049))
- settle Rouge tests with run_until_idle instead of timed waits ([fb0d111](https://github.com/jcarver989/rouge/commit/fb0d11175fafd210b2156c4579cd4110d535a771))

## [0.20.1](https://github.com/jcarver989/rouge/compare/rouge-core-v0.20.0...rouge-core-v0.20.1) - 2026-12-09

### Fixed

- *(core)* Let autofocus wait for a hidden ancestor to show ([#74](https://github.com/jcarver989/rouge/pull/74))

### Other

- Shorten CI with optimised test dependencies and merged jobs ([#71](https://github.com/jcarver989/rouge/pull/71))

## [0.20.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.19.0...rouge-core-v0.20.0) - 2026-12-09

### Other

- *(core)* [**breaking**] Resolve colours against the ground they sit on ([#68](https://github.com/jcarver989/rouge/pull/68))

## [0.19.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.18.0...rouge-core-v0.19.0) - 2026-12-09

### Added

- *(theme)* Add Aptos schemes and paint-time accent foregrounds
- *(core)* Drive shader clocks and layout edges with motion

### Fixed

- *(core)* Account for clipping and opacity in outlines
- *(core)* Accept and validate shortcut chords in UI scripts

### Other

- *(examples)* Replace the component gallery with the catalogue

## [0.18.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.17.0...rouge-core-v0.18.0) - 2026-12-08

### Added

- *(core)* [**breaking**] add content insets to virtual_list ([#59](https://github.com/jcarver989/rouge/pull/59))
- *(rouge)* Desktop notifications ([#63](https://github.com/jcarver989/rouge/pull/63))
- *(core)* Fence scroll observers and preserve virtual row identity
- *(core)* Sample anchors and motion on demand

### Fixed

- *(core)* Detect Apple keyboards at runtime so Mac shortcuts work on the web ([#60](https://github.com/jcarver989/rouge/pull/60))
- *(core)* Sequence compositor credit and defer resizes during handoff

### Other

- Describe demand-driven compositing and virtual lists
- *(core)* Promote posed elements only while they need a layer
- *(core)* Retain compositor plans and reuse painted segments
- *(core)* Replicate layer state and animation tracks at change granularity

## [0.17.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.16.0...rouge-core-v0.17.0) - 2026-12-05

### Fixed

- *(render)* Pace web frames with the browser

## [0.16.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.15.0...rouge-core-v0.16.0) - 2026-12-05

### Other

- *(core)* Trim view tests that repeat compositor and fragment coverage
- *(core)* Move scroll gesture tests to scroll_test and merge repaint tests
- *(core)* Use TestUi lookups and image helpers
- *(core)* Share editable fixtures and merge IME undo coverage
- *(core)* Check compositor-only work with a shared budget
- *(core)* Shorten compositor stage assertions
- *(core)* Remove control-flow tests the fragment tests cover
- *(core)* Add shared helpers to the integration test common module
- *(core)* Share text hit scoring between selection and editing
- *(core)* Walk element subtrees with one shared helper
- *(core)* Hold window state on WindowHandle and trim Ui pass-throughs
- *(core)* Drop unused text listener modifiers and row offset requests

## [0.15.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.14.0...rouge-core-v0.15.0) - 2026-12-05

### Added

- *(core)* [**breaking**] Make responsive layout and overlays container-aware

### Other

- *(rouge)* Adopt the reactive runtime test attribute
- *(core)* Use the reactive runtime test attribute
- *(core)* Share the field and document editing builder

## [0.14.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.13.0...rouge-core-v0.14.0) - 2026-12-05

### Added

- *(core)* Let an app choose its appearance with appearance_mode

### Fixed

- *(core)* Hint glyphs drawn below twice device scale

## [0.13.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.12.0...rouge-core-v0.13.0) - 2026-12-04

### Other

- Rich text composer: formatting stored as marks, sent as Markdown ([#48](https://github.com/jcarver989/rouge/pull/48))

## [0.12.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.11.0...rouge-core-v0.12.0) - 2026-12-04

### Added

- *(core)* [**breaking**] Resumable steps, an inspect step and a journal of turns
- *(core)* Tell motion apart from change in an OutlineDiff
- *(core)* Print a Chord as it is written in a press step
- *(core)* Capture a window's frame from the compositor
- [**breaking**] Font roles and an opt-out of system fonts in TextSystem
- Component workbench for stories (rouge-stories) ([#45](https://github.com/jcarver989/rouge/pull/45))

### Other

- Describe live sessions, the rouge command and script storage
- Describe fonts, emoji and the emoji-font feature

## [0.11.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.10.0...rouge-core-v0.11.0) - 2026-12-04

### Other

- [**breaking**] Upgrade parley, taffy, muda, GTK bindings, RustCrypto, syn and linkify ([#41](https://github.com/jcarver989/rouge/pull/41))

## [0.10.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.9.1...rouge-core-v0.10.0) - 2026-12-04

### Added

- *(rouge-render)* [**breaking**] Hand off resize frames through a presenter
- *(rouge-core)* Pace frames using measured encode time
- *(rouge-core)* [**breaking**] Wake the compositor to free expired caches and trim on request
- *(rouge-core)* [**breaking**] Start in the system appearance and follow it with the root theme
- [**breaking**] Build effect pipelines at startup and catch pipelines built mid-frame ([#37](https://github.com/jcarver989/rouge/pull/37))

### Fixed

- *(rouge-core)* [**breaking**] Commit window geometry with its layout
- *(rouge-render)* [**breaking**] Evict the glyph atlas when it fills up and draw color emoji ([#35](https://github.com/jcarver989/rouge/pull/35))

### Other

- *(rouge-core)* Gate the spawned task instead of racing a 1ms sleep
- Describe app updates

## [0.9.1](https://github.com/jcarver989/rouge/compare/rouge-core-v0.9.0...rouge-core-v0.9.1) - 2026-12-01

### Other

- *(release)* Version each crate independently

## [0.8.3](https://github.com/jcarver989/rouge/compare/rouge-core-v0.8.2...rouge-core-v0.8.3) - 2026-12-01

### Fixed

- *(rouge-core)* Editing and scrolling bugs

## [0.8.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.7.0...rouge-core-v0.8.0) - 2026-11-30

### Added

- *(core)* page keys, no-wrap leaves and block-signal bindings for editable
- *(core)* pin virtual list rows and fix layers to a scroller's axis
- *(editor)* resync sessions with a Sync handshake and share a Peer test harness
- *(core)* report per-phase frame timings
- *(core)* count layout computations, visited bounds and painted elements
- *(core)* add a Room test harness for multi-replica UIs
- *(core)* bind editable to rouge-editor documents
- *(core)* add opt-in drag edge scrolling
- *(core)* [**breaking**] distinguish canceled drags from drops
- *(testing)* expose accessibility placeholders in TestUi
- *(core)* [**breaking**] coordinate keyboard focus with embedded pages
- *(core)* dispatch trackpad and ctrl-wheel pinch gestures

### Other

- consolidate integration binaries by crate
- *(core)* edit text through one engine over document offsets
- *(design)* rewrite design.md as an architectural RFC

### Added

- *(core)* `Div::on_pinch` hears trackpad and ctrl-wheel pinches (`Ui::pinch`), and `focus_scope_with` lets a focus scope's Tab cycle reach a tracked region outside it
- *(core)* [**breaking**] programmatic focus sends `WindowCommand::ClaimKeyboard` so a host can take the keyboard back from an embedded page
- *(testing)* `AccessNode::placeholder` reads what an empty text field shows

## [0.7.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.6.0...rouge-core-v0.7.0) - 2026-11-28

### Added

- *(core)* track window regions that rouge cannot draw over
- *(core)* read a motion with value() to drive layout on every frame
- *(core)* let tests wait for the ui to go idle
- *(core)* [**breaking**] report an element's frame and corners in its paint region

### Other

- *(webview)* describe web views, their engines and their limits
- *(core)* [**breaking**] cache the paint of each child of a large container
- *(text)* reuse fitting label layouts and skip undecorated spans
- *(core)* reconcile keyed fragment removals and reorders in bulk

## [0.6.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.5.0...rouge-core-v0.6.0) - 2026-11-25

### Added

- *(widgets)* handle overlay collisions at window edges
- support host-styled widgets, optional grammars, and web size budgets

### Fixed

- *(render)* snap shared row edges in device space

## [0.5.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.4.1...rouge-core-v0.5.0) - 2026-11-24

### Added

- *(text)* [**breaking**] truncate text with an ellipsis

### Fixed

- *(editor)* truncate a placeholder that outgrows its editor

## [0.4.1](https://github.com/jcarver989/rouge/compare/rouge-core-v0.4.0...rouge-core-v0.4.1) - 2026-11-24

### Added

- *(editor)* support styled spans in editable text

### Fixed

- *(editor)* preserve tabs in multiline input

## [0.4.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.3.0...rouge-core-v0.4.0) - 2026-11-23

### Added

- *(android)* run on a GameActivity host with IME text input and accessibility
- *(core)* expose editable text, caret and selection to assistive technology
- *(core)* expose the focused editor and atomic edit transactions
- *(testing)* query accessible nodes and dispatch assistive actions
- *(core)* project element semantics into incremental AccessKit updates

### Other

- describe the mobile hosts, the editor contract and accessible text editing
- *(core)* key virtual list rows by model identity without enumerating keys
- describe accessibility support and remaining platform gaps
- add AccessKit dependencies for tree consumers and native hosts

## [0.3.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.2.0...rouge-core-v0.3.0) - 2026-11-21

### Added

- *(framer)* [**breaking**] stop generating PUBLISHING.md
- *(core)* make layout_transition a reactive prop
- *(core)* expose the keyboard inset and the window scope
- *(framer)* add Rouge app publishing preset

### Other

- migrate workspace tasks from Just to Mise
- describe mobile preview publishing and store promotion
- show and describe the mobile widgets

## [0.2.0](https://github.com/jcarver989/rouge/compare/rouge-core-v0.1.2...rouge-core-v0.2.0) - 2026-11-19

### Added

- *(widgets)* add reactive grid placement and centered reading cells
- *(web)* fall back to WebGL2 when WebGPU is unavailable
- *(widgets)* [**breaking**] add responsive sheets and richer control interactions
- *(core)* support scrolling underlays in virtual lists
- *(core)* add grid column spans and named bounds inspection
- *(core)* [**breaking**] expose window presentation and improve touch gestures
- *(core)* map motion bindings and spring from release velocity
- *(core)* detach and reattach a window's render target

### Fixed

- *(rouge)* tighten the Android surface, JNI and packaging contracts

### Other

- describe adaptive widgets and the updated design system
- unify example launch commands and namespace Just recipes
- describe Android support and the platform traits

## [0.1.2](https://github.com/jcarver989/rouge/compare/rouge-core-v0.1.1...rouge-core-v0.1.2) - 2026-11-18

### Other

- Merge pull request #5 from jcarver989/ci/install-fontconfig

## [0.1.1](https://github.com/jcarver989/rouge/compare/rouge-core-v0.1.0...rouge-core-v0.1.1) - 2026-11-18

### Added

- *(core)* support text selection across virtual rows
- *(core)* report the renderer's memory from TestUi

### Fixed

- *(core)* bind virtual selections to their list and pointer gesture

### Other

- *(core)* cover rendering after shrinking and growing a window
