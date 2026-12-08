use crate::common::{builder, click_over, desktop, handheld_test, viewport};
use rouge_core::access;
use rouge_core::testing::{RED, TestError, TestResult, TestUi, counter};
use rouge_core::view;
use rouge_core::{
    Color, Div, IntoChord, Point, Rect, Role, ScrollHandle, Scrollable, Size, Styled, Theme, Wake,
    anchor, div, scroll, scroll_handle, show, text, virtual_list,
};
use rouge_reactive::{Runtime, signal};
use rouge_theme::UiPalette;
use rouge_widgets::testing::component_test;
use rouge_widgets::{Hint, Material, Placement, hover_card, popover, tooltip};
use std::thread::sleep;
use std::time::Duration;

#[rouge_core::test]
fn hover_card_floats_below_its_anchor_without_blocking_the_page() -> TestResult {
    let open = signal(true);
    let anchor = signal(Rect::new(20.0, 20.0, 40.0, 16.0));
    let hovered = signal(false);
    let (behind, hit_behind) = counter();
    let mut ui = builder().build(move || {
        let card = hover_card(
            move || open.get(),
            anchor,
            move || {
                div()
                    .test_id("card")
                    .size(80.0)
                    .on_hover(move |inside| hovered.set(inside))
            },
        );
        viewport()
            .child(
                div()
                    .test_id("behind")
                    .absolute()
                    .right(0.0)
                    .bottom(0.0)
                    .size(40.0)
                    .on_click(move |_| hit_behind()),
            )
            .child(card)
    });
    ui.run(0.6);
    let card = ui.rect_of("card")?;
    assert_eq!(card.origin.x, anchor.get().origin.x);
    assert!(card.origin.y > anchor.get().max().y);
    ui.hover_on("card")?;
    assert!(hovered.get(), "the card itself takes hover");
    click_over(&mut ui, "behind")?;
    assert_eq!(behind.get(), 1, "the page behind stays interactive");
    assert!(open.get(), "only its owner closes it");
    anchor.set(Rect::new(100.0, 10.0, 20.0, 16.0));
    ui.run(0.1);
    let moved = ui.rect_of("card")?;
    assert_eq!(
        moved.origin.x,
        anchor.get().origin.x,
        "it follows its anchor"
    );
    assert!(moved.origin.y > anchor.get().max().y);
    open.set(false);
    ui.run(0.6);
    assert_eq!(ui.bounds_of("card"), None);
    Ok(())
}

#[rouge_core::test]
fn a_hover_card_can_open_at_a_point_at_the_window_origin() -> TestResult {
    let mut ui = builder().build(|| {
        viewport().child(hover_card(
            || true,
            Rect::ZERO,
            || div().test_id("card").size(40.0),
        ))
    });
    ui.run(0.6);
    let card = ui.rect_of("card")?;
    assert_eq!(card.origin.x, 0.0);
    assert!(card.origin.y > 0.0);
    Ok(())
}

#[rouge_core::test]
fn an_open_hover_card_stays_at_its_last_position_when_its_trigger_unmounts() -> TestResult {
    for trigger_owns_anchor in [false, true] {
        let shared = anchor();
        let (target, mounted, left) = (signal(shared), signal(true), signal(140.0));
        let mut ui = builder().build(move || {
            let lead = move || {
                let spot = if trigger_owns_anchor {
                    anchor()
                } else {
                    shared
                };
                target.set_if_changed(spot);
                div()
                    .absolute()
                    .left(left)
                    .top(40.0)
                    .size(24.0)
                    .anchor(spot)
            };
            let card = hover_card(
                || true,
                move || target.get().bounds(),
                || div().test_id("card").size(40.0),
            );
            viewport()
                .child(show(move || mounted.get(), lead))
                .child(card)
        });
        ui.run(0.6);
        let placed = ui.rect_of("card")?;
        assert_eq!(placed.origin.x, 140.0);
        mounted.set(false);
        for _ in 0..12 {
            ui.advance(FRAME);
            assert_eq!(ui.rect_of("card")?, placed);
        }
        left.set(80.0);
        mounted.set(true);
        ui.run(0.6);
        assert_eq!(ui.rect_of("card")?.origin.x, 80.0);
    }
    Ok(())
}

