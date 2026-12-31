use rouge_core::SurfaceStatus;
use rouge_core::testing::{BLUE, RED, TestError, TestResult, TestUi, TestUiBuilder, assert_near};
use rouge_core::{
    Color, Corners, Declaration, Point, Prop, Rect, Size, Styled, View, div, occlusions, scroll,
    show, text, view, zoom,
};
use rouge_reactive::{Scope, Signal, memo, signal};
use rouge_webview::testing::FakeEngine;
use rouge_webview::video::{VideoFormat, build_video};
use rouge_webview::{
    PageCommand, PageState, Placement, WebContent, WebPage, WebViewError, WebViewEvent,
    WebViewOptions, exclusive_group, web_page, web_view,
};
use std::rc::Rc;

const CLEAR: [u8; 4] = [0; 4];
const SITE: &str = "https://example.com/";

#[rouge_core::test]
fn track_video_resize_clipping_and_modal_occlusion_without_remounting() -> TestResult {
    let modal = signal(false);
    let width = signal(240.0);
    let (engine, mut ui, covered) = stage_with(move || {
        let player = build_video(
            b"clip".as_slice().into(),
            VideoFormat::Mp4,
            false,
            signal(SurfaceStatus::Waiting),
            || {},
        )
        .w(move || width.get())
        .h(180.0)
        .flex_none();
        let view = view! {
            <div size_full>
                <div flex w=300.0 h=150.0 overflow_hidden>{player}</div>
                {show(move || modal.get(), || div().absolute().inset(0.0).modal_focus_scope())}
            </div>
        };
        (view, memo(occlusions))
    })?;
    let placed = || engine.get_video_placement().ok_or("no video placement");
    assert_eq!(placed()?.clip, Rect::new(0.0, 0.0, 240.0, 150.0));
    width.set(360.0);
    ui.run_until_idle()?;
    assert_eq!(placed()?.frame.size, Size::new(360.0, 180.0));
    assert_eq!(placed()?.clip.size, Size::new(300.0, 150.0));
    assert_eq!(covered.get(), [placed()?.clip]);
    modal.set(true);
    ui.run_until_idle()?;
    assert!(!placed()?.visible());
    assert!(covered.get().iter().all(Rect::is_empty));
    modal.set(false);
    ui.run_until_idle()?;
    assert!(placed()?.visible());
    assert_eq!(engine.count_video_drops(), 0);
    drop(ui);
    assert_eq!(engine.count_video_drops(), 1);
    Ok(())
}

#[rouge_core::test]
fn a_web_view_is_placed_where_layout_puts_it_and_shows_its_content() -> TestResult {
    let (engine, mut ui) = stage(|| {
        let page = WebViewOptions {
            inspectable: true,
            ..WebViewOptions::default()
        }
        .open(WebContent::url(SITE));
        view! {
            <div p=20.0>
                <web_view page w=300.0 h=200.0 rounded={Corners::all(8.0)} test_id="page"
                     hover:rounded={Corners::all(16.0)}/>
            </div>
        }
    })?;
    assert_eq!(engine.opened(), 1);
    assert_eq!(engine.content(0), Some(WebContent::url(SITE)));
    let placed = placed(&engine)?;
    assert_eq!(placed.frame, Rect::new(20.0, 20.0, 300.0, 200.0));
    assert_eq!(placed.clip, placed.frame);
    assert_eq!(placed.corners, Corners::all(8.0));
    assert!(placed.interactive && placed.visible());
    assert_eq!(placed.page_zoom, 1.0);
    assert!(engine.options(0).ok_or("options")?.inspectable);
    ui.hover_on("page")?;
    ui.run_until_idle()?;
    assert_eq!(self::placed(&engine)?.corners, Corners::all(16.0));
    Ok(())
}

#[rouge_core::test]
fn a_settled_web_view_is_not_placed_or_loaded_again() -> TestResult {
    let label = signal("one".to_owned());
    let (engine, mut ui) = stage(move || {
        view! {
            <div>
                <web_view page={site()} w=300.0 h=200.0/>
                <text>{move || label.get()}</text>
            </div>
        }
    })?;
    engine.take_calls(0);
    label.set("two".into());
    ui.run_until_idle()?;
    assert_eq!(engine.calls(0), Vec::new(), "an unrelated repaint");
    Ok(())
}

