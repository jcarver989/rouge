use rouge_core::testing::{TestError, TestResult, TestUi};
use rouge_core::{Point, Rect, Size, Styled, View, anchor, div, text, view};
use rouge_reactive::{Signal, signal};
use rouge_webview::testing::FakeEngine;
use rouge_webview::{PageCommand, WebContent, web_page};
use rouge_widgets::testing::component_test;
use rouge_widgets::tokens::MotionScale;
use rouge_widgets::{Artboard, Board, Chromed, board};

#[rouge_core::test]
fn artboards_flow_in_a_row_and_pan_zoom_and_fit() -> TestResult {
    let (mut ui, engine, _) = BoardTest::new(&["a", "b", "c"]).build()?;
    let a = ui.rect_of(A)?;
    let b = ui.rect_of(B)?;
    let c = ui.rect_of("board-card-c")?;
    assert!(a.origin.y == b.origin.y && b.origin.y == c.origin.y);
    assert!(a.max().x < b.origin.x && b.max().x < c.origin.x);
    for rect in [a, b, c] {
        assert_eq!(rect.intersect(&Rect::new(0.0, 0.0, 800.0, 600.0)), rect);
    }
    let at = a.center();
    let delta = Point::new(-16.0, 8.0);
    ui.scroll_on(A, delta)?;
    assert_eq!(ui.rect_of(A)?.origin, a.origin + delta);
    ui.hover_on(A)?;
    assert!(ui.pinch(2.0));
    let zoomed = ui.rect_of(A)?;
    let drift = zoomed.center() - (at + delta);
    assert!(drift.x.abs() <= 1.0 && drift.y.abs() <= 1.0);
    assert!((zoomed.size.width - 2.0 * a.size.width).abs() <= 1.0);
    ui.click_on("board-fit")?;
    assert_eq!(ui.rect_of(A)?, a);
    assert_eq!(engine.opened(), 3);
    Ok(())
}

#[rouge_core::test]
fn pages_start_noninteractive_and_keep_their_session_when_reordered() -> TestResult {
    let (mut ui, engine, items) = BoardTest::new(&["a", "b"]).build()?;
    ui.run_until_idle()?;
    for index in 0..2 {
        let page = engine.placement(index).ok_or("live on launch")?;
        assert!(page.visible() && !page.interactive);
    }
    ui.click_on(A)?;
    ui.run_until_idle()?;
    assert!(engine.placement(0).ok_or("first page")?.interactive);
    ui.click_on(B)?;
    ui.run_until_idle()?;
    let asleep = engine.placement(0).ok_or("inactive page")?;
    assert!(asleep.visible() && !asleep.interactive);
    assert!(engine.placement(1).ok_or("second page")?.interactive);
    ui.hover_on(A)?;
    assert!(ui.pinch(1.25));
    ui.run_until_idle()?;
    let zoomed = engine.placement(0).ok_or("zoomed page")?;
    assert!(zoomed.page_zoom > asleep.page_zoom);
    assert_eq!(
        zoomed.layout(1.0).ok_or("visible layout")?.unzoomed.width,
        1440.0
    );
    items.update(|cards| cards.swap(0, 1));
    ui.click_on(A)?;
    ui.run_until_idle()?;
    assert!(engine.placement(0).ok_or("reactivated page")?.interactive);
    assert_eq!(engine.opened(), 2);
    let mut calls = engine.calls(0);
    calls.retain(|call| !matches!(call, PageCommand::Place(_)));
    assert_eq!(calls, [PageCommand::Load(content("a"))]);
    Ok(())
}

#[rouge_core::test]
fn renaming_a_keyed_artboard_relabels_it_in_place() -> TestResult {
    let (mut ui, engine, items) = BoardTest::new(&["a"]).build()?;
    items.update(|cards| cards[0].name = "Phone".into());
    ui.run_until_idle()?;
    assert_eq!(ui.text_of("board-card-a-label").as_deref(), Some("Phone"));
    assert_eq!(engine.opened(), 1);
    Ok(())
}

