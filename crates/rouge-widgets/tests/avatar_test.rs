use rouge_core::access::Role as AccessRole;
use rouge_core::testing::{TestResult, TestUi, assert_near};
use rouge_core::view;
use rouge_core::{Color, ImageData, Role, Styled, Theme, UiPalette, div};
use rouge_reactive::{Runtime, signal};
use rouge_widgets::testing::component_test;
use rouge_widgets::tokens::AVATAR_SIZE_SMALL;
use rouge_widgets::{Presence, avatar, avatar_group, format_names, identity_color};
use std::error::Error;

#[test]
fn an_avatar_shows_initials_or_an_image() -> TestResult {
    let _entered = Runtime::new().enter();
    let red = ImageData::rgba8(1, 1, vec![255, 0, 0, 255])?;
    let mut ui = component_test().size(200.0, 80.0).build(|| {
        view! {
            <div p=10.0 flex gap=8.0>
                <avatar name="ines okafor".to_owned() test_id="ines"/>
                <avatar name="Marek Havel".to_owned() test_id="marek" image=red avatar_size=40.0/>
            </div>
        }
    });
    ui.run(0.2);
    assert_eq!(ui.rect_of("ines")?.size.width, 28.0);
    assert!(ui.text_bounds("IO").is_some(), "two upper-case initials");
    let marek = ui.rect_of("marek")?;
    assert_eq!(marek.size.height, 40.0);
    assert!(
        ui.text_bounds("MH").is_none(),
        "the image replaces the initials"
    );
    let [red, green, _, _] = ui.pixel(marek.center().x as u32, marek.center().y as u32)?;
    assert!(red > 200 && green < 50, "the image fills the disc");
    assert_eq!(
        ui.pixel(marek.origin.x as u32, marek.origin.y as u32)?,
        ui.pixel(1, 1)?,
        "and is clipped to it"
    );
    Ok(())
}

#[test]
fn a_group_overlaps_its_avatars_and_counts_the_overflow() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = component_test().size(300.0, 80.0).build(|| {
        let people = [
            "Ines Okafor",
            "Marek Havel",
            "Yuki Tan",
            "Sal Choir",
            "Kofi Lund",
        ]
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            view! {
                <avatar name=name.to_owned() test_id={format!("person-{index}")}/>
            }
        });
        view! {
            <div p=10.0 flex>
                <avatar_group avatars=people max=3 test_id="people"/>
            </div>
        }
    });
    let (first, second) = (ui.rect_of("person-0")?, ui.rect_of("person-1")?);
    assert_eq!(
        second.origin.x,
        first.max().x - 4.0,
        "each overlaps the last"
    );
    assert!(
        ui.bounds_of("person-3").is_none(),
        "only max avatars are drawn"
    );
    assert!(ui.rect_of("people-overflow")?.origin.x > ui.rect_of("person-2")?.origin.x);
    assert!(ui.text_bounds("+2").is_some());
    Ok(())
}

#[test]
fn an_identity_tints_the_avatar_the_same_for_a_person_and_follows_the_theme() -> TestResult {
    let _entered = Runtime::new().enter();
    let (mut ui, (theme, priya)) = component_test().size(200.0, 60.0).build_with(|| {
        let root = view! {
            <div p=10.0 flex gap=8.0>
                <avatar name="Priya Nair".to_owned() identity="priya" test_id="first"/>
                <avatar name="Priya Nair".to_owned() identity="priya" test_id="again"/>
                <avatar name="Dan Reyes".to_owned() identity="dan" test_id="dan"/>
            </div>
        };
        (root, (Theme::current(), identity_color("priya")))
    });
    let first = fill_of(&mut ui, "first")?;
    assert_eq!(first, fill_of(&mut ui, "again")?, "one person, one colour");
    assert_ne!(
        first,
        fill_of(&mut ui, "dan")?,
        "another person, another slot"
    );
    let canvas = UiPalette::light().map(Color::from).canvas.to_rgba8();
    let accent = UiPalette::light().map(Color::from).accent.to_rgba8();
    let swatch = priya.get().to_rgba8();
    assert!(
        alignment(canvas, first, swatch) > 0.98 && alignment(canvas, first, accent) < 0.95,
        "the fill is Priya's swatch, not the accent, tinted over the canvas"
    );
    theme.set(UiPalette::dark());
    ui.run(0.3);
    assert_ne!(
        fill_of(&mut ui, "first")?,
        first,
        "dark swaps to the dark column"
    );
    Ok(())
}