#[rouge_core::test]
fn a_labelled_popover_is_a_named_button_that_reports_whether_it_is_open() -> TestResult {
    let open = signal(false);
    let mut ui = builder().build(move || {
        viewport().p(10.0).child(
            popover(open, trigger(), || div().test_id("panel").size(80.0)).access_label("Emoji"),
        )
    });
    assert_eq!(
        ui.access_node(access::Role::Button, "Emoji")?.expanded,
        Some(false)
    );
    ui.perform(access::Role::Button, "Emoji", access::Action::Click)?;
    ui.run(0.6);
    assert!(open.get());
    assert_eq!(
        ui.access_node(access::Role::Button, "Emoji")?.expanded,
        Some(true)
    );
    Ok(())
}

#[rouge_core::test]
fn popover_opens_below_its_trigger_and_closes_on_outside_click_or_escape() -> TestResult {
    let open = signal(false);
    let (inside, hit_inside) = counter();
    let (behind, hit_behind) = counter();
    let mut ui = builder().build(move || {
        let content = move || {
            let hit_inside = hit_inside.clone();
            div()
                .test_id("panel")
                .size(80.0)
                .on_click(move |_| hit_inside())
        };
        viewport()
            .p(10.0)
            .child(popover(open, trigger(), content))
            .child(
                div()
                    .absolute()
                    .right(0.0)
                    .bottom(0.0)
                    .test_id("behind")
                    .size(50.0)
                    .on_click(move |_| hit_behind()),
            )
    });
    ui.click_on("trigger")?;
    ui.run(0.6);
    let panel = ui.rect_of("panel")?;
    let trigger = ui.rect_of("trigger")?;
    assert_eq!(panel.origin.x, trigger.origin.x);
    assert!(panel.origin.y > trigger.max().y, "below the trigger");
    ui.click_on("panel")?;
    assert_eq!(inside.get(), 1);
    assert!(open.get(), "clicks inside keep it open");
    click_over(&mut ui, "behind")?;
    assert!(!open.get(), "an outside click dismisses it");
    assert_eq!(behind.get(), 0, "and is swallowed");
    ui.run(0.6);
    click_over(&mut ui, "behind")?;
    assert_eq!(behind.get(), 1, "the page is interactive again");

    ui.click_on("trigger")?;
    ui.run(0.6);
    assert!(open.get());
    assert!(
        ui.press("escape"),
        "focus moved into the popover, so escape reaches it"
    );
    assert!(!open.get());
    ui.run(0.6);
    assert!(ui.press("enter"), "focus returned to the trigger");
    assert!(open.get());
    Ok(())
}

#[rouge_core::test]
fn popover_can_be_placed_on_any_side_of_its_trigger() -> TestResult {
    for placement in [
        Placement::Below,
        Placement::Above,
        Placement::Right,
        Placement::Left,
    ] {
        let mut ui = builder().build(move || {
            viewport().flex().items_center().justify_center().child(
                popover(signal(true), trigger(), || {
                    div().test_id("panel").size(40.0)
                })
                .placement(placement),
            )
        });
        ui.run(0.6);
        let panel = ui.rect_of("panel")?;
        let trigger = ui.rect_of("trigger")?;
        let gap = match placement {
            Placement::Below => panel.origin.y - trigger.max().y,
            Placement::Above => trigger.origin.y - panel.max().y,
            Placement::Right => panel.origin.x - trigger.max().x,
            Placement::Left => trigger.origin.x - panel.max().x,
        };
        assert!(
            gap > 0.0,
            "panel is clear of the trigger on its {placement:?} side"
        );
    }
    Ok(())
}

#[rouge_core::test]
fn popover_keeps_its_preferred_side_when_it_only_needs_to_shift() -> TestResult {
    let mut ui = builder().build(|| {
        viewport().child(
            popover(signal(true), trigger().size(20.0), || {
                div().test_id("panel").w(80.0).h(60.0)
            })
            .absolute()
            .right(0.0)
            .top(100.0),
        )
    });
    ui.run(0.6);
    let trigger = ui.rect_of("trigger")?;
    let panel = ui.rect_of("panel")?;
    let viewport = ui.rect_of("viewport")?;
    assert!(panel.origin.y > trigger.max().y, "stays below the trigger");
    assert!(panel.origin.x < trigger.origin.x, "shifts left");
    assert!(panel.max().x <= viewport.max().x, "stays inside the window");
    Ok(())
}