#[rouge_core::test]
fn the_header_sits_above_the_canvas_with_its_actions_and_the_zoom_toolbar_and_footer_below()
-> TestResult {
    let noted = signal(0);
    let (mut ui, _, _) = BoardTest::new(&["a", "b"])
        .with(move |board| {
            board
                .tag("v2")
                .action(move || {
                    view! { <div test_id="note" w=24.0 h=24.0 on_click={move |_| noted.update(|count| *count += 1)}/> }
                })
                .footer(|| text("2 comments"))
        })
        .build()?;
    let (frame, canvas) = (ui.rect_of("board")?, ui.rect_of("board-canvas")?);
    let name = ui.text_bounds("Checkout").ok_or("the board's name")?;
    assert!(ui.text_bounds("v2").is_some());
    assert!(
        name.max().y <= canvas.origin.y,
        "the name sits above the canvas"
    );
    assert!(canvas.origin.y >= frame.origin.y + 40.0, "below the header");
    for control in ["note", "board-expand", "board-reload"] {
        assert!(
            ui.rect_of(control)?.max().y <= canvas.origin.y,
            "{control} is in the header"
        );
    }
    assert_eq!(
        ui.text_of("board-status").as_deref(),
        Some("Click a page to interact")
    );
    let toolbar = ui.rect_of("board-toolbar")?;
    assert_eq!(toolbar.origin.y, canvas.max().y, "right below the canvas");
    for control in [
        "board-hints",
        "board-zoom-out",
        "board-zoom",
        "board-zoom-in",
        "board-fit",
        "board-shortcuts",
    ] {
        assert!(
            toolbar.contains(ui.rect_of(control)?.center()),
            "{control} is in the toolbar"
        );
    }
    assert!(
        ui.text_bounds("to pan").is_some(),
        "the toolbar shows the gestures"
    );
    let footer = ui.rect_of("board-footer")?;
    assert_eq!(footer.origin.y, toolbar.max().y, "below the toolbar");
    assert!(
        frame.max().y - footer.max().y <= 1.0,
        "and nothing else below it"
    );
    assert!(footer.contains(ui.text_bounds("2 comments").ok_or("footer text")?.center()));
    ui.click_on("note")?;
    ui.run_until_idle()?;
    assert_eq!(noted.get(), 1);
    Ok(())
}

#[rouge_core::test]
fn zooming_in_and_out_steps_about_the_middle_and_the_keys_do_the_same() -> TestResult {
    let (mut ui, _, _) = BoardTest::new(&["a"]).build()?;
    let fitted = ui.rect_of(A)?;
    let shown = ui.text_of("board-zoom").ok_or("zoom")?;
    ui.click_on("board-zoom-in")?;
    ui.pointer_left();
    let closer = ui.rect_of(A)?;
    assert!((closer.size.width - 1.25 * fitted.size.width).abs() <= 1.0);
    let drift = closer.center() - fitted.center();
    assert!(drift.x.abs() <= 1.0 && drift.y.abs() <= 1.0);
    assert_ne!(ui.text_of("board-zoom"), Some(shown.clone()));
    ui.click_on("board-zoom-out")?;
    let back = ui.rect_of(A)?;
    assert!((back.size.width - fitted.size.width).abs() <= 1.0);
    assert_eq!(ui.text_of("board-zoom"), Some(shown));
    let canvas = ui.rect_of("board-canvas")?;
    ui.click_at(canvas.origin.x + 4.0, canvas.max().y - 4.0);
    assert!(ui.press("-"));
    assert!(ui.rect_of(A)?.size.width < fitted.size.width);
    assert!(ui.press("0"));
    assert_eq!(ui.rect_of(A)?, fitted);
    Ok(())
}

#[rouge_core::test]
fn full_screen_lifts_every_page_fits_them_and_escape_brings_them_back() -> TestResult {
    let (mut ui, engine, _) = BoardTest::new(&["a", "b"]).build()?;
    let inline = [
        engine.placement(0).ok_or("first inline")?,
        engine.placement(1).ok_or("second inline")?,
    ];
    let canvas = ui.rect_of("board-canvas")?;
    ui.click_on("board-expand")?;
    assert!(ui.wait_until(|ui| ui.bounds_of("board-screen").is_some()));
    ui.run_until_idle()?;
    assert_eq!(
        ui.rect_of("board-screen-container")?,
        Rect::new(0.0, 0.0, 800.0, 600.0)
    );
    let screen = ui.rect_of("board-screen-canvas")?;
    assert!(screen.size.width > canvas.size.width - 2.0 && screen.size.height > canvas.size.height);
    for (index, key) in ["a", "b"].into_iter().enumerate() {
        let card = ui.rect_of(&format!("board-screen-card-{key}"))?;
        let placed = engine.placement(index).ok_or("full screen")?;
        assert!(placed.visible() && !placed.interactive);
        assert_eq!(placed.opacity, 1.0);
        assert!(
            card.contains(placed.frame.center()),
            "the page is in its card"
        );
        assert!(placed.frame.size.width > inline[index].frame.size.width);
        assert_eq!(screen.intersect(&card), card, "fitted to the window");
    }
    ui.click_on("board-screen-card-a")?;
    ui.run_until_idle()?;
    assert!(engine.placement(0).ok_or("woken")?.interactive);
    ui.press("escape");
    ui.run_until_idle()?;
    assert!(
        ui.bounds_of("board-screen").is_some(),
        "Escape left the page first"
    );
    assert!(!engine.placement(0).ok_or("asleep")?.interactive);
    ui.press("escape");
    ui.run_until_idle()?;
    assert_eq!(ui.bounds_of("board-screen"), None);
    for (index, inline) in inline.into_iter().enumerate() {
        assert_eq!(engine.placement(index), Some(inline), "back in the board");
    }
    assert_eq!(engine.opened(), 2);
    Ok(())
}