#[rouge_core::test]
fn new_content_is_loaded_into_the_same_page_once() -> TestResult {
    let (engine, _ui, page) = stage_with(|| {
        let page = web_page(WebContent::html("<h1>v1</h1>"));
        (view! { <web_view page w=300.0 h=200.0/> }, page)
    })?;
    engine.take_calls(0);
    page.load(WebContent::html("<h1>v2</h1>"));
    page.load(WebContent::html("<h1>v2</h1>"));
    assert_eq!(engine.opened(), 1);
    assert_eq!(
        engine.calls(0),
        vec![PageCommand::Load(WebContent::html("<h1>v2</h1>"))]
    );
    Ok(())
}

#[rouge_core::test]
fn a_web_view_follows_its_scroller_and_is_clipped_to_it() -> TestResult {
    let (engine, mut ui) = stage(|| {
        view! {
            <scroll test_id="scroller" w=300.0 h=200.0>
                <div flex col>
                    <div h=100.0/>
                    <web_view page={site()} w=300.0 h=150.0 flex_none rounded={Corners::all(10.0)}/>
                    <div h=600.0 flex_none/>
                </div>
            </scroll>
        }
    })?;
    let resting = placed(&engine)?;
    assert_eq!(resting.frame, Rect::new(0.0, 100.0, 300.0, 150.0));
    assert_eq!(resting.clip, Rect::new(0.0, 100.0, 300.0, 100.0));
    let cut = resting.layout(1.0).ok_or("a visible page has a layout")?;
    assert_eq!(cut.corners.bottom_left, 0.0);
    ui.scroll_on("scroller", Point::new(0.0, -160.0))?;
    ui.run_until_idle()?;
    let scrolled = placed(&engine)?;
    assert_eq!(scrolled.frame, Rect::new(0.0, -60.0, 300.0, 150.0));
    assert_eq!(scrolled.clip, Rect::new(0.0, 0.0, 300.0, 90.0));
    ui.scroll_on("scroller", Point::new(0.0, -400.0))?;
    ui.run_until_idle()?;
    let gone = placed(&engine)?;
    assert!(!gone.visible(), "scrolled out of its scroller: {gone:?}");
    Ok(())
}

#[rouge_core::test]
fn hiding_a_web_view_hides_its_page() -> TestResult {
    let hidden = signal(false);
    let (engine, mut ui) = stage(move || {
        view! {
            <div size_full declare={Prop::Dynamic(Rc::new(move || Declaration::Invisible(hidden.get())))}>
                <web_view page={site()} w=300.0 h=200.0/>
            </div>
        }
    })?;
    assert!(placed(&engine)?.visible());
    hidden.set(true);
    ui.run_until_idle()?;
    assert!(!placed(&engine)?.visible());
    assert!(!engine.closed(0));
    Ok(())
}

#[rouge_core::test]
fn a_page_made_with_its_web_view_closes_with_it() -> TestResult {
    let mounted = signal(true);
    let (engine, mut ui) = stage(move || {
        view! {
            <div size_full>
                <show when={move || mounted.get()}>
                    <web_view page={site()} w=300.0 h=200.0/>
                </show>
            </div>
        }
    })?;
    mounted.set(false);
    ui.run_until_idle()?;
    assert!(engine.closed(0), "the native page outlived its element");
    mounted.set(true);
    ui.run_until_idle()?;
    assert_eq!(engine.opened(), 2);
    Ok(())
}