#[rouge_core::test]
fn an_oversized_popover_scrolls_on_the_roomier_side_and_returns_below_after_resize() -> TestResult {
    let (open, clicked) = (signal(true), signal(false));
    let mut ui = builder().build(move || {
        viewport().child(
            popover(open, trigger(), move || {
                div().w(80.0).child(div().test_id("first").h(120.0)).child(
                    div()
                        .test_id("last")
                        .h(20.0)
                        .on_click(move |_| clicked.set(true)),
                )
            })
            .material(Material::Bare)
            .absolute()
            .left(0.0)
            .top(120.0),
        )
    });
    ui.run(0.6);
    let trigger = ui.rect_of("trigger")?;
    let first = ui.visible_rect_of("first")?;
    let last = ui.rect_of("last")?;
    assert!(!first.is_empty());
    assert!(
        first.max().y < trigger.origin.y,
        "opens above without covering the trigger"
    );
    assert!(first.size.height < ui.rect_of("first")?.size.height);
    assert!(
        ui.visible_rect_of("last")?.is_empty(),
        "overflow is clipped"
    );
    click_over(&mut ui, "trigger")?;
    assert!(!clicked.get(), "overflow must not intercept the trigger");
    assert!(!open.get(), "the trigger lies outside the panel");

    ui.run(0.6);
    ui.click_on("trigger")?;
    ui.run(0.6);
    ui.scroll_on("first", Point::new(0.0, first.max().y - last.max().y))?;
    assert_eq!(ui.visible_rect_of("last")?, ui.rect_of("last")?);
    ui.click_on("last")?;
    assert!(
        clicked.get(),
        "the clipped content is reachable by scrolling"
    );

    let window = ui.rect_of("viewport")?.size;
    ui.set_size(Size::new(window.width, window.height * 2.0));
    assert!(ui.rect_of("first")?.origin.y > ui.rect_of("trigger")?.max().y);
    Ok(())
}

#[rouge_core::test]
fn an_oversized_popover_opens_flipped_and_sized_in_the_frame_it_appears() -> TestResult {
    let open = signal(false);
    let mut ui = builder()
        .size(FLING_WINDOW.width, FLING_WINDOW.height)
        .build(move || {
            let panel = || div().test_id("panel").w(PANEL.width).h(500.0);
            let anchored = popover(open, trigger(), panel)
                .material(Material::Bare)
                .absolute()
                .left(20.0)
                .top(250.0);
            viewport().child(anchored)
        });
    let ((), opening) = ui.measure(|_| open.set(true))?;
    opening.at_most(&[("paints", 1)])?;
    let ((), after) = ui.measure(|_| ())?;
    after.at_most(&[("layouts", 0), ("paints", 0), ("reactive.memos_run", 0)])?;
    ui.run(0.6);
    let panel = ui.visible_rect_of("panel")?;
    assert_eq!(
        (panel.origin.y, panel.max().y),
        (0.0, 246.0),
        "above its trigger and no taller than the room there"
    );
    Ok(())
}

#[rouge_core::test]
fn an_oversized_side_popover_stays_clear_of_its_trigger_and_scrolls_horizontally() -> TestResult {
    let mut ui = builder().build(|| {
        viewport().child(
            popover(signal(true), trigger().size(20.0), || {
                div().test_id("content").w(200.0).h(40.0)
            })
            .placement(Placement::Right)
            .material(Material::Bare)
            .absolute()
            .right(100.0)
            .bottom(0.0),
        )
    });
    ui.run(0.6);
    let trigger = ui.rect_of("trigger")?;
    let content = ui.rect_of("content")?;
    let visible = ui.visible_rect_of("content")?;
    assert!(!visible.is_empty());
    assert!(visible.max().x < trigger.origin.x, "flips left");
    assert!(
        visible.size.width < content.size.width,
        "overflow is clipped"
    );
    assert_eq!(
        visible.size.height, content.size.height,
        "shifts up into the window"
    );

    ui.scroll_on(
        "content",
        Point::new(visible.max().x - content.max().x, 0.0),
    )?;
    assert!(ui.rect_of("content")?.origin.x < content.origin.x);
    assert_eq!(
        ui.visible_rect_of("content")?.max().x,
        ui.rect_of("content")?.max().x
    );
    Ok(())
}

