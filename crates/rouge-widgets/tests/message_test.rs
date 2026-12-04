use rouge_core::access::{Action, Role as AccessRole};
use rouge_core::testing::{TestError, TestResult, TestUi, assert_near, counter};
use rouge_core::view;
use rouge_core::{Color, InputKind, Point, Rect, Styled, TouchPhase, UiPalette, View, div, text};
use rouge_reactive::{Runtime, signal};
use rouge_widgets::testing::component_test;
use rouge_widgets::{
    Delivery, IconName, MenuItem, MessageMark, chip, context_menu, message_actions, message_row,
    reactions, row_action,
};

#[test]
fn a_message_names_its_author_beside_their_avatar_and_a_continuation_shows_the_time_on_hover()
-> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = component_test().size(480.0, 200.0).build(|| {
        view! {
            <div p=10.0 flex col w_full>
                <message_row author="Maya Okafor" time="16:02" identity="maya" test_id="first">
                     {text("Pushed the first pass of the message row.")}
                </message_row>
                <message_row author="Maya Okafor" time="16:03" identity="maya" grouped=true test_id="next">
                     {text("Hover a grouped row to see its timestamp.")}
                </message_row>
            </div>
        }
    });
    ui.run(0.3);
    let (first, next) = (ui.rect_of("first")?, ui.rect_of("next")?);
    let name = ui.text_bounds("Maya Okafor").ok_or("the author is named")?;
    assert!(ui.text_bounds("MO").is_some(), "beside their avatar");
    let body = ui.text_bounds("Pushed the first pass").ok_or("the body")?;
    assert!(
        body.origin.y >= name.max().y - 1.0,
        "the body sits under the name"
    );
    assert!(
        body.origin.x > first.origin.x + 36.0,
        "past the avatar's gutter"
    );
    let continued = ui
        .text_bounds("Hover a grouped row")
        .ok_or("the continuation")?;
    assert_eq!(
        continued.origin.x, body.origin.x,
        "a continuation keeps the gutter"
    );
    let time = ui.text_bounds("16:03").ok_or("its time is laid out")?;
    let hidden = pixel_at(&mut ui, time)?;
    ui.pointer_moved(next.center());
    ui.run(0.3);
    assert_ne!(
        pixel_at(&mut ui, time)?,
        hidden,
        "and shows in the gutter on hover"
    );
    assert_eq!(ui.bounds_of_all("next").len(), 1);
    Ok(())
}

#[test]
fn marks_tint_the_row_and_a_mention_or_selection_draws_a_bar_at_its_edge() -> TestResult {
    let _entered = Runtime::new().enter();
    let mark = signal(MessageMark::Mention);
    let mut ui = component_test()
        .size(400.0, 100.0)
        .clear(Color::WHITE)
        .build(move || {
            view! {
                <div p=10.0 flex col w_full>
                    <message_row author="Tom Lindqvist" time="11:32" mark=mark test_id="row">
                         {text("can you review the token additions?")}
                    </message_row>
                </div>
            }
        });
    let row = ui.rect_of("row")?;
    let palette = UiPalette::light().map(Color::from);
    let (edge, inside) = (
        (row.origin.x as u32, row.center().y as u32),
        (row.max().x as u32 - 6, row.center().y as u32),
    );
    assert_near(
        ui.pixel(edge.0, edge.1)?,
        palette.warning.to_rgba8(),
        "a mention bar",
    );
    let [red, green, blue, _] = ui.pixel(inside.0, inside.1)?;
    assert!(
        red > blue && green > blue,
        "and a warm tint: {red} {green} {blue}"
    );
    mark.set(MessageMark::Selected);
    ui.run(0.3);
    assert_near(
        ui.pixel(edge.0, edge.1)?,
        palette.accent.to_rgba8(),
        "a selection bar",
    );
    mark.set(MessageMark::Highlighted);
    ui.run(0.3);
    let [red, green, _, _] = ui.pixel(edge.0, edge.1)?;
    assert!(green > red, "a highlight is an accent tint with no bar");
    mark.set(MessageMark::None);
    ui.run(0.3);
    assert_eq!(ui.pixel(inside.0, inside.1)?, [255; 4], "rest is clear");
    Ok(())
}