#[rouge_core::test]
fn with_motion_off_full_screen_stops_above_the_dock_and_zooms_its_own_canvas() -> TestResult {
    let built = signal(0);
    let (mut ui, engine, _) = BoardTest::new(&["a"])
        .still()
        .docked()
        .with(move |board| {
            board.action(move || {
                let id = format!("note-{}", built.get_untracked());
                built.update(|count| *count += 1);
                view! { <div test_id=id w=24.0 h=24.0/> }
            })
        })
        .build()?;
    let inline = ui.rect_of(A)?;
    ui.click_on("board-expand")?;
    ui.advance_frames(1);
    assert_eq!(
        ui.rect_of("board-screen-container")?,
        Rect::new(0.0, 0.0, 800.0, 500.0)
    );
    let page = engine.placement(0).ok_or("full screen")?.frame;
    assert!(page.max().y <= 500.0, "the page stays above the dock");
    let fitted = ui.rect_of("board-screen-card-a")?;
    assert!(
        fitted.size.width > inline.size.width,
        "re-fitted to the window"
    );
    ui.click_on("board-screen-zoom-in")?;
    let closer = ui.rect_of("board-screen-card-a")?;
    assert!((closer.size.width - 1.25 * fitted.size.width).abs() <= 1.0);
    ui.click_on("board-screen-fit")?;
    assert_eq!(ui.rect_of("board-screen-card-a")?, fitted);
    assert_eq!(ui.rect_of(A)?, inline, "the board's own camera stays put");
    assert!(
        ui.rect_of("note-1")?.origin.x > ui.rect_of("note-0")?.origin.x,
        "the action follows into the header that spans the window"
    );
    ui.click_on("board-screen-zoom-in")?;
    ui.click_on("board-collapse")?;
    ui.advance_frames(1);
    assert_eq!(ui.bounds_of("board-screen"), None);
    assert!(engine.placement(0).ok_or("back")?.visible());
    ui.click_on("board-expand")?;
    ui.advance_frames(1);
    assert_eq!(
        ui.rect_of("board-screen-card-a")?,
        fitted,
        "it fits again each time it opens"
    );
    Ok(())
}

#[rouge_core::test]
fn the_shortcuts_sheet_opens_from_its_button_and_from_the_question_mark() -> TestResult {
    const ROW: &str = "Show the previous or next page";
    let (mut ui, _, _) = BoardTest::new(&["a"]).build()?;
    assert_eq!(ui.text_bounds(ROW), None);
    ui.click_on("board-shortcuts")?;
    ui.run_until_idle()?;
    assert!(ui.text_bounds(ROW).is_some());
    ui.press("escape");
    ui.run_until_idle()?;
    assert_eq!(ui.text_bounds(ROW), None);
    let canvas = ui.rect_of("board-canvas")?;
    ui.click_at(canvas.origin.x + 4.0, canvas.max().y - 4.0);
    assert!(ui.press("?"));
    ui.run_until_idle()?;
    assert!(ui.text_bounds(ROW).is_some());
    Ok(())
}

#[rouge_core::test]
fn the_arrows_select_and_fit_the_next_page_and_a_focused_page_is_selected() -> TestResult {
    let selected = signal(None);
    let (mut ui, _, _) = BoardTest::new(&["a", "b"])
        .with(move |board| board.selected(selected))
        .build()?;
    let fitted = ui.rect_of(A)?;
    let canvas = ui.rect_of("board-canvas")?;
    ui.click_at(canvas.origin.x + 4.0, canvas.max().y - 4.0);
    assert!(ui.press("right"));
    assert_eq!(selected.get().as_deref(), Some("a"));
    let a = ui.rect_of(A)?;
    assert!(a.size.width > fitted.size.width, "zoomed to the page");
    assert_eq!(canvas.intersect(&a), a);
    assert!(ui.press("right"));
    assert_eq!(selected.get().as_deref(), Some("b"));
    assert!(ui.press("right"));
    assert_eq!(selected.get().as_deref(), Some("a"), "it wraps around");
    assert!(ui.press("left"));
    assert_eq!(selected.get().as_deref(), Some("b"));
    ui.press("0");
    ui.click_on(A)?;
    ui.run_until_idle()?;
    assert_eq!(selected.get().as_deref(), Some("a"));
    Ok(())
}