#[rouge_core::test]
fn a_glass_popover_lets_what_is_behind_it_show_through_its_panel() -> TestResult {
    let panel = |material: Material| {
        let open = signal(true);
        let mut ui = builder().build(move || {
            viewport().bg(Color::RED).child(
                popover(open, trigger(), || div().test_id("panel").size(80.0)).material(material),
            )
        });
        ui.run(0.6);
        let point = ui.center_of("panel")?;
        ui.pixel(point.x as u32, point.y as u32)
    };
    let [red, green, ..] = panel(Material::Surface)?;
    assert_eq!(red, green, "a solid surface hides the page");
    let [red, green, ..] = panel(Material::Glass)?;
    assert!(red > green, "glass shows the page through its tint");
    Ok(())
}

#[rouge_core::test]
fn tooltip_appears_after_hovering_for_the_delay_and_hides_on_leave() -> TestResult {
    let delay = Duration::from_millis(20);
    let mut ui = builder().build(|| {
        viewport()
            .flex()
            .col()
            .child(tooltip(trigger(), "Helpful").delay(delay))
            .child(div().test_id("outside").flex_1())
    });
    ui.hover_on("trigger")?;
    assert!(ui.text_bounds("Helpful").is_none(), "nothing yet");
    assert!(ui.wait_until(|ui| ui.text_bounds("Helpful").is_some()));
    ui.hover_on("outside")?;
    assert!(ui.wait_until(|ui| ui.text_bounds("Helpful").is_none()));

    ui.hover_on("trigger")?;
    ui.hover_on("outside")?;
    sleep(delay * 2);
    ui.run(0.6);
    assert!(
        ui.text_bounds("Helpful").is_none(),
        "leaving before the delay cancels it"
    );
    Ok(())
}

#[rouge_core::test]
fn a_tooltip_label_follows_a_signal() -> TestResult {
    let label = signal("Send".to_owned());
    let mut ui = builder().build(move || {
        viewport().child(
            trigger()
                .tooltip(move || label.get())
                .delay(Duration::from_millis(20)),
        )
    });
    ui.hover_on("trigger")?;
    assert!(ui.wait_until(|ui| ui.text_bounds("Send").is_some()));
    label.set("Stop".to_owned());
    ui.run(0.1);
    assert!(ui.text_bounds("Stop").is_some() && ui.text_bounds("Send").is_none());
    Ok(())
}

#[rouge_core::test]
fn any_view_takes_an_optional_hint_and_none_adds_nothing() -> TestResult {
    let mut ui = builder().build(|| {
        viewport()
            .child(trigger().hint(Some("Helpful")))
            .child(trigger().test_id("plain").hint(None::<&str>))
    });
    let idle = ui.stats().elements;
    ui.hover_on("plain")?;
    ui.run(0.6);
    assert_eq!(ui.stats().elements, idle, "no hint, no tooltip");
    ui.hover_on("trigger")?;
    assert!(ui.wait_until(|ui| ui.text_bounds("Helpful").is_some()));
    Ok(())
}

#[test]
fn a_tooltip_or_popover_allowed_to_shrink_truncates_its_target() -> TestResult {
    const RIGID_WIDTH: f32 = 60.0;
    let _entered = Runtime::new().enter();
    let mut ui = builder().build(|| {
        let label = |id: &str| {
            div()
                .test_id(id)
                .min_w(0.0)
                .overflow_hidden()
                .child(text("A label far too long for the row it sits in").no_wrap())
        };
        let fixed = |id: &str| div().test_id(id).flex_none().w(RIGID_WIDTH).h(20.0);
        let row = |id: &str| div().test_id(id).w(200.0).flex();
        div()
            .size_full()
            .child(
                row("hinted")
                    .child(label("hinted-label").tooltip("Helpful").min_w(0.0))
                    .child(fixed("hinted-fixed").tooltip("Helpful")),
            )
            .child(
                row("popped")
                    .child(popover(signal(false), label("popped-label"), div).min_w(0.0))
                    .child(popover(signal(false), fixed("popped-fixed"), div)),
            )
    });
    for row in ["hinted", "popped"] {
        let [label, fixed] = ["label", "fixed"].map(|part| ui.rect_of(&format!("{row}-{part}")));
        let (label, fixed) = (label?, fixed?);
        assert_eq!(
            fixed.size.width, RIGID_WIDTH,
            "{row}: a rigid target keeps its size"
        );
        assert_eq!(
            label.size.width,
            ui.rect_of(row)?.size.width - fixed.size.width,
            "{row}: a shrinkable target takes what is left"
        );
        assert_eq!(
            fixed.origin.x,
            label.max().x,
            "{row}: and stays clear of its neighbour"
        );
    }
    Ok(())
}

