use rouge_core::testing::{TestResult, TestUi, assert_near};
use rouge_core::{Color, Styled, UiPalette, div, view};
use rouge_reactive::{Signal, signal};
use rouge_widgets::testing::component_test;
use rouge_widgets::tokens::COLUMN_WIDTH;
use rouge_widgets::{IconName, PickerItem, column_browser};

#[rouge_core::test]
fn branches_open_columns_tint_ancestors_and_update_on_click() -> TestResult {
    let (mut ui, path, _) = Browser::at(["music", "jazz", "blue-train"]).build();
    ui.run(SETTLE);
    for d in 0..3 {
        let c = ui.rect_of(&format!("browser-column-{d}"))?;
        assert_eq!(
            (c.origin.x, c.size.width),
            (d as f32 * COLUMN_WIDTH, COLUMN_WIDTH)
        );
    }
    assert_eq!(ui.rect_of("browser")?.size.width, 3.0 * COLUMN_WIDTH);
    assert!(ui.rect_of("browser-column-3").is_err() && ui.text_bounds("Records").is_some());
    let palette = UiPalette::default().map(Color::from);
    let (tint, accent) = (
        palette.accent_tint.over(Color::WHITE).to_rgba8(),
        palette.accent.to_rgba8(),
    );
    for (row, fill) in [("music", tint), ("jazz", tint), ("blue-train", accent)] {
        let r = ui.rect_of(row)?;
        assert_near(
            ui.pixel(r.origin.x as u32 + 4, r.center().y as u32)?,
            fill,
            row,
        );
    }
    path.set(vec!["music".to_owned()]);
    ui.run(MIDWAY);
    assert!(ui.bounds_of("browser-column-2").is_none());
    assert_eq!(ui.rect_of("browser")?.size.width, 2.0 * COLUMN_WIDTH);
    for d in 0..2 {
        let c = ui.visible_rect_of(&format!("browser-column-{d}"))?;
        assert_eq!(
            (c.origin.x, c.size.width),
            (d as f32 * COLUMN_WIDTH, COLUMN_WIDTH)
        );
    }
    ui.click_on("films")?;
    ui.run(SETTLE);
    assert!(path.get() == ["films"] && ui.text_bounds("Nothing here yet").is_some());
    ui.click_on("notes")?;
    ui.run(SETTLE);
    assert!(
        ui.rect_of("browser-column-1").is_err()
            && ui.rect_of("browser")?.size.width == COLUMN_WIDTH
    );
    ui.click_on("rock").ok();
    assert_eq!(path.get(), ["notes"]);
    Ok(())
}

#[rouge_core::test]
fn keyboard_walks_levels_skips_disabled_and_avoids_layout_on_siblings() -> TestResult {
    let (mut ui, path, _) = Browser::at(["music"]).build();
    ui.click_on("music")?;
    for (key, want) in [("right", "music/jazz"), ("down", "music/late-night")] {
        ui.press(key);
        assert_eq!(path.get().join("/"), want, "{key}");
    }
    let (_, work) = ui.measure(|ui| ui.press("down"))?;
    assert_eq!(path.get(), ["music", "first-light"]);
    work.at_most(&[("layouts", 0), ("elements_created", 0)])?;
    for (key, want) in [
        ("down", "music/first-light"),
        ("home", "music/jazz"),
        ("end", "music/first-light"),
        ("left", "music"),
        ("down", "films"),
        ("right", "films"),
        ("up", "music"),
        ("left", ""),
        ("down", "music"),
    ] {
        ui.press(key);
        assert_eq!(path.get().join("/"), want, "{key}");
    }
    Ok(())
}

