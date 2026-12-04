use rouge_core::testing::{TestResult, assert_near, counter};
use rouge_core::view;
use rouge_core::{Color, Styled, UiPalette, div};
use rouge_reactive::{Runtime, signal};
use rouge_widgets::testing::component_test;
use rouge_widgets::tokens::MotionScale;
use rouge_widgets::{avatar, date_divider, thread_summary, typing_indicator, unread_divider};

#[test]
fn a_thread_summary_counts_replies_and_lifts_onto_an_elevated_fill_when_hovered() -> TestResult {
    let _entered = Runtime::new().enter();
    let (opened, open) = counter();
    let mut ui = component_test()
        .size(480.0, 80.0)
        .clear(Color::WHITE)
        .build(move || {
            let people = ["Maya Okafor", "Priya Nair"].map(|name| avatar(name.to_owned()));
            view! {
                <div p=10.0 flex>
                    <thread_summary people replies=4 last="today at 09:41" on_click=open test_id="thread"/>
                </div>
            }
        });
    ui.run(0.3);
    let at = ui.rect_of("thread")?;
    assert!(ui.text_bounds("4 replies").is_some());
    assert!(ui.text_bounds("Last reply today at 09:41").is_some());
    let probe = (at.center().x as u32, at.origin.y as u32);
    let resting = ui.pixel(probe.0, probe.1)?;
    ui.pointer_moved(at.center());
    ui.run(0.3);
    assert_ne!(
        ui.pixel(probe.0, probe.1)?,
        resting,
        "hover lifts it onto a bordered fill"
    );
    ui.click_on("thread")?;
    assert_eq!(opened.get(), 1);
    Ok(())
}

#[test]
fn dividers_draw_hairlines_and_the_unread_one_is_the_accent() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = component_test()
        .size(400.0, 120.0)
        .clear(Color::WHITE)
        .build(|| {
            view! {
                <div p=10.0 flex col w_full>
                    <div test_id="date"><date_divider label="Today"/></div>
                    <div test_id="new"><unread_divider/></div>
                </div>
            }
        });
    let (date, new) = (ui.rect_of("date")?, ui.rect_of("new")?);
    assert!(ui.text_bounds("Today").is_some());
    let label = ui.text_bounds("New").ok_or("the unread label")?;
    assert!(
        label.max().x > new.max().x - 40.0,
        "the label sits at the trailing end"
    );
    let palette = UiPalette::light().map(Color::from);
    assert_near(
        ui.pixel(new.origin.x as u32 + 20, new.center().y as u32)?,
        palette.accent.to_rgba8(),
        "the unread rule is the accent",
    );
    let [red, green, blue, _] = ui.pixel(date.origin.x as u32 + 20, date.center().y as u32)?;
    assert!(
        red < 255 && red.abs_diff(green) < 6 && green.abs_diff(blue) < 6,
        "the date rule is a neutral hairline"
    );
    Ok(())
}

#[test]
fn typing_names_who_and_only_moves_while_someone_is_typing() -> TestResult {
    let _entered = Runtime::new().enter();
    let people = signal(vec!["Priya".to_owned()]);
    let mut ui = component_test().size(300.0, 60.0).build(move || {
        view! { <div p=10.0><typing_indicator people=people test_id="typing"/></div> }
    });
    ui.run(0.3);
    let line = ui.rect_of("typing")?;
    assert!(ui.text_bounds("Priya is typing…").is_some());
    assert!(ui.is_animating(), "the dots pulse");
    people.set(vec!["Priya".to_owned(), "Dan".to_owned()]);
    ui.run(0.3);
    assert!(ui.text_bounds("Priya and Dan are typing…").is_some());
    people.set(vec!["Priya".to_owned(), "Dan".to_owned(), "Leo".to_owned()]);
    ui.run(0.3);
    assert!(ui.text_bounds("Several people are typing…").is_some());
    people.set(Vec::new());
    ui.run(0.3);
    assert_eq!(
        ui.rect_of("typing")?,
        line,
        "the line keeps its height when nobody types"
    );
    assert!(!ui.is_animating(), "and stops moving");
    Ok(())
}

#[test]
fn typing_dots_hold_still_when_motion_is_reduced() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = component_test().size(300.0, 60.0).build(move || {
        MotionScale::None.provide();
        view! { <div p=10.0><typing_indicator people={vec!["Priya".to_owned()]}/></div> }
    });
    ui.run(0.3);
    assert!(ui.text_bounds("Priya is typing…").is_some());
    assert!(!ui.is_animating());
    Ok(())
}
