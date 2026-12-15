use rouge_core::testing::{TestError, TestResult, TestUi, assert_near};
use rouge_core::{Color, MenuItem, PointerButton, Styled, UiPalette, div, view};
use rouge_reactive::{Signal, memo, signal};
use rouge_widgets::testing::component_test;
use rouge_widgets::tokens::{COLUMN_WIDTH, ROW_HEIGHT};
use rouge_widgets::{IconName, PickerItem, column_browser};

#[rouge_core::test]
fn branches_open_columns_tint_ancestors_and_update_on_click() -> TestResult {
    let Built { mut ui, path, .. } = Browser::at(["music", "jazz", "blue-train"]).build();
    ui.run_until_idle()?;
    for d in 0..3 {
        let c = ui.rect_of(&format!("browser-column-{d}"))?;
        assert_eq!(
            (c.origin.x, c.size.width),
            (d as f32 * COLUMN_WIDTH, COLUMN_WIDTH)
        );
    }
    assert_eq!(ui.rect_of("browser")?.size.width, 3.0 * COLUMN_WIDTH);
    assert!(ui.rect_of("browser-column-3").is_err() && ui.text_bounds("Records").is_some());
    assert_eq!(
        ui.rect_of("films")?.origin.y - ui.rect_of("music")?.origin.y,
        ROW_HEIGHT,
        "rows stack a row apart, keeping each on the grid"
    );
    let accent = UiPalette::default().map(Color::from).accent.to_rgba8();
    for (row, fill) in [("music", tint()), ("jazz", tint()), ("blue-train", accent)] {
        assert_near(row_fill(&mut ui, row)?, fill, row);
    }
    path.set(vec!["music".to_owned()]);
    ui.advance(MIDWAY);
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
    ui.run_until_idle()?;
    assert!(path.get() == ["films"] && ui.text_bounds("Nothing here yet").is_some());
    ui.click_on("notes")?;
    ui.run_until_idle()?;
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
    let Built { mut ui, path, .. } = Browser::at(["music"]).build();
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
fn changing_limit_slides_columns_backs_out_of_hidden_levels_and_returns_on_step_up() -> TestResult {
    let Built {
        mut ui,
        path,
        limit,
        ..
    } = Browser::at(["music", "jazz", "blue-train"]).build();
    ui.run_until_idle()?;
    assert!(
        ui.rect_of("browser-back-1").is_err(),
        "nothing is hidden yet"
    );
    limit.set(2);
    ui.run_until_idle()?;
    assert!(
        ui.rect_of("browser-back-1").is_ok(),
        "the first shown column backs out of the hidden root"
    );
    assert_eq!(ui.rect_of("browser")?.size.width, 2.0 * COLUMN_WIDTH);
    assert_eq!(ui.visible_rect_of("browser-column-0")?.size.width, 0.0);
    assert_eq!(ui.visible_rect_of("browser-column-1")?.origin.x, 0.0);
    assert_eq!(
        ui.visible_rect_of("browser-column-2")?.origin.x,
        COLUMN_WIDTH
    );
    ui.click_on("browser-back-1")?;
    assert_eq!(path.get(), ["music"], "back reveals one column");
    ui.run_until_idle()?;
    assert_eq!(ui.visible_rect_of("browser-column-0")?.origin.x, 0.0);
    assert_eq!(
        ui.visible_rect_of("browser-column-1")?.origin.x,
        COLUMN_WIDTH
    );
    Ok(())
}

#[rouge_core::test]
fn rows_that_lead_to_the_open_item_keep_a_tint_while_browsing_elsewhere() -> TestResult {
    let Built {
        mut ui, path, open, ..
    } = Browser::at(["music", "jazz", "blue-train"]).build();
    open.set(path.get());
    path.set(vec!["films".to_owned()]);
    ui.run_until_idle()?;
    assert_near(
        row_fill(&mut ui, "music")?,
        tint(),
        "music leads to the open item",
    );
    open.set(Vec::new());
    ui.run_until_idle()?;
    assert_near(
        row_fill(&mut ui, "music")?,
        Color::WHITE.to_rgba8(),
        "nothing is open",
    );
    Ok(())
}

#[rouge_core::test]
fn compact_mode_fills_flex_parent_and_slides_back_through_levels() -> TestResult {
    let Built { mut ui, path, .. } = Browser::at(["music", "jazz"]).compact().build();
    ui.run_until_idle()?;
    let shown = ui.visible_rect_of("browser-column-2")?;
    assert_eq!((shown.origin.x, shown.size.width), (0.0, NARROW));
    ui.click_on("browser-back-2")?;
    assert_eq!(path.get(), ["music"]);
    ui.advance(MIDWAY);
    let (arriving, leaving) = (
        ui.visible_rect_of("browser-column-1")?,
        ui.visible_rect_of("browser-column-2")?,
    );
    assert!(arriving.size.width > 0.0 && leaving.size.width > 0.0);
    assert_eq!(arriving.max().x, leaving.origin.x);
    assert_eq!(arriving.size.width + leaving.size.width, NARROW);
    ui.run_until_idle()?;
    assert!(ui.bounds_of("browser-column-2").is_none());
    assert_eq!(ui.visible_rect_of("browser-column-1")?.size.width, NARROW);
    ui.click_on("browser-back-1")?;
    ui.run_until_idle()?;
    assert!(path.get().is_empty() && ui.rect_of("browser-back-0").is_err());
    Ok(())
}

#[rouge_core::test]
fn a_click_or_enter_opens_but_arrows_only_browse_and_a_row_offers_its_menu() -> TestResult {
    let Built {
        mut ui,
        path,
        opened,
        renamed,
        ..
    } = Browser::at(["music"]).build();
    ui.click_on("jazz")?;
    assert_eq!(path.get(), ["music", "jazz"]);
    assert_eq!(opened.get(), [["music", "jazz"]]);
    ui.press("down");
    assert_eq!(path.get(), ["music", "late-night"]);
    assert_eq!(opened.get().len(), 1, "an arrow browses without opening");
    ui.press("enter");
    assert_eq!(
        opened.get().last().map(Vec::as_slice),
        Some(&path.get()[..])
    );
    ui.right_click_on("films")?;
    ui.click_on("menu-item-Rename films")?;
    assert_eq!(renamed.get(), "films");
    Ok(())
}

#[rouge_core::test]
fn an_open_row_menu_survives_an_update_to_the_row() -> TestResult {
    let label = signal("Music");
    let renamed = signal(false);
    let mut ui = component_test().build(move || {
        column_browser(Vec::new(), move |_| match label.get() {
            "" => Vec::new(),
            name => vec![
                PickerItem::new("music", name)
                    .avatar("music")
                    .picture(memo(|| None))
                    .branch(name == "Albums"),
            ],
        })
        .menu(move |_| {
            let title = format!("Rename {}", label.get());
            vec![MenuItem::callback(title, move || renamed.set(true))]
        })
        .h_full()
    });
    ui.hover_on("music")?;
    label.set("Albums");
    ui.pointer_down(PointerButton::Secondary);
    ui.pointer_up(PointerButton::Secondary);
    label.set("Records");
    ui.click_on("menu-item-Rename Albums")?;
    assert!(renamed.get());
    assert!(ui.text_bounds("Records").is_some());

    ui.right_click_on("music")?;
    ui.rect_of("menu-item-Rename Records")?;
    label.set("");
    ui.run_until_idle()?;
    assert!(ui.bounds_of("menu-item-Rename Records").is_none());
    Ok(())
}

#[rouge_core::test]
fn filling_splits_the_width_between_the_columns_and_follows_it() -> TestResult {
    let (mut ui, (path, width)) = component_test()
        .size(600.0, HEIGHT)
        .clear(Color::WHITE)
        .build_with(|| {
            let path = signal(vec!["music".to_owned(), "jazz".to_owned()]);
            let width = signal(600.0_f32);
            let browser = view! {
                <column_browser path items=library max_columns=2 on_select={move |n| path.set(n)}
                     test_id="browser" h_full fill/>
            };
            (
                view! { <div flex h_full w={move || width.get()}>{browser}</div> },
                (path, width),
            )
        });
    ui.run_until_idle()?;
    for d in 1..3 {
        let c = ui.visible_rect_of(&format!("browser-column-{d}"))?;
        assert_eq!((c.origin.x, c.size.width), ((d - 1) as f32 * 300.0, 300.0));
    }
    width.set(480.0);
    ui.run_until_idle()?;
    assert_eq!(ui.visible_rect_of("browser-column-2")?.size.width, 240.0);
    path.set(vec!["notes".to_owned()]);
    ui.run_until_idle()?;
    assert_eq!(
        ui.visible_rect_of("browser-column-0")?.size.width,
        480.0,
        "one open column takes the whole width"
    );
    Ok(())
}

#[rouge_core::test]
fn vim_keys_walk_levels_and_open_and_are_off_by_default() -> TestResult {
    let Built {
        mut ui,
        path,
        opened,
        ..
    } = Browser::at(["music"]).vim().build();
    ui.click_on("music")?;
    opened.set(Vec::new());
    for (key, want) in [
        ("l", "music/jazz"),
        ("j", "music/late-night"),
        ("shift-g", "music/first-light"),
        ("g", "music/jazz"),
        ("k", "music/jazz"),
        ("h", "music"),
    ] {
        ui.press(key);
        assert_eq!(path.get().join("/"), want, "{key}");
    }
    ui.press("o");
    assert_eq!(opened.get(), [["music"]]);

    let Built { mut ui, path, .. } = Browser::at(["music"]).build();
    ui.click_on("music")?;
    ui.press("l");
    assert_eq!(
        path.get(),
        ["music"],
        "without vim keys a letter does nothing"
    );
    Ok(())
}

struct Built {
    ui: TestUi,
    path: Signal<Vec<String>>,
    open: Signal<Vec<String>>,
    limit: Signal<usize>,
    opened: Signal<Vec<Vec<String>>>,
    renamed: Signal<String>,
}

struct Browser {
    path: Vec<&'static str>,
    compact: bool,
    vim: bool,
}

impl Browser {
    fn at<const N: usize>(path: [&'static str; N]) -> Self {
        Self {
            path: path.to_vec(),
            compact: false,
            vim: false,
        }
    }

    fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    fn vim(mut self) -> Self {
        self.vim = true;
        self
    }

    fn build(self) -> Built {
        let width = if self.compact {
            NARROW
        } else {
            4.0 * COLUMN_WIDTH
        };
        let (ui, (path, open, limit, opened, renamed)) = component_test()
            .size(width, HEIGHT)
            .clear(Color::WHITE)
            .build_with(move || {
                let path = signal(self.path.into_iter().map(str::to_owned).collect::<Vec<_>>());
                let open = signal(Vec::new());
                let limit = signal(if self.compact { 1 } else { 3 });
                let (opened, renamed) = (signal(Vec::new()), signal(String::new()));
                let menu = move |id: &str| {
                    let id = id.to_owned();
                    vec![MenuItem::callback(format!("Rename {id}"), move || renamed.set(id.clone()))]
                };
                let browser = view! {
                    <column_browser path open=open items=library max_columns=limit on_select={move |n| path.set(n)}
                         on_open={move |n| opened.update(|o: &mut Vec<Vec<String>>| o.push(n))} menu=menu
                         test_id="browser" h_full/>
                };
                let browser = if self.vim { browser.vim_keys() } else { browser };
                let root = if self.compact {
                    view! { <div flex size_full><div flex flex_1>{browser}</div></div> }
                } else {
                    view! { <div size_full>{browser}</div> }
                };
                (root, (path, open, limit, opened, renamed))
            });
        Built {
            ui,
            path,
            open,
            limit,
            opened,
            renamed,
        }
    }
}

fn row_fill(ui: &mut TestUi, row: &str) -> Result<[u8; 4], TestError> {
    let r = ui.rect_of(row)?;
    ui.pixel(r.origin.x as u32 + 4, r.center().y as u32)
}

fn tint() -> [u8; 4] {
    let palette = UiPalette::default().map(Color::from);
    palette.accent_tint.over(Color::WHITE).to_rgba8()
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

const MIDWAY: f64 = 0.05;
const HEIGHT: f32 = 320.0;
const NARROW: f32 = 320.0;
