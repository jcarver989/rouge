use rouge_core::testing::{TestError, TestResult, TestUi};
use rouge_core::view;
use rouge_core::{Color, Div, Point, PointerButton, Styled, UiPalette, div, text};
use rouge_reactive::{Signal, signal};
use rouge_widgets::testing::component_test;
use rouge_widgets::tokens::{Hold, MotionScale, Radius};
use rouge_widgets::{
    ButtonVariant, Caustics, IconName, SelectionState, Slotted, afloat, button, chip, icon_button,
    list_row, segment, segmented_control, select,
};

#[rouge_core::test]
fn a_press_sends_one_ring_from_the_pointer_inside_the_button_and_then_is_gone() -> TestResult {
    let mut ui = component_test()
        .size(300.0, 100.0)
        .clear(Color::WHITE)
        .build(|| {
            view! {
                <div p=20.0 flex>
                    <button label="Save changes" test_id="save" variant=ButtonVariant::Primary w=200.0 h=40.0/>
                </div>
            }
        });
    let at = ui.rect_of("save")?;
    let near = Point::new(at.origin.x + 30.0, at.center().y + 12.0);
    let sample = |ui: &mut TestUi, point: Point| ui.pixel(point.x as u32, point.y as u32);
    assert_eq!(
        ui.compositor_frames(1.0)?,
        0,
        "an idle button draws nothing"
    );
    ui.pointer_moved(near);
    ui.run(0.3);
    let rest = sample(&mut ui, near + Point::new(8.0, 0.0))?;
    let outside = sample(&mut ui, Point::new(at.origin.x - 3.0, at.center().y))?;
    ui.pointer_down(PointerButton::Primary);
    ui.pointer_up(PointerButton::Primary);
    ui.advance(0.1);
    assert!(ui.bounds_of("save-ripple").is_some());
    assert_ne!(
        sample(&mut ui, near + Point::new(66.0, 0.0))?,
        rest,
        "the ring is on its way across"
    );
    assert_ne!(
        sample(&mut ui, near + Point::new(8.0, 0.0))?,
        rest,
        "and the surface still gives where it was pressed"
    );
    assert_eq!(
        sample(&mut ui, Point::new(at.max().x - 6.0, at.center().y + 12.0))?,
        rest,
        "which has not reached the far side yet"
    );
    assert_eq!(
        sample(&mut ui, Point::new(at.origin.x - 3.0, at.center().y))?,
        outside,
        "and never leaves the button"
    );
    ui.run(1.0);
    assert!(
        ui.bounds_of("save-ripple").is_none(),
        "the layer is removed"
    );
    assert_eq!(sample(&mut ui, near + Point::new(8.0, 0.0))?, rest);
    assert_eq!(
        ui.compositor_frames(1.0)?,
        0,
        "and the window is idle again"
    );
    Ok(())
}

#[rouge_core::test]
fn a_round_button_ripples_inside_its_own_round_shape() -> TestResult {
    let mut ui = component_test()
        .size(120.0, 120.0)
        .clear(Color::WHITE)
        .build(|| {
            view! {
                <div p=20.0 flex bg=Color::WHITE size_full>
                    <icon_button icon=IconName::X label="Close" test_id="close" size=80.0
                         rounded=Radius::Full bg=Color::BLACK/>
                </div>
            }
        });
    let at = ui.rect_of("close")?;
    let corner = (at.origin.x as u32 + 4, at.origin.y as u32 + 4);
    let rest = ui.pixel(corner.0, corner.1)?;
    ui.pointer_moved(at.center());
    ui.pointer_down(PointerButton::Primary);
    ui.pointer_up(PointerButton::Primary);
    for _ in 0..6 {
        ui.advance(0.05);
        assert_eq!(
            ui.pixel(corner.0, corner.1)?,
            rest,
            "outside the circle nothing moves"
        );
    }
    let ring = ui.rect_of("close-ripple")?;
    assert!(
        at.contains(ring.origin) && at.contains(ring.max()) && ring.size.width >= 78.0,
        "the ripple fills the button and no more: {ring:?}"
    );
    Ok(())
}