#[rouge_core::test]
fn a_page_outlives_the_web_views_that_show_it() -> TestResult {
    let mounted = signal(true);
    let heard = signal(String::new());
    let (engine, mut ui, (owner, page, covered)) = stage_with(move || {
        let owner = Scope::new();
        let page = owner.run(site);
        page.on_message(move |message: String| heard.set(message));
        let view = view! {
            <div size_full>
                <show when={move || mounted.get()}>
                    <web_view page w=300.0 h=200.0/>
                </show>
            </div>
        };
        (view, (owner, page, memo(occlusions)))
    })?;
    mounted.set(false);
    ui.run_until_idle()?;
    assert!(!engine.closed(0), "the page closed with its element");
    assert!(
        !placed(&engine)?.visible(),
        "a page with no element is hidden"
    );
    page.reload();
    engine.emit(0, WebViewEvent::Message("still here".into()));
    mounted.set(true);
    ui.run_until_idle()?;
    assert_eq!(engine.opened(), 1);
    assert!(placed(&engine)?.visible());
    assert!(engine.calls(0).contains(&PageCommand::Reload));
    assert_eq!(heard.get(), "still here");
    owner.dispose();
    ui.run_until_idle()?;
    assert!(engine.closed(0), "the page outlived its scope");
    assert!(
        covered.get().is_empty(),
        "the dead page still occludes its mounted view"
    );
    Ok(())
}

#[rouge_core::test]
fn the_newest_web_view_given_a_page_shows_it() -> TestResult {
    let inline = signal(true);
    let (engine, mut ui) = stage(move || {
        let page = web_page(WebContent::html("<p>made</p>"));
        view! {
            <div size_full>
                <show when={move || inline.get()}>
                    <web_view page w=300.0 h=200.0/>
                </show>
                <show when={move || !inline.get()}>
                    <web_view page w=700.0 h=500.0/>
                </show>
            </div>
        }
    })?;
    assert_eq!(placed(&engine)?.frame.size, Size::new(300.0, 200.0));
    inline.set(false);
    ui.run_until_idle()?;
    assert_eq!(engine.opened(), 1);
    let loads = engine
        .calls(0)
        .into_iter()
        .filter(|call| matches!(call, PageCommand::Load(_)))
        .count();
    assert_eq!(loads, 1, "moving the page loaded it again");
    assert_eq!(placed(&engine)?.frame.size, Size::new(700.0, 500.0));
    Ok(())
}

#[rouge_core::test]
fn a_page_returns_to_the_web_view_that_stayed_mounted_beneath_a_newer_one() -> TestResult {
    let expanded = signal(false);
    let wide = signal(false);
    let (engine, mut ui, covered) = stage_with(move || {
        let page = web_page(WebContent::html("<p>made</p>"));
        let view = view! {
            <div size_full>
                <web_view page w={move || if wide.get() { 400.0 } else { 300.0 }} h=200.0/>
                <show when={move || expanded.get()}>
                    <web_view page w=700.0 h=500.0/>
                </show>
            </div>
        };
        (view, memo(occlusions))
    })?;
    assert_eq!(placed(&engine)?.frame.size, Size::new(300.0, 200.0));
    expanded.set(true);
    ui.run_until_idle()?;
    assert_eq!(placed(&engine)?.frame.size, Size::new(700.0, 500.0));
    assert_eq!(covered.get(), [placed(&engine)?.clip]);
    let count = engine.calls(0).len();
    wide.set(true);
    ui.run_until_idle()?;
    assert_eq!(
        placed(&engine)?.frame.size,
        Size::new(700.0, 500.0),
        "the covered web view moved the page"
    );
    assert_eq!(covered.get(), [placed(&engine)?.clip]);
    assert_eq!(
        engine.calls(0).len(),
        count,
        "a losing mount issued a command"
    );
    expanded.set(false);
    ui.run_until_idle()?;
    assert_eq!(
        placed(&engine)?.frame.size,
        Size::new(400.0, 200.0),
        "the page did not return to where the card is now"
    );
    assert_eq!(covered.get(), [placed(&engine)?.clip]);
    assert_eq!(engine.opened(), 1);
    Ok(())
}