#[rouge_core::test]
fn tooltip_takes_the_surface_of_a_dark_theme() -> TestResult {
    let mut ui = builder().build(|| {
        Theme::provide(UiPalette::dark());
        viewport()
            .p(10.0)
            .bg(Role::Canvas)
            .child(tooltip(trigger(), "Helpful").delay(Duration::from_millis(20)))
    });
    ui.hover_on("trigger")?;
    assert!(ui.wait_until(|ui| ui.text_bounds("Helpful").is_some()));
    ui.run(0.5);
    let label = ui
        .text_bounds("Helpful")
        .ok_or("the tooltip label is drawn")?;
    let bubble = ui.pixel((label.origin.x - 2.0) as u32, label.center().y as u32)?;
    let distance = |color: Color| {
        let target = color.to_rgba8();
        bubble
            .iter()
            .zip(target)
            .map(|(a, b)| u32::from(a.abs_diff(b)))
            .sum::<u32>()
    };
    let palette = UiPalette::dark().map(Color::from);
    assert!(
        distance(palette.elevated) < distance(palette.text),
        "the bubble is dark glass behind light text, not inverted: {bubble:?}"
    );
    Ok(())
}

#[rouge_core::test]
fn a_tooltip_shows_a_shortcut_in_a_key_cap_or_rich_content() -> TestResult {
    let mut ui = component_test().size(300.0, 200.0).build(|| {
        let plain = view! {
            <div test_id="shortcut-trigger" w=60.0 h=20.0 tooltip="Copy link" shortcut="secondary-c" delay=Duration::from_millis(1)/>
        };
        let rich = view! {
            <div test_id="rich-trigger" w=60.0 h=20.0 tooltip="Soft Machinery"
                 content={|| view! { <div test_id="rich" size=40.0/> }} delay=Duration::from_millis(1)/>
        };
        view! {
            <div size_full p=10.0 flex gap=40.0>
                {plain}
                {rich}
            </div>
        }
    });
    ui.hover_on("shortcut-trigger")?;
    assert!(ui.wait_until(|ui| ui.text_bounds("Copy link").is_some()));
    let label = ui.text_bounds("Copy link").ok_or("no label")?;
    let key = ui
        .text_bounds(&"secondary-c".into_chord().display())
        .ok_or("no shortcut")?;
    assert!(
        key.origin.x >= label.max().x,
        "the key cap follows the label"
    );
    ui.hover_on("rich-trigger")?;
    assert!(ui.wait_until(|ui| ui.bounds_of("rich").is_some()));
    assert!(
        ui.text_bounds("Soft Machinery").is_none(),
        "content replaces the caption"
    );
    Ok(())
}

#[rouge_core::test]
fn a_popover_scales_in_from_its_trigger_and_then_idles() -> TestResult {
    let open = signal(false);
    let mut ui = builder().build(move || {
        let trigger = view! { <div w=60.0 h=24.0/> };
        let content = || view! { <div test_id="panel" size=80.0 bg=Color::RED/> };
        desktop().p(10.0).child(view! {
            <popover open=open trigger=trigger children=content material=Material::Bare/>
        })
    });
    open.set(true);
    ui.advance(0.0);
    assert!(ui.is_animating());
    ui.advance(1.0 / 60.0);
    let panel = ui.rect_of("panel")?;
    let (x, y) = (panel.origin.x as u32, panel.center().y as u32);
    assert_ne!(
        ui.pixel(x, y)?,
        Color::RED.to_rgba8(),
        "it starts smaller and faint"
    );
    ui.run(1.0);
    assert_eq!(
        ui.pixel(x, y)?,
        Color::RED.to_rgba8(),
        "and settles at full size"
    );
    assert_eq!(ui.compositor_frames(1.0)?, 0, "nothing animates at rest");
    Ok(())
}