#[rouge_core::test]
fn a_button_told_not_to_ripple_and_one_held_to_confirm_stay_dry() -> TestResult {
    let mut ui = component_test().size(300.0, 100.0).build(|| {
        view! {
            <div p=20.0 flex gap=8.0>
                <button label="Plain" test_id="plain" ripple=false/>
                <button label="Delete" test_id="delete" confirm={Hold::seconds(1.0)}/>
                <icon_button icon=IconName::Archive label="Archive" test_id="archive"/>
            </div>
        }
    });
    for (id, ripples) in [("plain", false), ("delete", false), ("archive", true)] {
        let at = ui.center_of(id)?;
        ui.pointer_moved(at);
        ui.pointer_down(PointerButton::Primary);
        ui.pointer_up(PointerButton::Primary);
        ui.advance(0.1);
        assert_eq!(
            ui.bounds_of(&format!("{id}-ripple")).is_some(),
            ripples,
            "{id}"
        );
        ui.run(1.5);
    }
    Ok(())
}

#[rouge_core::test]
fn a_menu_pours_from_its_trigger_without_layout_or_paint_and_then_is_still() -> TestResult {
    let unit = signal("cfs");
    let mut ui = pouring(unit);
    let trigger = ui.rect_of("units")?;
    let near = Point::new(trigger.center().x, trigger.max().y + 14.0);
    let far = Point::new(trigger.center().x, trigger.max().y + 60.0);
    let page = sample(&mut ui, far)?;

    ui.click_on("units")?;
    ui.advance(0.0);
    let ((), work) = ui.measure(|ui| ui.run(0.06))?;
    work.at_most(&[("layouts", 0), ("paints", 0)])?;
    let falling = sample(&mut ui, near)?;
    assert_eq!(
        sample(&mut ui, far)?,
        page,
        "the water has not fallen that far yet"
    );
    ui.run(1.0);
    assert_ne!(
        sample(&mut ui, near)?,
        falling,
        "the water clouded into sea glass"
    );
    assert_ne!(sample(&mut ui, far)?, page, "all the way down");
    assert_eq!(ui.compositor_frames(1.0)?, 0, "a still menu draws nothing");
    Ok(())
}

#[rouge_core::test]
fn a_pouring_menu_takes_a_click_at_once_and_its_water_falls_away_behind_it() -> TestResult {
    let unit = signal("cfs");
    let mut ui = pouring(unit);
    let trigger = ui.rect_of("units")?;
    let under = Point::new(trigger.center().x, trigger.max().y + 14.0);
    let page = sample(&mut ui, under)?;
    ui.click_on("units")?;
    ui.advance(0.02);
    ui.click_on("menu-item-litres")?;
    assert_eq!(
        unit.get(),
        "l/s",
        "a row chooses while the water is still falling"
    );

    ui.advance(0.0);
    assert!(
        ui.bounds_of("menu-item-litres").is_none(),
        "the rows are gone at once, so the page under them is live again"
    );
    ui.advance(0.02);
    assert!(ui.is_animating(), "while the water lets go and falls away");
    assert_ne!(sample(&mut ui, under)?, page);
    ui.run(0.6);
    assert_eq!(sample(&mut ui, under)?, page, "until nothing is left");
    assert_eq!(ui.compositor_frames(1.0)?, 0);
    Ok(())
}

#[rouge_core::test]
fn without_motion_a_menu_is_there_at_once() -> TestResult {
    let unit = signal("cfs");
    let mut ui = component_test().size(800.0, 400.0).build(move || {
        MotionScale::None.provide();
        units(unit)
    });
    ui.click_on("units")?;
    ui.advance(1.0 / 60.0);
    assert!(ui.bounds_of("menu-item-litres").is_some());
    assert!(!ui.is_animating(), "nothing pours");
    ui.run(0.6);
    assert_eq!(ui.compositor_frames(1.0)?, 0);
    Ok(())
}