#[test]
fn a_pending_message_says_so_and_a_failed_one_offers_retry_and_dismiss() -> TestResult {
    let _entered = Runtime::new().enter();
    let delivery = signal(Delivery::Sending);
    let ((retries, retry), (dismissals, dismiss)) = (counter(), counter());
    let mut ui = component_test().size(400.0, 120.0).build(move || {
        view! {
            <div p=10.0 flex col w_full>
                <message_row author="You" time="11:36" delivery=delivery on_retry=retry on_dismiss=dismiss
                     test_id="mine">
                    {text("Looking now.")}
                </message_row>
            </div>
        }
    });
    ui.run(0.3);
    assert!(ui.text_bounds("Sending…").is_some());
    assert!(ui.bounds_of("mine-retry").is_none());
    delivery.set(Delivery::Failed("connection lost".to_owned()));
    ui.run(0.3);
    assert!(ui.text_bounds("Sending…").is_none());
    assert!(ui.text_bounds("Failed: connection lost").is_some());
    ui.click_on("mine-retry")?;
    ui.click_on("mine-dismiss")?;
    assert_eq!((retries.get(), dismissals.get()), (1, 1));
    delivery.set(Delivery::Sent);
    ui.run(0.3);
    assert!(
        ui.bounds_of("mine-retry").is_none(),
        "a sent message is plain again"
    );
    Ok(())
}

#[test]
fn the_action_bar_shows_over_the_rows_top_edge_while_hovered() -> TestResult {
    let _entered = Runtime::new().enter();
    let ((replies, reply), reacted) = (counter(), signal(Vec::<String>::new()));
    let mut ui = component_test().size(480.0, 160.0).build(move || {
        let replying = [
            row_action("Reply in thread", reply)
                .icon(IconName::MessageCircle)
                .test_id("reply"),
            row_action("More", || {}).icon(IconName::Ellipsis),
        ];
        let actions = view! {
            <message_actions actions=replying quick={["👍", "🎉"].map(String::from).into()}
                 on_react={move |emoji: String| reacted.update(|all| all.push(emoji))} test_id="actions"/>
        }
        .into_any();
        view! {
            <div pt=40.0 px=10.0 flex col w_full>
                <message_row author="Dan Reyes" time="09:14" actions=actions test_id="row">
                     {text("Does the composer keep its radius when it docks?")}
                </message_row>
            </div>
        }
    });
    ui.run(0.3);
    let (row, bar) = (ui.rect_of("row")?, ui.rect_of("actions")?);
    assert!(
        bar.origin.y < row.origin.y && bar.max().y > row.origin.y,
        "it straddles the top edge"
    );
    assert!(bar.max().x <= row.max().x, "at the trailing end");
    let reply_at = ui.rect_of("reply")?;
    let resting = pixel_at(&mut ui, reply_at)?;
    ui.pointer_moved(Point::new(row.center().x - 100.0, row.center().y));
    ui.run(0.5);
    assert_ne!(
        pixel_at(&mut ui, reply_at)?,
        resting,
        "hovering the row shows it"
    );
    ui.click_on("reply")?;
    assert_eq!(replies.get(), 1);
    ui.access_node(AccessRole::Button, "React with 🎉")?;
    ui.perform(AccessRole::Button, "React with 🎉", Action::Click)?;
    assert_eq!(reacted.get(), vec!["🎉".to_owned()]);
    Ok(())
}