#[rouge_core::test]
fn an_exclusive_web_view_hides_the_other_pages_in_its_window() -> TestResult {
    let covering = signal(false);
    let nested = signal(false);
    let (other_window, _other_ui) = stage(|| view! { <web_view page={site()} size_full/> })?;
    let (engine, mut ui, covered) = stage_with(move || {
        let view = view! {
            <div size_full>
                <web_view page={site()} w=300.0 h=200.0/>
                <show when={move || covering.get()}>
                    <web_view page={site()} exclusive={exclusive_group()} absolute inset=0.0/>
                </show>
                <show when={move || nested.get()}>
                    <web_view page={site()} exclusive={exclusive_group()} absolute w=500.0 h=400.0/>
                </show>
            </div>
        };
        (view, memo(occlusions))
    })?;
    assert!(placed(&engine)?.visible());
    covering.set(true);
    ui.run_until_idle()?;
    assert!(!placed(&engine)?.visible(), "the covered page still shows");
    let front = engine.placement(1).ok_or("the exclusive page")?;
    assert_eq!(front.frame, Rect::new(0.0, 0.0, 800.0, 600.0));
    nested.set(true);
    ui.run_until_idle()?;
    let top = engine.placement(2).ok_or("nested page")?;
    assert!(top.visible());
    assert!(!engine.placement(1).ok_or("covered exclusive")?.visible());
    assert_eq!(covered.get(), [top.clip]);
    assert!(placed(&other_window)?.visible());
    nested.set(false);
    ui.run_until_idle()?;
    assert_eq!(engine.placement(1), Some(front));
    assert_eq!(covered.get(), [front.clip]);
    covering.set(false);
    ui.run_until_idle()?;
    assert!(placed(&engine)?.visible());
    Ok(())
}

#[rouge_core::test]
fn a_floating_web_view_stays_over_an_exclusive_page_and_takes_focus() -> TestResult {
    let (engine, _ui, (over, frame)) = stage_with(|| {
        let (under, over) = (site(), site());
        let view = view! {
            <div size_full>
                <web_view page=under exclusive={exclusive_group()} absolute inset=0.0/>
                <web_view page=over floating absolute left=40.0 top=30.0 w=200.0 h=100.0/>
            </div>
        };
        (
            view,
            (
                over,
                memo(move || (under.frame(), over.frame(), over.clip())),
            ),
        )
    })?;
    assert!(placed(&engine)?.visible());
    assert!(engine.placement(1).ok_or("the floating page")?.visible());
    let floating = Rect::new(40.0, 30.0, 200.0, 100.0);
    assert_eq!(
        frame.get(),
        (Rect::new(0.0, 0.0, 800.0, 600.0), floating, floating)
    );
    over.focus();
    assert!(engine.calls(1).contains(&PageCommand::Focus));
    Ok(())
}

#[rouge_core::test]
fn web_views_exclusive_together_show_side_by_side_until_a_newer_one_covers_them() -> TestResult {
    let together = signal(false);
    let nested = signal(false);
    let (engine, mut ui) = stage(move || {
        let group = exclusive_group();
        view! {
            <div size_full>
                <web_view page={site()} w=300.0 h=200.0/>
                <show when={move || together.get()}>
                    <div absolute inset=0.0 flex>
                        <web_view page={site()} exclusive=group w=400.0 h=600.0/>
                        <web_view page={site()} exclusive=group w=400.0 h=600.0/>
                    </div>
                </show>
                <show when={move || nested.get()}>
                    <web_view page={site()} exclusive={exclusive_group()} absolute w=500.0 h=400.0/>
                </show>
            </div>
        }
    })?;
    together.set(true);
    ui.run_until_idle()?;
    assert!(
        !placed(&engine)?.visible(),
        "the page outside the group shows"
    );
    let (left, right) = (
        engine.placement(1).ok_or("the first of the group")?,
        engine.placement(2).ok_or("the second of the group")?,
    );
    assert_eq!(left.frame, Rect::new(0.0, 0.0, 400.0, 600.0));
    assert_eq!(right.frame, Rect::new(400.0, 0.0, 400.0, 600.0));
    nested.set(true);
    ui.run_until_idle()?;
    assert!(engine.placement(3).ok_or("nested page")?.visible());
    for index in 1..3 {
        assert!(!engine.placement(index).ok_or("covered")?.visible());
    }
    nested.set(false);
    ui.run_until_idle()?;
    assert_eq!(engine.placement(1), Some(left));
    assert_eq!(engine.placement(2), Some(right));
    together.set(false);
    ui.run_until_idle()?;
    assert!(placed(&engine)?.visible());
    Ok(())
}