#[rouge_core::test]
fn chips_segments_and_list_rows_ripple_by_default_and_selected_segment_icons_match_ink()
-> TestResult {
    let mut ui = component_test().size(400.0, 200.0).build(|| {
        view! {
            <div p=16.0 flex col gap=8.0>
                <div flex gap=8.0>
                    {chip("Today".to_owned()).test_id("today")}
                    {chip("Dry".to_owned()).ripple(false).test_id("dry")}
                </div>
                <segmented_control test_id="view">
                    <segment label="List" icon=IconName::List labelled selected=true test_id="list"/>
                    <segment label="Map" icon=IconName::Globe labelled selected=false test_id="map"/>
                </segmented_control>
                {list_row().selection(SelectionState::Selected).test_id("row").child(text("Readings"))}
            </div>
        }
    });
    for (id, ripples) in [
        ("today", true),
        ("dry", false),
        ("map", true),
        ("row", true),
    ] {
        let at = ui.center_of(id)?;
        ui.pointer_moved(at);
        ui.pointer_down(PointerButton::Primary);
        ui.pointer_up(PointerButton::Primary);
        ui.advance(0.1);
        assert_eq!(
            ui.bounds_of(&format!("{id}-ripple")).is_some(),
            ripples,
            "{id}"
        );
        ui.run(1.5);
    }

    let icon_rect = ui.rect_of("list-icon")?;
    let light = UiPalette::light().map(Color::from);
    let accent = light.accent.to_rgba8();
    let ink = light.accent_foreground.to_rgba8();
    let img = ui.render()?;
    let mut saw_ink = false;
    for y in (icon_rect.origin.y as u32)..(icon_rect.max().y as u32) {
        for x in (icon_rect.origin.x as u32)..(icon_rect.max().x as u32) {
            let px = img.pixel(x, y);
            if px != accent
                && px[0].abs_diff(ink[0]) <= 20
                && px[1].abs_diff(ink[1]) <= 20
                && px[2].abs_diff(ink[2]) <= 20
            {
                saw_ink = true;
            }
        }
    }
    assert!(
        saw_ink,
        "selected segment icon renders in accent foreground"
    );
    Ok(())
}

#[rouge_core::test]
fn a_floating_field_is_lit_by_caustics_just_outside_its_edge_until_it_lands() -> TestResult {
    for page in [Color::WHITE, Color::BLACK] {
        let floating = signal(false);
        let mut ui = component_test()
            .size(300.0, 100.0)
            .clear(page)
            .build(move || {
                let field = view! { <div w=200.0 h=40.0 bg=page test_id="field"/> };
                let field = afloat(
                    field,
                    Radius::Control,
                    || Caustics::new().drift(0.0),
                    move || floating.get(),
                );
                view! { <div p=20.0 flex size_full bg=page>{field}</div> }
            });
        let at = ui.rect_of("field")?;
        let ring: Vec<Point> = (1..8)
            .map(|along| Point::new(at.origin.x + 20.0 * along as f32, at.max().y + 1.0))
            .collect();
        let inside = Point::new(at.center().x, at.max().y - 4.0);
        let beyond = Point::new(at.center().x, at.max().y + 12.0);
        let read = |ui: &mut TestUi| {
            ring.iter()
                .map(|at| sample(ui, *at))
                .collect::<Result<Vec<_>, _>>()
        };
        let dry = read(&mut ui)?;
        let (within, past) = (sample(&mut ui, inside)?, sample(&mut ui, beyond)?);
        assert_eq!(ui.compositor_frames(1.0)?, 0, "a dry field draws nothing");

        floating.set(true);
        ui.run(1.0);
        assert_ne!(read(&mut ui)?, dry, "the light shows on a {page:?} page");
        assert_eq!(sample(&mut ui, inside)?, within, "the field itself is dry");
        assert_eq!(sample(&mut ui, beyond)?, past, "and the light stays close");
        assert_eq!(
            ui.compositor_frames(1.0)?,
            0,
            "without drift the light is still"
        );

        floating.set(false);
        ui.run(1.0);
        assert_eq!(read(&mut ui)?, dry, "the light ebbs away");
    }
    Ok(())
}

fn sample(ui: &mut TestUi, point: Point) -> Result<[u8; 4], TestError> {
    ui.pixel(point.x as u32, point.y as u32)
}

fn pouring(unit: Signal<&'static str>) -> TestUi {
    component_test()
        .size(800.0, 400.0)
        .clear(Color::WHITE)
        .build(move || units(unit))
}

fn units(unit: Signal<&'static str>) -> Div {
    let options =
        [("cfs", "cubic feet"), ("l/s", "litres")].map(|(value, label)| (value, label.to_owned()));
    view! {
        <div p=20.0 flex col size_full bg=Color::WHITE>
            <div test_id="units">{select(unit, options)}</div>
            <div h=120.0 bg=Color::BLUE/>
        </div>
    }
}