#[rouge_core::test]
fn resizing_after_a_zoom_keeps_the_middle_of_the_view_in_place() -> TestResult {
    let (mut ui, _, _) = BoardTest::new(&["a"]).build()?;
    ui.click_on("board-zoom-in")?;
    let (canvas, card) = (ui.rect_of("board-canvas")?, ui.rect_of(A)?);
    let offset = card.center() - canvas.center();
    ui.set_size(Size::new(1000.0, 700.0));
    ui.run_until_idle()?;
    let (canvas, card) = (ui.rect_of("board-canvas")?, ui.rect_of(A)?);
    let drift = card.center() - canvas.center() - offset;
    assert!(
        drift.x.abs() <= 1.0 && drift.y.abs() <= 1.0,
        "drifted by {drift:?}"
    );
    Ok(())
}

#[rouge_core::test]
fn presented_alone_full_screen_carries_the_actions_and_footer_and_reports_the_selection()
-> TestResult {
    let (open, selected) = (signal(false), signal(None));
    let (mut ui, _, _) = BoardTest::new(&["a", "b"])
        .still()
        .docked()
        .presented(open)
        .with(move |board| {
            (board.action(|| view! { <div test_id="note" w=24.0 h=24.0/> }))
                .footer(|| text("2 comments"))
                .selected(selected)
        })
        .build()?;
    assert_eq!(ui.bounds_of("board-screen"), None);
    open.set(true);
    ui.advance_frames(1);
    assert_eq!(
        ui.rect_of("board-screen-container")?,
        Rect::new(0.0, 0.0, 800.0, 500.0)
    );
    let canvas = ui.rect_of("board-screen-canvas")?;
    assert!(ui.rect_of("note")?.max().y <= canvas.origin.y);
    assert!(ui.rect_of("board-screen-toolbar")?.origin.y >= canvas.max().y);
    assert!(ui.text_bounds("2 comments").is_some());
    ui.click_on("board-screen-card-b")?;
    ui.run_until_idle()?;
    assert_eq!(selected.get().as_deref(), Some("b"));
    ui.click_on("board-collapse")?;
    ui.advance_frames(1);
    assert!(!open.get());
    assert_eq!(ui.bounds_of("board-screen"), None);
    Ok(())
}

const A: &str = "board-card-a";
const B: &str = "board-card-b";

fn content(key: &str) -> WebContent {
    WebContent::html(format!("<input value='{key}'>"))
}

struct BoardTest {
    keys: &'static [&'static str],
    still: bool,
    docked: bool,
    presented: Option<Signal<bool>>,
    decorate: Box<dyn FnOnce(Board) -> Board>,
}

impl BoardTest {
    fn new(keys: &'static [&'static str]) -> Self {
        Self {
            keys,
            still: false,
            docked: false,
            presented: None,
            decorate: Box::new(|board| board),
        }
    }

    fn still(mut self) -> Self {
        self.still = true;
        self
    }

    fn docked(mut self) -> Self {
        self.docked = true;
        self
    }

    fn presented(mut self, open: Signal<bool>) -> Self {
        self.presented = Some(open);
        self
    }

    fn with(mut self, decorate: impl FnOnce(Board) -> Board + 'static) -> Self {
        self.decorate = Box::new(decorate);
        self
    }

    fn build(self) -> Result<(TestUi, FakeEngine, Signal<Vec<Artboard>>), TestError> {
        let engine = FakeEngine::new();
        let Self {
            keys,
            still,
            docked,
            presented,
            decorate,
        } = self;
        let (mut ui, items) = component_test()
            .size(800.0, 600.0)
            .setup(engine.install())
            .build_with(move || {
                if still {
                    MotionScale::None.provide();
                }
                let cards = keys
                    .iter()
                    .map(|key| Artboard::new(*key, *key, web_page(content(key))))
                    .collect();
                let items = signal(cards);
                let dock = anchor();
                let board = decorate(board(items, "Checkout".into())).test_id("board");
                let board = if docked { board.bottom_dock(dock) } else { board };
                let source = anchor();
                let board = match presented {
                    Some(open) => view! { <div flex_1 anchor=source>
                        {board.present_full_screen(open, source, move || open.set(false))}
                    </div> }
                    .into_any(),
                    None => board.flex_1().min_h(0.0).into_any(),
                };
                let view = view! {
                    <div size_full flex col>
                        {board}
                        {docked.then(|| view! { <div flex_none h=100.0 anchor=dock test_id="dock"/> })}
                    </div>
                };
                (view.into_any(), items)
            });
        ui.run_until_idle()?;
        Ok((ui, engine, items))
    }
}