#[rouge_core::test]
fn tooltip_unmounted_while_pending_never_opens() -> TestResult {
    let mounted = signal(true);
    let mut ui = builder().build(move || {
        div().size_full().p(10.0).child(show(
            move || mounted.get(),
            || tooltip(trigger(), "Helpful").delay(Duration::from_millis(20)),
        ))
    });
    ui.hover_on("trigger")?;
    mounted.set(false);
    ui.advance(0.0);
    sleep(Duration::from_millis(40));
    ui.run(0.6);
    assert!(ui.text_bounds("Helpful").is_none());
    Ok(())
}

#[rouge_core::test]
fn a_popover_is_a_bottom_sheet_on_a_handheld() -> TestResult {
    let open = signal(false);
    let mut ui = handheld_test().build(move || {
        let trigger = view! { <div test_id="trigger" size=40.0/> };
        view! {
            <div size_full p=20.0 test_id="viewport">
                <popover open=open trigger=trigger>
                    <div test_id="panel" h=200.0/>
                </popover>
            </div>
        }
    });
    ui.tap_on("trigger")?;
    assert!(open.get());
    ui.run(2.0);
    let panel = ui.rect_of("panel")?;
    let window = ui.rect_of("viewport")?;
    assert_eq!(panel.origin.x, window.origin.x);
    assert_eq!(panel.size.width, window.size.width);
    assert_eq!(panel.max().y, window.max().y, "docks to the bottom edge");
    assert_eq!(ui.compositor_frames(1.0)?, 0, "nothing animates at rest");
    let grip = ui
        .access_node(access::Role::Splitter, "Sheet height")?
        .bounds
        .center();
    ui.swipe_over(grip, Point::new(grip.x, panel.center().y), 0.3);
    ui.run(2.0);
    assert!(!open.get(), "dragging it off the bottom closes it");
    assert_eq!(ui.bounds_of("panel"), None);
    ui.set_size(Size::new(window.size.width * 2.0, window.size.height));
    open.set(true);
    ui.run(2.0);
    let trigger = ui.rect_of("trigger")?;
    let panel = ui.rect_of("panel")?;
    assert_eq!(panel.origin.x, trigger.origin.x);
    assert!(
        panel.origin.y > trigger.max().y,
        "at a regular width it is anchored again"
    );
    Ok(())
}

#[rouge_core::test]
fn a_popover_follows_the_width_of_the_window_and_not_the_kind_of_input() -> TestResult {
    let open = signal(false);
    let mut ui = component_test().size(390.0, 700.0).build(move || {
        let trigger = view! { <div test_id="trigger" size=40.0/> };
        view! {
            <div size_full p=20.0 test_id="viewport">
                <popover open=open trigger=trigger>
                    <div test_id="panel" h=200.0/>
                </popover>
            </div>
        }
    });
    ui.click_on("trigger")?;
    ui.run(2.0);
    let (panel, window) = (ui.rect_of("panel")?, ui.rect_of("viewport")?);
    assert_eq!(
        (panel.size.width, panel.max().y),
        (window.size.width, window.max().y),
        "a sheet in a narrow window, even with a mouse"
    );
    open.set(false);
    ui.run(2.0);
    ui.play("size 900 700")?;
    ui.play("input touch")?;
    open.set(true);
    ui.run(2.0);
    let (panel, trigger) = (ui.rect_of("panel")?, ui.rect_of("trigger")?);
    assert!(
        panel.origin.y >= trigger.max().y && panel.max().y < 700.0,
        "anchored to its trigger in a wide one, even by touch: {panel:?}"
    );
    Ok(())
}