#[test]
fn presence_shows_as_a_ringed_dot_and_is_named_for_assistive_tech() -> TestResult {
    let _entered = Runtime::new().enter();
    let presence = signal(Presence::Active);
    let mut ui = component_test().size(120.0, 80.0).build(move || {
        view! {
            <div p=10.0 flex size_full bg=Role::Chrome>
                <avatar name="Sana Haddad".to_owned() avatar_size=36.0 presence=presence ring=Role::Chrome
                     test_id="sana"/>
            </div>
        }
    });
    ui.run(0.3);
    let (at, dot) = (ui.rect_of("sana")?, ui.rect_of("sana-presence")?);
    assert_eq!(dot.size.width, 12.0, "an 8 px dot in a 2 px ring");
    assert_eq!(
        (dot.max().x, dot.max().y),
        (at.max().x + 2.0, at.max().y + 2.0),
        "it hangs off the corner"
    );
    let positive = UiPalette::light().map(Color::from).positive.to_rgba8();
    let (x, y) = (dot.center().x as u32, dot.center().y as u32);
    assert_near(ui.pixel(x, y)?, positive, "active is positive");
    let chrome = UiPalette::light().map(Color::from).chrome.to_rgba8();
    assert_near(
        ui.pixel(dot.origin.x as u32 + 1, y)?,
        chrome,
        "the ring is cut from the chrome",
    );
    ui.access_node(AccessRole::Image, "Sana Haddad, Active")?;
    presence.set(Presence::DoNotDisturb);
    ui.run(0.3);
    let destructive = UiPalette::light().map(Color::from).destructive.to_rgba8();
    assert_near(
        ui.pixel(x, y)?,
        destructive,
        "do not disturb is destructive",
    );
    presence.set(Presence::Away);
    ui.run(0.3);
    assert_near(ui.pixel(x, y)?, chrome, "away is hollow");
    ui.access_node(AccessRole::Image, "Sana Haddad, Away")?;
    Ok(())
}

#[test]
fn a_small_avatar_shows_one_initial() -> TestResult {
    let _entered = Runtime::new().enter();
    let mut ui = component_test().size(100.0, 40.0).build(|| {
        view! {
            <div p=10.0 flex>
                <avatar name="Maya Okafor".to_owned() avatar_size=AVATAR_SIZE_SMALL/>
            </div>
        }
    });
    ui.run(0.2);
    assert!(ui.text_bounds("M").is_some());
    assert!(ui.text_bounds("MO").is_none());
    Ok(())
}

#[test]
fn names_read_as_a_sentence_and_collapse_past_three() {
    let names = [
        "Maya Okafor",
        "Dan Reyes",
        "Priya Nair",
        "Tom Lindqvist",
        "Sana Haddad",
    ];
    assert_eq!(format_names(&names[..0]), "");
    assert_eq!(format_names(&names[..1]), "Maya Okafor");
    assert_eq!(format_names(&names[..2]), "Maya Okafor and Dan Reyes");
    assert_eq!(
        format_names(&names[..3]),
        "Maya Okafor, Dan Reyes, and Priya Nair"
    );
    assert_eq!(format_names(names), "Maya Okafor, Dan Reyes, and 3 others");
}

fn fill_of(ui: &mut TestUi, id: &str) -> Result<[u8; 4], Box<dyn Error>> {
    let at = ui.rect_of(id)?;
    Ok(ui.pixel(at.origin.x as u32 + 6, at.center().y as u32)?)
}

fn alignment(canvas: [u8; 4], tinted: [u8; 4], ink: [u8; 4]) -> f32 {
    let toward = |color: [u8; 4]| {
        let delta: Vec<f32> = (0..3)
            .map(|channel| f32::from(color[channel]) - f32::from(canvas[channel]))
            .collect();
        let length = delta
            .iter()
            .map(|channel| channel * channel)
            .sum::<f32>()
            .sqrt();
        delta.into_iter().map(move |channel| channel / length)
    };
    toward(tinted).zip(toward(ink)).map(|(a, b)| a * b).sum()
}
