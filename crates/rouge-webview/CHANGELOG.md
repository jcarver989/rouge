# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.13.1](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.13.0...rouge-webview-v0.13.1) - 2026-12-31

### Fixed

- restore mobile editing and keep web previews within their bounds ([#88](https://github.com/jcarver989/rouge/pull/88))

## [0.13.0](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.12.2...rouge-webview-v0.13.0) - 2026-12-23

### Added

- *(webview)* add video playback on macOS and the web
- *(webview)* expose page geometry, focus and crosshair controls
- *(webview)* support sandbox messaging and expose connection state

### Fixed

- *(webview)* hide embedded surfaces behind split view overlays
- *(webview)* hide embedded pages behind modal dialogs

### Other

- Update repo docs
- address Clippy warnings in text, widgets and webview

## [0.12.2](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.12.1...rouge-webview-v0.12.2) - 2026-12-12

### Other

- settle Rouge tests with run_until_idle instead of timed waits ([fb0d111](https://github.com/jcarver989/rouge/commit/fb0d11175fafd210b2156c4579cd4110d535a771))

## [0.12.1](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.12.0...rouge-webview-v0.12.1) - 2026-12-09

### Other

- updated the following local packages: rouge-core

## [0.12.0](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.11.1...rouge-webview-v0.12.0) - 2026-12-09

### Added

- *(widgets)* [**breaking**] Give boards the web card's header, footer and full screen ([#67](https://github.com/jcarver989/rouge/pull/67))

## [0.11.1](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.11.0...rouge-webview-v0.11.1) - 2026-12-09

### Other

- *(examples)* Replace the component gallery with the catalogue

## [0.11.0](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.10.6...rouge-webview-v0.11.0) - 2026-12-08

### Added

- *(widgets)* Position overlays and moving controls with anchors

### Other

- Describe demand-driven compositing and virtual lists

## [0.10.6](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.10.5...rouge-webview-v0.10.6) - 2026-12-05

### Other

- updated the following local packages: rouge-core

## [0.10.5](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.10.4...rouge-webview-v0.10.5) - 2026-12-05

### Other

- updated the following local packages: rouge-core

## [0.10.4](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.10.3...rouge-webview-v0.10.4) - 2026-12-05

### Other

- *(rouge)* Adopt the reactive runtime test attribute

## [0.10.3](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.10.2...rouge-webview-v0.10.3) - 2026-12-05

### Other

- updated the following local packages: rouge-core

## [0.10.2](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.10.1...rouge-webview-v0.10.2) - 2026-12-04

### Other

- updated the following local packages: rouge-core

## [0.10.1](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.10.0...rouge-webview-v0.10.1) - 2026-12-04

### Added

- Component workbench for stories (rouge-stories) ([#45](https://github.com/jcarver989/rouge/pull/45))

### Other

- Describe live sessions, the rouge command and script storage
- Describe fonts, emoji and the emoji-font feature

## [0.10.0](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.9.1...rouge-webview-v0.10.0) - 2026-12-04

### Fixed

- *(rouge-render)* [**breaking**] Evict the glyph atlas when it fills up and draw color emoji ([#35](https://github.com/jcarver989/rouge/pull/35))

### Other

- Describe app updates

## [0.9.1](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.9.0...rouge-webview-v0.9.1) - 2026-12-01

### Other

- *(release)* Version each crate independently

## [0.8.0](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.7.0...rouge-webview-v0.8.0) - 2026-11-30

### Added

- *(widgets)* add a pannable web artboard canvas
- *(webview)* [**breaking**] support isolated content scripts

### Fixed

- *(framer)* package the Android WebView bridge from rouge-webview

### Other

- consolidate integration binaries by crate
- *(design)* rewrite design.md as an architectural RFC

### Added

- *(webview)* a page's `content_script` runs in an isolated world that shares the document but not the page's globals, and talks to the app over `on_script_message` and `post_to_script`; engines without isolated worlds show the page without it, which `WebPage::has_content_script()` reports

## [0.7.0](https://github.com/jcarver989/rouge/compare/rouge-webview-v0.6.0...rouge-webview-v0.7.0) - 2026-11-28

### Added

- *(webview)* fade a page with page_opacity
- *(webview)* add exclusive web views and pages laid out at a fixed size
- *(webview)* embed system web views placed by layout
- support host-styled widgets, optional grammars, and web size budgets
- *(framer)* [**breaking**] stop generating PUBLISHING.md
- *(framer)* add Rouge app publishing preset
- *(web)* fall back to WebGL2 when WebGPU is unavailable

### Fixed

- *(ci)* install WebKitGTK and run webview platform tests under nextest

### Other

- *(webview)* describe web views, their engines and their limits
- describe the mobile hosts, the editor contract and accessible text editing
- describe accessibility support and remaining platform gaps
- migrate workspace tasks from Just to Mise
- describe mobile preview publishing and store promotion
- show and describe the mobile widgets
- describe adaptive widgets and the updated design system
- unify example launch commands and namespace Just recipes
- describe Android support and the platform traits
- prepare crates for publishing to crates.io
- *(widgets)* fold rouge-picker into rouge-widgets
- relicense under MIT and add crate publishing metadata
- remove cross-crate development dependency cycles
- add a README