#[rouge_core::test]
fn a_popover_rides_a_fling_on_the_compositor_flipping_and_clamping_at_the_edges() -> TestResult {
    let mut ui = popover_over_a_fling();
    let (mut above, mut below, mut clamped, mut checked) = (false, false, false, 0);
    let (mut sides, (laid_out, _)) = (Vec::new(), ui.passes());
    for _ in 0..120 {
        assert_ne!(
            ui.next_frame(),
            Wake::Now,
            "the popover does not pull the fling onto the UI thread"
        );
        let (trigger, panel) = (ui.rect_of("trigger")?, ui.rect_of("panel")?);
        if panel.size == PANEL {
            let placed = Placement::Below.solve(trigger, PANEL, FLING_WINDOW, 4.0, &[]);
            assert_eq!(panel.origin, placed.origin(trigger), "beside {trigger:?}");
            if sides.last() != Some(&placed.side) {
                sides.push(placed.side);
            }
            checked += 1;
            above |= panel.max().y < trigger.origin.y;
            below |= panel.origin.y == trigger.max().y + 4.0;
            clamped |= panel.origin.y == 0.0 && trigger.max().y < 0.0;
        }
        if trigger.max().y < -20.0 {
            break;
        }
        ui.advance(1.0 / 30.0);
    }
    assert!(
        checked > 10 && above && below && clamped,
        "{checked} samples: above {above}, below {below}, clamped {clamped}"
    );
    let (relaid, _) = ui.passes();
    assert_eq!(
        relaid - laid_out,
        sides.len() as u64 - 1,
        "the UI lays out only to flip: {sides:?}"
    );
    Ok(())
}

#[rouge_core::test]
fn a_popover_over_a_fling_is_drawn_by_the_compositor_where_the_ui_finds_it() -> TestResult {
    let mut ui = popover_over_a_fling();
    ui.run(0.5);
    let mut last = None;
    for _ in 0..3 {
        ui.render()?;
        let drawn = ui.composite(FRAME)?;
        ui.advance(FRAME);
        let panel = ui.rect_of("panel")?;
        let x = panel.center().x as u32;
        let red = (0..drawn.height).filter(|y| drawn.pixel(x, *y) == RED);
        let (top, bottom) = red.fold((u32::MAX, 0), |(top, bottom), y| {
            (top.min(y), bottom.max(y))
        });
        assert!(
            (top as f32 - panel.origin.y).abs() <= 1.0
                && (bottom as f32 + 1.0 - panel.max().y).abs() <= 1.0,
            "the compositor drew rows {top}..={bottom} for {panel:?}"
        );
        assert_ne!(last, Some(panel.origin), "the panel moves with the fling");
        last = Some(panel.origin);
    }
    Ok(())
}

#[rouge_core::test]
fn a_popover_flips_once_as_its_trigger_scrolls_and_sleeps_through_the_steps_between() -> TestResult
{
    let (mut ui, handle) = popover_in_a_scroller(PANEL.height);
    let beside = |ui: &mut TestUi| -> Result<(Rect, Rect), TestError> {
        Ok((ui.rect_of("trigger")?, ui.rect_of("panel")?))
    };
    handle.scroll_to(Point::new(0.0, 600.0));
    ui.run(0.6);
    let (trigger, panel) = beside(&mut ui)?;
    assert_eq!(trigger.origin.y, 240.0);
    assert_eq!(panel.max().y, 236.0, "above: there is no room below");
    for step in 1..=5 {
        let to = Point::new(0.0, 600.0 - 5.0 * step as f32);
        let ((), work) = ui.measure(|_| handle.scroll_to(to))?;
        work.at_most(&[
            ("layouts", 0),
            ("paints", 0),
            ("reactive.effects_run", 0),
            ("reactive.memos_run", 0),
        ])?;
        let (trigger, panel) = beside(&mut ui)?;
        assert_eq!(panel.max().y, trigger.origin.y - 4.0, "it rides along");
    }
    handle.scroll_to(Point::new(0.0, 760.0));
    ui.advance(0.0);
    let (trigger, panel) = beside(&mut ui)?;
    assert_eq!(trigger.origin.y, 80.0);
    assert_eq!(panel.origin.y, 104.0, "below once it fits there");
    handle.scroll_to(Point::new(0.0, 600.0));
    ui.advance(0.0);
    let (_, panel) = beside(&mut ui)?;
    assert_eq!(panel.max().y, 236.0, "and above again on the way back");
    Ok(())
}