#[rouge_core::test]
fn window_zoom_scales_the_frame_and_the_page_together() -> TestResult {
    let engine = FakeEngine::new();
    let (mut ui, (window_zoom, covered)) = TestUiBuilder::default()
        .scale(2.0)
        .setup(engine.install())
        .build_with(|| {
            let view = view! {
                <div p=10.0>
                    <web_view page={site()} w=200.0 h=100.0 page_zoom=0.5/>
                </div>
            };
            (view, (zoom(), memo(occlusions)))
        });
    ui.run_until_idle()?;
    let unzoomed = placed(&engine)?;
    assert_eq!(unzoomed.device_scale, 2.0);
    assert_eq!(unzoomed.frame, Rect::new(10.0, 10.0, 200.0, 100.0));
    assert_eq!(unzoomed.page_zoom, 0.5);
    window_zoom.set(2.0);
    ui.run_until_idle()?;
    let zoomed = placed(&engine)?;
    assert_eq!(zoomed.frame, Rect::new(20.0, 20.0, 400.0, 200.0));
    assert_eq!(zoomed.page_zoom, 1.0);
    assert_eq!(
        covered.get(),
        [zoomed.clip.scale(0.5)],
        "layout coordinates"
    );
    Ok(())
}

#[rouge_core::test]
fn a_page_that_is_not_interactive_is_placed_that_way() -> TestResult {
    let awake = signal(false);
    let (engine, mut ui) = stage(move || {
        view! { <web_view page={site()} interactive={move || awake.get()} w=300.0 h=200.0/> }
    })?;
    assert!(!placed(&engine)?.interactive);
    awake.set(true);
    ui.run_until_idle()?;
    assert!(placed(&engine)?.interactive);
    Ok(())
}

#[rouge_core::test]
fn a_fading_page_takes_no_input_and_a_transparent_one_covers_nothing() -> TestResult {
    let opacity = signal(0.0);
    let (engine, mut ui, covered) = stage_with(move || {
        let view = view! { <web_view page={site()} page_opacity={move || opacity.get()} w=300.0 h=200.0/> };
        (view, memo(occlusions))
    })?;
    let hidden = placed(&engine)?;
    assert_eq!(hidden.opacity, 0.0);
    assert!(!hidden.visible() && hidden.layout(1.0).is_some());
    assert_eq!(covered.get(), Vec::<Rect>::new());
    opacity.set(0.5);
    ui.run_until_idle()?;
    let fading = placed(&engine)?;
    assert_eq!(fading.opacity, 0.5);
    assert!(fading.visible() && !fading.interactive);
    assert_eq!(covered.get(), [fading.clip]);
    opacity.set(1.0);
    ui.run_until_idle()?;
    assert!(placed(&engine)?.interactive);
    Ok(())
}

#[rouge_core::test]
fn a_page_beneath_the_window_shows_through_only_where_its_web_view_does() -> TestResult {
    let (expanded, opacity, modal) = (signal(false), signal(1.0), signal(false));
    let (_, mut ui, ()) = stage_on(FakeEngine::new().placing_pages_beneath(), move || {
        let page = site();
        let view = view! {
            <div size_full bg={Color::RED}>
                <web_view page page_opacity={move || opacity.get()} w=300.0 h=200.0
                          rounded={Corners::all(20.0)}/>
                <div absolute left=100.0 top=100.0 size=20.0 bg={Color::BLUE}/>
                <show when={move || expanded.get()}>
                    <web_view page absolute left=400.0 top=0.0 w=300.0 h=200.0/>
                </show>
                {show(move || modal.get(), || div().absolute().inset(0.0).modal_focus_scope())}
            </div>
        };
        (view, ())
    })?;
    let image = ui.render()?;
    assert_eq!(image.pixel(50, 50), CLEAR, "the page shows through");
    assert_eq!(image.pixel(1, 1), RED, "outside its rounded corner");
    assert_eq!(image.pixel(110, 110), BLUE, "content above the page");
    assert_eq!(image.pixel(310, 50), RED, "beside it");
    opacity.set(0.5);
    ui.run_until_idle()?;
    assert_near(ui.pixel(50, 50)?, [128, 0, 0, 128], "fading");
    opacity.set(1.0);
    expanded.set(true);
    ui.run_until_idle()?;
    let image = ui.render()?;
    assert_eq!(image.pixel(50, 50), RED, "the page left for a newer view");
    assert_eq!(image.pixel(450, 50), CLEAR, "which shows it");
    modal.set(true);
    ui.run_until_idle()?;
    assert_eq!(ui.pixel(450, 50)?, RED, "hidden behind a modal");
    Ok(())
}

