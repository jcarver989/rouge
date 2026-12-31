# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.19.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.18.0...rouge-widgets-v0.19.0) - 2026-12-31

### Added

- *(widgets)* reserve space for bottom overlays in transcripts
- *(widgets)* add retained tile layouts and liquid glass panels
- *(widgets)* animate composer glass tint on focus

### Fixed

- restore mobile editing and keep web previews within their bounds ([#88](https://github.com/jcarver989/rouge/pull/88))

### Other

- *(widgets)* generate the shared component builders
- *(widgets)* generate the composer and code editor builders
- *(widgets)* generate the list and data builders
- *(widgets)* generate the display and feedback builders
- *(widgets)* generate the navigation and bar builders
- *(widgets)* generate the form field builders
- *(widgets)* generate the badge, chip and number field builders

## [0.18.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.17.0...rouge-widgets-v0.18.0) - 2026-12-23

### Added

- *(widgets)* complete unprefixed words and report link hovers
- *(widgets)* rank emoji by usage in the picker and composer
- *(widgets)* align list and tree rows with custom leading views
- *(widgets)* retarget list selection without queuing animations
- *(widgets)* add keyboard shortcuts to split pane navigation
- *(menu)* show reasons for disabled menu items
- *(widgets)* add a copy-link menu to rendered Markdown
- *(text)* show tooltips for inline images and Markdown shortcodes
- *(text)* render inline images and edit Markdown shortcodes as atoms
- *(widgets)* add a reusable display options popover
- *(widgets)* support reactive detail text in segmented controls
- *(widgets)* support custom emoji in pickers and leading views in chips
- *(widgets)* expose composer fields and separate transcript read and follow state
- *(webview)* add video playback on macOS and the web
- *(markdown)* parse rich text on paste and edit fenced code blocks
- *(haptics)* add mobile feedback to shared controls
- *(widgets)* use Lato as the default UI font
- *(webview)* expose page geometry, focus and crosshair controls
- *(webview)* support sandbox messaging and expose connection state
- *(widgets)* accept a virtual list handle on transcripts
- make sleep follow the TestUi clock by default

### Fixed

- *(widgets)* prioritize direct emoji matches over fuzzy results
- *(focus)* respect the active focus scope on view activation
- *(input)* let touch drags yield to scrolling until armed
- *(menu)* preserve focus when clicking disabled items
- *(webview)* hide embedded surfaces behind split view overlays
- *(widgets)* fit expanded image attachments within the window
- *(widgets)* improve contrast for selected chips with glyphs
- *(widgets)* limit emoji picker and completion results to Emoji 17
- *(text)* prefer Apple Color Emoji on macOS and Apple browsers
- *(text)* refine reading typography and glyph snapping at fractional scales
- *(widgets)* focus search when the emoji picker opens
- *(webview)* hide embedded pages behind modal dialogs
- *(widgets)* add a fallback font for missing code glyphs
- *(widgets)* let the composer delete its last formatted block
- *(widgets)* use theme colors for tooltip backgrounds and text
- keep the path to the open item highlighted in tree rows
- allow typing in web modals while blocking shortcuts behind them
- constrain virtual lists to a single scroll axis

### Other

- *(widgets)* address Clippy warnings in emoji search and ripples
- Update repo docs
- address Clippy warnings in text, widgets and webview

## [0.17.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.16.2...rouge-widgets-v0.17.0) - 2026-12-12

### Added

- show avatar pictures in chat ([01168a2](https://github.com/jcarver989/rouge/commit/01168a26205dbe466347a1360e3e7338b3de906b))
- attach files to messages in channel chat ([4d7422e](https://github.com/jcarver989/rouge/commit/4d7422e8009d786391100141cf639f59c53e1569))
- link to agent sessions with ! and show the ones a channel agent starts ([01891a2](https://github.com/jcarver989/rouge/commit/01891a27fbaa26318567d277c14ba41288e18653))
- show artifact variations one at a time and compare them in full screen ([7f66864](https://github.com/jcarver989/rouge/commit/7f66864b55753e3320e00770bff149a66f6ab5ac))
- navigate channels in Miller columns, with a breadcrumb header and Cmd-K ([4862359](https://github.com/jcarver989/rouge/commit/4862359d807587d07bfc328dba879e4553b34cf5))
- trim the message action bar to three reactions, a picker and a More menu ([8f9f401](https://github.com/jcarver989/rouge/commit/8f9f401dcc91490483dafea707dcb0387bf00c3a))

### Fixed

- cover column browser and shimmer in the workbench and address pedantic lints
- match composer type to messages and keep type and spacing on the 4px grid ([f2b0578](https://github.com/jcarver989/rouge/commit/f2b0578fe08a48c570a630da16b2ec212e49e824))
- keep workspace lists and desktop interactions stable during sync ([46b757d](https://github.com/jcarver989/rouge/commit/46b757d3a99bc869f1b5a9e047440d8395887ebc))
- put Cancel and Save in place of the send arrow when editing a message ([ed0a86e](https://github.com/jcarver989/rouge/commit/ed0a86eacb4e95e58a05d6295ca5da574d0ba98d))

### Other

- settle Rouge tests with run_until_idle instead of timed waits ([fb0d111](https://github.com/jcarver989/rouge/commit/fb0d11175fafd210b2156c4579cd4110d535a771))

## [0.16.2](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.16.1...rouge-widgets-v0.16.2) - 2026-12-09

### Other

- updated the following local packages: rouge-core, rouge-webview

## [0.16.1](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.16.0...rouge-widgets-v0.16.1) - 2026-12-09

### Added

- *(widgets)* Let a composer take focus and edit the last message ([#69](https://github.com/jcarver989/rouge/pull/69))

## [0.16.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.15.0...rouge-widgets-v0.16.0) - 2026-12-09

### Added

- *(widgets)* [**breaking**] Give boards the web card's header, footer and full screen ([#67](https://github.com/jcarver989/rouge/pull/67))

### Other

- *(core)* [**breaking**] Resolve colours against the ground they sit on ([#68](https://github.com/jcarver989/rouge/pull/68))

## [0.15.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.14.0...rouge-widgets-v0.15.0) - 2026-12-09

### Added

- *(widgets)* Open side panes with a moving water edge
- *(widgets)* Adopt Aptos water materials and interactions
- *(widgets)* Add Aptos typography and palette-aware syntax highlighting
- *(widgets)* Add autofocus to text_input and search_field ([#64](https://github.com/jcarver989/rouge/pull/64))

### Other

- *(examples)* Replace the component gallery with the catalogue

## [0.14.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.13.3...rouge-widgets-v0.14.0) - 2026-12-08

### Added

- *(core)* [**breaking**] add content insets to virtual_list ([#59](https://github.com/jcarver989/rouge/pull/59))
- *(widgets)* Position overlays and moving controls with anchors

### Fixed

- *(widgets)* Bundle Inter italic faces so emphasis renders in true italic ([#62](https://github.com/jcarver989/rouge/pull/62))
- *(core)* Detect Apple keyboards at runtime so Mac shortcuts work on the web ([#60](https://github.com/jcarver989/rouge/pull/60))
- *(widgets)* Keep action bar children mounted across docking changes

### Other

- Describe demand-driven compositing and virtual lists
- *(widgets)* Use scroll handles and keyed virtual sources
- *(widgets)* Share control styling, metadata and slots

## [0.13.3](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.13.2...rouge-widgets-v0.13.3) - 2026-12-05

### Fixed

- *(widgets)* Name popover triggers and report whether they are open ([#54](https://github.com/jcarver989/rouge/pull/54))

## [0.13.2](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.13.1...rouge-widgets-v0.13.2) - 2026-12-05

### Other

- updated the following local packages: rouge-core, rouge-webview

## [0.13.1](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.13.0...rouge-widgets-v0.13.1) - 2026-12-05

### Other

- updated the following local packages: rouge-core, rouge-webview

## [0.13.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.12.0...rouge-widgets-v0.13.0) - 2026-12-05

### Added

- *(widgets)* Animate sending a composer draft
- *(widgets)* [**breaking**] Adapt controls and split panes to their container

### Fixed

- *(widgets)* Virtualize the emoji picker grid

### Other

- *(rouge)* Adopt the reactive runtime test attribute

## [0.12.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.11.1...rouge-widgets-v0.12.0) - 2026-12-05

### Added

- *(widgets)* Let a host provide its own type scale
- *(widgets)* Add Sun and Moon icons

## [0.11.1](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.11.0...rouge-widgets-v0.11.1) - 2026-12-04

### Other

- Rich text composer: formatting stored as marks, sent as Markdown ([#48](https://github.com/jcarver989/rouge/pull/48))

## [0.11.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.10.0...rouge-widgets-v0.11.0) - 2026-12-04

### Added

- Opt-in bundled emoji font so emoji draw on the web
- [**breaking**] Font roles and an opt-out of system fonts in TextSystem
- Component workbench for stories (rouge-stories) ([#45](https://github.com/jcarver989/rouge/pull/45))

### Other

- Describe live sessions, the rouge command and script storage
- Describe fonts, emoji and the emoji-font feature

## [0.10.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.9.1...rouge-widgets-v0.10.0) - 2026-12-04

### Added

- [**breaking**] Build effect pipelines at startup and catch pipelines built mid-frame ([#37](https://github.com/jcarver989/rouge/pull/37))

### Fixed

- *(rouge-render)* [**breaking**] Evict the glyph atlas when it fills up and draw color emoji ([#35](https://github.com/jcarver989/rouge/pull/35))

### Other

- Describe app updates

## [0.9.1](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.9.0...rouge-widgets-v0.9.1) - 2026-12-01

### Other

- *(release)* Version each crate independently

## [0.8.3](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.8.2...rouge-widgets-v0.8.3) - 2026-12-01

### Fixed

- *(rouge-core)* Editing and scrolling bugs

## [0.8.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.7.0...rouge-widgets-v0.8.0) - 2026-11-30

### Added

- *(widgets)* add a code editor widget
- *(widgets)* present a web card full screen from outside the card
- *(widgets)* let callers drive a board's camera, reveal and selection
- *(widgets)* [**breaking**] add controlled sortable lists with custom grips
- *(core)* [**breaking**] distinguish canceled drags from drops
- *(widgets)* add a pannable web artboard canvas
- *(widgets)* [**breaking**] let full-screen web cards leave room for a dock

### Fixed

- *(ci)* restore sortable grip roles and sync framer test-ci source

### Other

- consolidate integration binaries by crate
- *(design)* rewrite design.md as an architectural RFC

### Added

- *(widgets)* `WebCard::bottom_dock` leaves the composer dock uncovered and in reach while a page is full screen
- *(widgets)* `WebCard::footer` adds a bar below the page, and `WebCard::awake` keeps it interactive without focus
- *(widgets)* `board(artboards)` lays out web pages on a canvas that pans, zooms and fits

## [0.7.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.6.0...rouge-widgets-v0.7.0) - 2026-11-28

### Added

- *(widgets)* grow a full-screen web_card as a container transform
- *(widgets)* open a web_card's page full screen
- *(widgets)* place popovers clear of occluded regions
- *(widgets)* add web_card behind the webview feature

### Other

- *(webview)* describe web views, their engines and their limits

## [0.6.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.5.0...rouge-widgets-v0.6.0) - 2026-11-25

### Added

- *(widgets)* handle overlay collisions at window edges
- support host-styled widgets, optional grammars, and web size budgets

### Fixed

- *(ci)* resolve Clippy warning in popover test

## [0.4.1](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.4.0...rouge-widgets-v0.4.1) - 2026-11-24

### Fixed

- Make popover not wrap

## [0.4.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.3.0...rouge-widgets-v0.4.0) - 2026-11-23

### Added

- *(widgets)* pass input hints from text_input to the platform keyboard
- *(widgets)* drive transcript and data table rows from keyed list order
- *(widgets)* label window chrome and announce dialogs and status
- *(widgets)* expose range values and share accessible step actions
- *(widgets)* expose roles and selection state for choices and collections
- *(widgets)* give editable controls explicit and inherited field names

### Other

- describe the mobile hosts, the editor contract and accessible text editing
- *(core)* key virtual list rows by model identity without enumerating keys
- describe accessibility support and remaining platform gaps

## [0.3.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.2.0...rouge-widgets-v0.3.0) - 2026-11-21

### Added

- *(framer)* [**breaking**] stop generating PUBLISHING.md
- *(widgets)* snap the picker highlight to a hovered row
- *(widgets)* adapt toasts and side panels to handhelds
- *(widgets)* add mobile navigation, lists, pickers and bottom chrome
- *(widgets)* size controls for touch and open context menus by long press
- *(widgets)* [**breaking**] add a Stop control for busy composers
- *(framer)* add Rouge app publishing preset

### Fixed

- *(widgets)* show Stop only when the composer can cancel

### Other

- migrate workspace tasks from Just to Mise
- describe mobile preview publishing and store promotion
- *(widgets)* replace the spinner helpers with one Spinner view
- show and describe the mobile widgets
- *(widgets)* share drag and overlay helpers

## [0.2.0](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.1.2...rouge-widgets-v0.2.0) - 2026-11-19

### Added

- *(widgets)* add a circular progress indicator
- *(widgets)* let inline editors start in editing mode
- *(widgets)* [**breaking**] allow custom picker footers with keyboard hints
- *(widgets)* add trailing content and icon-only list row actions
- *(widgets)* support labels and badges in segments
- *(widgets)* add hold-to-confirm icon buttons
- *(widgets)* add reactive grid placement and centered reading cells
- *(web)* fall back to WebGL2 when WebGPU is unavailable
- *(widgets)* add streaming transcripts and a message composer
- *(widgets)* add avatars, badges, breadcrumbs, and toasts
- *(widgets)* add virtualized data tables and reorderable lists
- *(widgets)* add validated fields and number, tag, and code inputs
- *(widgets)* add mobile tabs, pull to refresh, and animated indicators
- *(widgets)* [**breaking**] add responsive sheets and richer control interactions
- *(widgets)* add spacing and motion tokens, grid helpers, and materials

### Fixed

- *(widgets)* clip long current breadcrumb labels
- *(widgets)* align Markdown blocks and scrollbar thumbs to the spacing grid
- *(widgets)* restore missing arc commands in icon paths

### Other

- describe adaptive widgets and the updated design system
- unify example launch commands and namespace Just recipes
- *(widgets)* enforce spacing tokens and cover grid alignment
- describe Android support and the platform traits

## [0.1.2](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.1.1...rouge-widgets-v0.1.2) - 2026-11-18

### Other

- Merge pull request #5 from jcarver989/ci/install-fontconfig

## [0.1.1](https://github.com/jcarver989/rouge/compare/rouge-widgets-v0.1.0...rouge-widgets-v0.1.1) - 2026-11-18

### Added

- *(widgets)* make Markdown text selectable and copyable

### Fixed

- *(widgets)* keep rendered and copied Markdown text in sync
- *(core)* bind virtual selections to their list and pointer gesture