#[rouge_core::test]
fn changing_limit_slides_columns_without_rebuilding_and_returns_on_step_up() -> TestResult {
    let (mut ui, path, limit) = Browser::at(["music", "jazz", "blue-train"]).build();
    ui.run(SETTLE);
    let ((), work) = ui.measure(|ui| {
        limit.set(2);
        ui.run(SETTLE);
    })?;
    work.at_most(&[("elements_created", 0)])?;
    assert_eq!(ui.rect_of("browser")?.size.width, 2.0 * COLUMN_WIDTH);
    assert_eq!(ui.visible_rect_of("browser-column-0")?.size.width, 0.0);
    assert_eq!(ui.visible_rect_of("browser-column-1")?.origin.x, 0.0);
    assert_eq!(
        ui.visible_rect_of("browser-column-2")?.origin.x,
        COLUMN_WIDTH
    );
    path.set(vec!["music".to_owned()]);
    ui.run(SETTLE);
    assert_eq!(ui.visible_rect_of("browser-column-0")?.origin.x, 0.0);
    assert_eq!(
        ui.visible_rect_of("browser-column-1")?.origin.x,
        COLUMN_WIDTH
    );
    Ok(())
}

#[rouge_core::test]
fn compact_mode_fills_flex_parent_and_slides_back_through_levels() -> TestResult {
    let (mut ui, path, _) = Browser::at(["music", "jazz"]).compact().build();
    ui.run(SETTLE);
    let shown = ui.visible_rect_of("browser-column-2")?;
    assert_eq!((shown.origin.x, shown.size.width), (0.0, NARROW));
    ui.click_on("browser-back-2")?;
    assert_eq!(path.get(), ["music"]);
    ui.run(MIDWAY);
    let (arriving, leaving) = (
        ui.visible_rect_of("browser-column-1")?,
        ui.visible_rect_of("browser-column-2")?,
    );
    assert!(arriving.size.width > 0.0 && leaving.size.width > 0.0);
    assert_eq!(arriving.max().x, leaving.origin.x);
    assert_eq!(arriving.size.width + leaving.size.width, NARROW);
    ui.run(SETTLE);
    assert!(ui.bounds_of("browser-column-2").is_none());
    assert_eq!(ui.visible_rect_of("browser-column-1")?.size.width, NARROW);
    ui.click_on("browser-back-1")?;
    ui.run(SETTLE);
    assert!(path.get().is_empty() && ui.rect_of("browser-back-0").is_err());
    Ok(())
}

struct Browser {
    path: Vec<&'static str>,
    compact: bool,
}

impl Browser {
    fn at<const N: usize>(path: [&'static str; N]) -> Self {
        Self {
            path: path.to_vec(),
            compact: false,
        }
    }

    fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    fn build(self) -> (TestUi, Signal<Vec<String>>, Signal<usize>) {
        let width = if self.compact {
            NARROW
        } else {
            4.0 * COLUMN_WIDTH
        };
        let (ui, (path, limit)) = component_test()
            .size(width, HEIGHT)
            .clear(Color::WHITE)
            .build_with(move || {
                let path = signal(self.path.into_iter().map(str::to_owned).collect::<Vec<_>>());
                let limit = signal(if self.compact { 1 } else { 3 });
                let browser = view! {
                    <column_browser path items=library max_columns=limit on_select={move |n| path.set(n)}
                         test_id="browser" h_full/>
                };
                let root = if self.compact {
                    view! { <div flex size_full><div flex flex_1>{browser}</div></div> }
                } else {
                    view! { <div size_full>{browser}</div> }
                };
                (root, (path, limit))
            });
        (ui, path, limit)
    }
}

fn library(parent: Option<&str>) -> Vec<PickerItem> {
    let shelf = |id: &str| PickerItem::new(id, id).icon(IconName::Folder).branch(true);
    let record = |id: &str| PickerItem::new(id, id).group("Records");
    match parent {
        None => vec![
            shelf("music"),
            shelf("films"),
            PickerItem::new("notes", "notes"),
        ],
        Some("music") => vec![
            shelf("jazz"),
            shelf("rock").disabled(true),
            record("late-night"),
            record("first-light"),
        ],
        Some("jazz") => vec![record("blue-train"), record("kind-of-blue")],
        _ => Vec::new(),
    }
}

const SETTLE: f64 = 1.0;
const MIDWAY: f64 = 0.05;
const HEIGHT: f32 = 320.0;
const NARROW: f32 = 320.0;