#[rouge_core::test]
fn a_page_above_the_window_leaves_it_whole() -> TestResult {
    let (_, mut ui) = stage(|| {
        view! { <div size_full bg={Color::RED}><web_view page={site()} w=300.0 h=200.0/></div> }
    })?;
    assert_eq!(ui.pixel(50, 50)?, RED);
    Ok(())
}

#[rouge_core::test]
fn a_video_beneath_the_window_shows_through() -> TestResult {
    let (_, mut ui, ()) = stage_on(FakeEngine::new().placing_pages_beneath(), || {
        let status = signal(SurfaceStatus::Waiting);
        let player = build_video(
            b"clip".as_slice().into(),
            VideoFormat::Mp4,
            false,
            status,
            || {},
        );
        let view = view! { <div size_full bg={Color::RED}>{player.w(240.0).h(180.0)}</div> };
        (view, ())
    })?;
    assert_eq!(ui.pixel(50, 50)?, CLEAR);
    assert_eq!(ui.pixel(250, 50)?, RED);
    Ok(())
}

#[rouge_core::test]
fn the_page_reports_what_it_does() -> TestResult {
    let (engine, mut ui, page) = staged_site()?;
    assert_eq!(page.error(), None);
    engine.emit(0, WebViewEvent::Loading(true));
    engine.emit(0, WebViewEvent::Progress(0.4));
    engine.emit(0, WebViewEvent::Url(SITE.into()));
    engine.emit(0, WebViewEvent::Title("Example Domain".into()));
    engine.emit(
        0,
        WebViewEvent::History {
            back: true,
            forward: false,
        },
    );
    ui.run_until_idle()?;
    let loading = PageState {
        url: SITE.into(),
        title: "Example Domain".into(),
        loading: true,
        progress: 0.4,
        can_go_back: true,
        can_go_forward: false,
        failure: None,
        sandbox_connected: false,
    };
    assert_eq!(page.state().get(), loading);
    engine.emit(0, WebViewEvent::Failed("offline".into()));
    ui.run_until_idle()?;
    let failed = PageState {
        loading: false,
        failure: Some("offline".into()),
        ..loading
    };
    assert_eq!(page.state().get(), failed, "a failed load has stopped");
    engine.emit(0, WebViewEvent::Loading(true));
    ui.run_until_idle()?;
    assert_eq!(page.state().get().failure, None, "a new load starts clean");
    Ok(())
}

#[rouge_core::test]
fn commands_reach_the_page_in_order_even_before_a_web_view_shows_it() -> TestResult {
    let (engine, _ui) = stage(|| {
        let page = site();
        page.post_message("early");
        page.reload();
        page.go_back();
        page.go_forward();
        page.stop();
        view! { <web_view page/> }
    })?;
    let commands: Vec<PageCommand> = engine
        .calls(0)
        .into_iter()
        .filter(|call| !matches!(call, PageCommand::Load(_) | PageCommand::Place(_)))
        .collect();
    assert_eq!(
        commands,
        vec![
            PageCommand::Post("early".into()),
            PageCommand::Reload,
            PageCommand::Back,
            PageCommand::Forward,
            PageCommand::Stop,
        ]
    );
    Ok(())
}

#[rouge_core::test]
fn messages_from_the_page_reach_its_listener() -> TestResult {
    let heard: Signal<Vec<String>> = signal(Vec::new());
    let (engine, mut ui, page) = staged_site()?;
    page.on_message(move |message: String| heard.update(|heard| heard.push(message)));
    engine.emit(0, WebViewEvent::Message("ready".into()));
    engine.emit(0, WebViewEvent::Message("{\"height\":420}".into()));
    ui.run_until_idle()?;
    assert_eq!(heard.get(), vec!["ready", "{\"height\":420}"]);
    Ok(())
}

