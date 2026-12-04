use rouge_core::access::Role as AccessRole;
use rouge_core::testing::{TestResult, TestUi, assert_near, counter};
use rouge_core::view;
use rouge_core::{Color, Role, Styled, UiPalette, View, div, text};
use rouge_reactive::{Runtime, signal};
use rouge_widgets::testing::component_test;
use rouge_widgets::{
    FadeEdge, IconName, Presence, avatar, avatar_group, channel_header, channel_row, icon_button,
    scroll_edge,
};
use std::error::Error;

#[test]
fn a_channel_row_strengthens_its_label_while_unread_and_counts_mentions_in_place_of_the_dot()
-> TestResult {
    let _entered = Runtime::new().enter();
    let (unread, mentions, selected) = (signal(false), signal(0usize), signal(false));
    let (opened, open) = counter();
    let mut ui = component_test()
        .size(272.0, 120.0)
        .clear(Color::WHITE)
        .build(move || {
            view! {
                <div p=8.0 flex col w_full bg=Role::Chrome>
                    <channel_row name="eng-render" unread=unread mentions=mentions selected=selected
                         on_click=open test_id="render"/>
                    <channel_row name="random" muted=true test_id="random"/>
                </div>
            }
        });
    let row = ui.rect_of("render")?;
    let resting = ink_of(&mut ui, "eng-render")?;
    unread.set(true);
    ui.run(0.3);
    let unread_ink = ink_of(&mut ui, "eng-render")?;
    assert!(
        darkness(unread_ink) > darkness(resting),
        "unread reads at full strength"
    );
    let accent = UiPalette::light().map(Color::from).accent.to_rgba8();
    let dot = (row.max().x as u32 - 12, row.center().y as u32);
    assert_near(
        ui.pixel(dot.0, dot.1)?,
        accent,
        "an unread dot at the trailing edge",
    );
    mentions.set(3);
    ui.run(0.3);
    assert!(ui.text_bounds("3").is_some(), "mentions are counted");
    selected.set(true);
    ui.run(0.3);
    let [red, green, _, _] = ink_of(&mut ui, "eng-render")?;
    assert!(green > red, "the selected row is the accent");
    ui.click_on("render")?;
    assert_eq!(opened.get(), 1);
    ui.access_node(AccessRole::Link, "eng-render")?;
    Ok(())
}

#[test]
fn a_direct_message_leads_with_the_persons_small_avatar_and_presence() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = component_test().size(272.0, 60.0).build(|| {
        let dan = avatar("Dan Reyes".to_owned())
            .identity("dan")
            .presence(Presence::Away);
        view! {
            <div p=8.0 flex col w_full>
                <channel_row name="Dan Reyes" avatar=dan draft=true test_id="dan"/>
            </div>
        }
    });
    ui.run(0.3);
    assert!(
        ui.text_bounds("D").is_some(),
        "one initial at the small size"
    );
    ui.access_node(AccessRole::Image, "Dan Reyes, Away")?;
    Ok(())
}

#[test]
fn the_channel_header_floats_glass_groups_over_a_fading_edge() -> TestResult {
    let _entered = Runtime::new().enter();
    let (opened, open) = counter();
    let mut ui = component_test()
        .size(640.0, 200.0)
        .clear(Color::WHITE)
        .build(move || {
            let members =
                avatar_group(["Maya Okafor", "Dan Reyes"].map(|name| avatar(name.to_owned())))
                    .ring(Role::Elevated);
            let actions = [(IconName::Search, "Search"), (IconName::Pin, "Pinned")]
                .map(|(icon, label)| icon_button(icon, label.to_owned()).into_any());
            let header = view! {
                <channel_header title="design-system" icon=IconName::Hash
                     topic="Tokens, widgets and the gallery" members={members.into_any()}
                     actions={actions.into()} on_open=open test_id="header"/>
            };
            view! {
                <div relative size_full>
                    <div absolute top=0.0 left=0.0 right=0.0 h=48.0 bg=0x000000>
                        {text("under the header").text_color(Color::WHITE)}
                    </div>
                    {header}
                </div>
            }
        });
    ui.run(0.3);
    let actions = ui.rect_of("header-actions")?;
    assert!(actions.max().x <= 616.0 && actions.origin.x > ui.rect_of("header-members")?.max().x);
    assert!(ui.text_bounds("Tokens, widgets and the gallery").is_some());
    let [red, ..] = ui.pixel(300, 2)?;
    assert!(
        red > 200,
        "the edge fades what scrolls under it toward the canvas"
    );
    ui.click_on("header-title")?;
    assert_eq!(opened.get(), 1);
    Ok(())
}

#[test]
fn a_bottom_scroll_edge_is_solid_at_the_edge_and_clear_at_its_reach() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = component_test().size(100.0, 100.0).build(|| {
        div()
            .relative()
            .size_full()
            .bg(0x000000)
            .child(scroll_edge(FadeEdge::Bottom, 10.0, 40.0))
    });
    let canvas = UiPalette::light().map(Color::from).canvas.to_rgba8();
    assert_near(ui.pixel(50, 98)?, canvas, "solid at the edge");
    assert_eq!(ui.pixel(50, 40)?, [0, 0, 0, 255], "clear past its reach");
    Ok(())
}

fn ink_of(ui: &mut TestUi, label: &str) -> Result<[u8; 4], Box<dyn Error>> {
    let at = ui.text_bounds(label).ok_or("the label")?;
    let image = ui.render()?;
    let darkest = (at.origin.y as u32..at.max().y as u32)
        .flat_map(|y| (at.origin.x as u32..at.max().x as u32).map(move |x| (x, y)))
        .map(|(x, y)| image.pixel(x, y))
        .max_by_key(|pixel| darkness(*pixel))
        .ok_or("pixels")?;
    Ok(darkest)
}

fn darkness(pixel: [u8; 4]) -> u32 {
    765 - pixel[..3]
        .iter()
        .map(|channel| u32::from(*channel))
        .sum::<u32>()
}