#[test]
fn moving_between_rows_hands_the_action_bar_over_without_a_fading_trail() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = component_test().size(480.0, 240.0).build(move || {
        let row = |id: &'static str, said: &'static str| {
            let reply = [row_action("Reply in thread", || {})
                .icon(IconName::MessageCircle)
                .test_id(format!("{id}-reply"))];
            let actions = view! { <message_actions actions=reply/> }.into_any();
            view! {
                <message_row author="Maya Okafor" time="16:02" actions test_id=id>{text(said)}</message_row>
            }
        };
        view! {
            <div pt=40.0 px=10.0 flex col gap=24.0 w_full>
                {row("first", "Pushed the first pass of the message row.")}
                {row("second", "Hover a grouped row to see its timestamp.")}
            </div>
        }
    });
    ui.run(0.3);
    let (first, second) = (ui.rect_of("first")?, ui.rect_of("second")?);
    let reply = ui.rect_of("first-reply")?;
    let resting = pixel_at(&mut ui, reply)?;
    ui.pointer_moved(Point::new(first.center().x - 100.0, first.center().y));
    ui.advance(1.0 / 60.0);
    assert_ne!(
        pixel_at(&mut ui, reply)?,
        resting,
        "the bar shows on the next frame"
    );
    ui.pointer_moved(Point::new(second.center().x - 100.0, second.center().y));
    ui.advance(1.0 / 60.0);
    assert_eq!(
        pixel_at(&mut ui, reply)?,
        resting,
        "and leaves the row the pointer left at once"
    );
    assert!(!ui.is_animating(), "nothing is left fading");
    Ok(())
}

#[test]
fn on_touch_there_is_no_action_bar_and_a_context_menu_holds_the_actions() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = component_test()
        .size(390.0, 700.0)
        .input(InputKind::Touch)
        .build(move || {
            let row = view! {
                <message_row author="Priya Nair" time="10:20" test_id="row"
                     actions={view! { <message_actions actions={[row_action("More", || {}).test_id("more")]}/> }.into_any()}>
                     {text("Screens from the compact layout.")}
                </message_row>
            };
            let items = [MenuItem::callback("Reply in thread", || {})];
            view! {
                <div p=10.0 flex col size_full>
                    <context_menu items>{row}</context_menu>
                </div>
            }
        });
    ui.run(0.3);
    assert!(ui.bounds_of("more").is_none(), "no hover bar on touch");
    let at = ui.center_of("row")?;
    ui.touch(TouchPhase::Start, at);
    ui.run(1.5);
    assert!(
        ui.bounds_of("menu-item-Reply in thread").is_some(),
        "a long press opens the actions"
    );
    ui.touch(TouchPhase::End, at);
    Ok(())
}

#[test]
fn reactions_wrap_as_small_chips_selected_where_you_reacted_and_end_with_an_add_button()
-> TestResult {
    let _entered = Runtime::new().enter();
    let (mine, adds) = (signal(true), counter());
    let (added, add) = adds;
    let mut ui = component_test().size(400.0, 100.0).build(move || {
        let chips = [
            chip("🎉".to_owned())
                .count(4usize)
                .selected(mine)
                .on_click(move || mine.toggle())
                .test_id("tada"),
            chip("👀".to_owned()).count(2usize).test_id("eyes"),
        ];
        view! {
            <div p=10.0 flex>
                <reactions chips=chips on_add=add test_id="reactions"/>
            </div>
        }
    });
    ui.run(0.3);
    let (eyes, plus) = (ui.rect_of("eyes")?, ui.rect_of("reactions-add")?);
    assert!(plus.origin.x > eyes.max().x);
    assert!(ui.text_bounds("4").is_some());
    ui.click_on("tada")?;
    assert!(!mine.get(), "clicking your reaction takes it back");
    ui.click_on("reactions-add")?;
    assert_eq!(added.get(), 1);
    Ok(())
}

fn pixel_at(ui: &mut TestUi, at: Rect) -> Result<[u8; 4], TestError> {
    ui.pixel(at.center().x as u32, at.center().y as u32)
}