#[rouge_core::test]
fn a_content_script_hears_its_host_and_reaches_only_its_own_listener() -> TestResult {
    let (page_heard, script_heard): (Signal<Vec<String>>, Signal<Vec<String>>) =
        (signal(Vec::new()), signal(Vec::new()));
    let (engine, mut ui, page) = stage_with(move || {
        let page = WebViewOptions::default()
            .content_script("rouge.post('ready')")
            .open(WebContent::url(SITE))
            .on_message(move |message: String| page_heard.update(|heard| heard.push(message)))
            .on_script_message(move |message: String| {
                script_heard.update(|heard| heard.push(message));
            });
        (view! { <web_view page w=300.0 h=200.0/> }, page)
    })?;
    let options = engine.options(0).ok_or("options")?;
    assert_eq!(
        options.content_script.as_deref(),
        Some("rouge.post('ready')")
    );
    assert!(page.has_content_script());
    engine.emit(0, WebViewEvent::ScriptMessage("ready".into()));
    ui.run_until_idle()?;
    assert_eq!(script_heard.get(), vec!["ready"]);
    assert_eq!(page_heard.get(), Vec::<String>::new());
    page.post_to_script("hello");
    assert_eq!(
        engine.calls(0).last(),
        Some(&PageCommand::PostToScript("hello".into()))
    );
    Ok(())
}

#[rouge_core::test]
fn a_window_without_a_web_view_shows_the_fallback() -> TestResult {
    let engine = FakeEngine::new().failing(WebViewError::Unsupported);
    let (mut ui, page) = TestUiBuilder::default().setup(engine.install()).build_with(|| {
        let page = site();
        let view = view! { <web_view page fallback={|error| view! { <text>{error.to_string()}</text> }}/> };
        (view, page)
    });
    ui.run_until_idle()?;
    assert_eq!(engine.opened(), 0);
    assert_eq!(page.error(), Some(WebViewError::Unsupported));
    assert!(
        ui.text_bounds("no system web view is available on this platform")
            .is_some()
    );
    Ok(())
}

#[rouge_core::test]
fn an_engine_without_isolated_worlds_shows_the_page_without_its_script() -> TestResult {
    let engine = FakeEngine::new().without_content_scripts();
    let (mut ui, page) = TestUiBuilder::default()
        .setup(engine.install())
        .build_with(|| {
            let page = WebViewOptions::default()
                .content_script("rouge.post('hi')")
                .open(WebContent::url(SITE));
            (web_view(page), page)
        });
    ui.run_until_idle()?;
    assert_eq!((page.error(), engine.opened()), (None, 1));
    assert!(!page.has_content_script());
    Ok(())
}

#[rouge_core::test]
fn a_headless_window_has_no_system_web_view() -> TestResult {
    let (_ui, page) = TestUiBuilder::default().build_with(|| {
        let page = site();
        (view! { <web_view page/> }, page)
    });
    assert_eq!(page.error(), Some(WebViewError::NoWindow));
    Ok(())
}

fn site() -> WebPage {
    web_page(WebContent::url(SITE))
}

fn staged_site() -> Result<(FakeEngine, TestUi, WebPage), TestError> {
    stage_with(|| {
        let page = site();
        (view! { <web_view page w=300.0 h=200.0/> }, page)
    })
}

fn stage<T: View>(root: impl FnOnce() -> T) -> Result<(FakeEngine, TestUi), TestError> {
    let (engine, ui, ()) = stage_with(|| (root(), ()))?;
    Ok((engine, ui))
}

fn stage_with<T: View, U>(
    root: impl FnOnce() -> (T, U),
) -> Result<(FakeEngine, TestUi, U), TestError> {
    stage_on(FakeEngine::new(), root)
}

fn stage_on<T: View, U>(
    engine: FakeEngine,
    root: impl FnOnce() -> (T, U),
) -> Result<(FakeEngine, TestUi, U), TestError> {
    let (mut ui, made) = TestUiBuilder::default()
        .size(800.0, 600.0)
        .scale(1.0)
        .setup(engine.install())
        .build_with(root);
    ui.run_until_idle()?;
    Ok((engine, ui, made))
}

fn placed(engine: &FakeEngine) -> Result<Placement, &'static str> {
    engine.placement(0).ok_or("the page was never placed")
}