#[rouge_core::test]
fn an_oversized_popover_keeps_its_height_to_the_room_it_has_as_its_trigger_scrolls() -> TestResult {
    let (mut ui, handle) = popover_in_a_scroller(500.0);
    let shown = |ui: &mut TestUi| ui.visible_rect_of("panel");
    handle.scroll_to(Point::new(0.0, 600.0));
    ui.run(0.6);
    let above = shown(&mut ui)?;
    assert_eq!((above.origin.y, above.max().y), (0.0, 236.0));
    handle.scroll_to(Point::new(0.0, 640.0));
    ui.advance(0.0);
    let squeezed = shown(&mut ui)?;
    assert_eq!(
        (squeezed.origin.y, squeezed.max().y),
        (0.0, 196.0),
        "it shrinks with the room above"
    );
    handle.scroll_to(Point::new(0.0, 800.0));
    ui.advance(0.0);
    let below = shown(&mut ui)?;
    assert_eq!(
        (below.origin.y, below.max().y),
        (64.0, 300.0),
        "the flip and the new height arrive together"
    );
    handle.scroll_to(Point::new(0.0, 600.0));
    ui.advance(0.0);
    let back = shown(&mut ui)?;
    assert_eq!(
        (back.origin.y, back.max().y),
        (0.0, 236.0),
        "and both return together on the way back"
    );
    Ok(())
}

#[rouge_core::test]
fn a_popover_open_in_a_row_that_scrolls_out_of_a_virtual_list_leaves_with_it() -> TestResult {
    let (open, handle) = (signal(false), scroll_handle());
    let mut ui = builder().size(200.0, 300.0).build(move || {
        let row = move |index: usize| {
            let cell = div().size_full().pl(100.0);
            if index != 2 {
                return cell;
            }
            let panel = || div().test_id("panel").w(80.0).h(60.0).bg(Color::RED);
            cell.child(popover(open, trigger(), panel).material(Material::Bare))
        };
        let rows = virtual_list(|| 100, 40.0, row).scroll_handle(handle);
        viewport().child(rows.size_full())
    });
    ui.click_on("trigger")?;
    ui.run(0.6);
    handle.scroll_to(Point::new(0.0, 400.0));
    ui.advance(FRAME);
    assert_eq!(ui.rect_of("panel")?.origin, Point::new(100.0, 0.0));
    handle.scroll_to(Point::new(0.0, 2000.0));
    for _ in 0..3 {
        ui.advance(FRAME);
        let image = ui.render()?;
        let red = (0..300).flat_map(|y| (0..200).map(move |x| (x, y)));
        let drawn = red.filter(|&(x, y)| image.pixel(x, y) == RED).min();
        assert!(drawn.is_none_or(|at| at == (100, 0)), "{drawn:?}");
    }
    assert!(ui.rect_of("panel").is_err(), "the panel left with its row");
    Ok(())
}

fn trigger() -> Div {
    div().test_id("trigger").w(60.0).h(20.0)
}

const FRAME: f64 = 1.0 / 60.0;
const PANEL: Size = Size::new(80.0, 60.0);
const FLING_WINDOW: Size = Size::new(200.0, 300.0);

fn popover_in_a_scroller(height: f32) -> (TestUi, ScrollHandle) {
    let (open, handle) = (signal(true), scroll_handle());
    let ui = builder()
        .size(FLING_WINDOW.width, FLING_WINDOW.height)
        .build(move || {
            let panel = move || div().test_id("panel").w(PANEL.width).h(height);
            let anchored = popover(open, trigger(), panel)
                .material(Material::Bare)
                .absolute()
                .left(20.0)
                .top(840.0);
            let content = div().relative().h(4000.0).child(anchored);
            let scroller = scroll().size_full().scroll_handle(handle);
            viewport().child(scroller.child(content))
        });
    (ui, handle)
}

fn popover_over_a_fling() -> TestUi {
    let open = signal(false);
    let mut ui = builder()
        .size(FLING_WINDOW.width, FLING_WINDOW.height)
        .build(move || {
            let panel = || {
                div()
                    .test_id("panel")
                    .w(PANEL.width)
                    .h(PANEL.height)
                    .bg(Color::RED)
            };
            let anchored = popover(open, trigger(), panel)
                .material(Material::Bare)
                .absolute()
                .left(20.0)
                .top(840.0);
            let content = div().relative().h(4000.0).child(anchored);
            viewport().child(scroll().size_full().child(content))
        });
    ui.pointer_moved(Point::new(100.0, 100.0));
    ui.scroll_drag(Point::new(0.0, -10.0));
    ui.advance(0.05);
    ui.scroll_drag(Point::new(0.0, -100.0));
    ui.scroll_release();
    open.set(true);
    ui.advance(FRAME);
    ui
}
