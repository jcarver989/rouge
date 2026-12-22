use rouge_core::access::{Action, Role as AccessRole};
use rouge_core::testing::TestResult;
use rouge_core::view;
use rouge_core::{Styled, div};
use rouge_reactive::{memo, signal};
use rouge_widgets::testing::component_test;
use rouge_widgets::{CustomEmoji, emoji_picker};

#[rouge_core::test]
fn the_picker_leads_with_frequent_emoji_in_an_eight_column_grid_and_picks_on_click() -> TestResult {
    let picked = signal(Vec::<String>::new());
    let mut ui = component_test().size(400.0, 500.0).build(move || {
        view! {
            <div p=10.0 flex>
                <emoji_picker on_pick={move |emoji: String| picked.update(|all| all.push(emoji))}
                     frequent={vec!["fire", "tada", "eyes"]} test_id="emoji"/>
            </div>
        }
    });
    ui.run_until_idle()?;
    assert_eq!(
        ui.rect_of("emoji")?.size.width,
        280.0,
        "eight 32 px cells inside a 12 px inset"
    );
    assert!(ui.text_bounds("Frequently used").is_some());
    let (first, second) = (ui.rect_of("emoji-fire")?, ui.rect_of("emoji-tada")?);
    assert_eq!(first.size.width, 32.0);
    assert_eq!(
        second.origin.x - first.origin.x,
        32.0,
        "cells sit edge to edge"
    );
    ui.click_on("emoji-tada")?;
    assert_eq!(picked.get(), ["🎉"]);
    ui.perform(AccessRole::Button, "Smileys & emotion", Action::Click)?;
    ui.run_until_idle()?;
    assert!(
        ui.text_bounds("Smileys & emotion").is_some(),
        "a tab switches category"
    );
    let smileys = [
        "grinning",
        "smiley",
        "smile",
        "grin",
        "laughing",
        "sweat_smile",
        "rofl",
        "joy",
    ];
    let row = smileys.map(|code| ui.rect_of(&format!("emoji-{code}")));
    let row: Vec<_> = row.into_iter().collect::<Result<_, _>>()?;
    assert!(
        row.iter().all(|cell| cell.origin.y == row[0].origin.y),
        "eight to a row"
    );
    let ninth = ui.rect_of("emoji-slightly_smiling_face")?;
    assert!(ninth.origin.y > row[0].origin.y);
    Ok(())
}

#[rouge_core::test]
fn the_grid_and_search_offer_emoji_through_version_17() -> TestResult {
    let mut ui = component_test().size(400.0, 500.0).build(|| {
        view! { <emoji_picker on_pick={|_: String| ()} test_id="emoji"/> }
    });
    ui.run_until_idle()?;
    assert!(ui.text_bounds("🫠").is_some());
    assert!(ui.text_bounds("🫫").is_none());
    ui.type_text("cracking");
    ui.run_until_idle()?;
    assert!(ui.text_bounds("No emoji found").is_some());
    ui.press("cmd-a backspace");
    ui.type_text("distorted face");
    ui.run_until_idle()?;
    assert!(ui.text_bounds("🫪").is_some());
    Ok(())
}

#[rouge_core::test]
fn typing_on_open_filters_by_name_and_enter_picks_the_highlighted_emoji() -> TestResult {
    let picked = signal(Vec::<String>::new());
    let mut ui = component_test().size(400.0, 500.0).build(move || {
        let image = memo(|| None);
        let emoji = move |name: &str| CustomEmoji {
            name: name.into(),
            image,
        };
        let custom = memo(move || Vec::from(["tang", "z_q", "azq", "team_zq"].map(emoji)));
        let pick = move |emoji: String| picked.update(|all| all.push(emoji));
        view! { <emoji_picker custom=custom on_pick=pick test_id="emoji"/> }
    });
    ui.run_until_idle()?;
    ui.type_text(":TADA:");
    ui.run_until_idle()?;
    assert!(ui.bounds_of("emoji-tada").is_some());
    assert!(ui.bounds_of("emoji-dog").is_none());
    assert!(ui.text_bounds(":tada:").is_some());
    ui.press("enter cmd-a backspace");
    assert_eq!(picked.get(), ["🎉"]);
    ui.type_text("heart");
    ui.run_until_idle()?;
    ui.press("down enter cmd-a backspace");
    assert_eq!(picked.get().len(), 2, "down moves a row and enter picks it");
    picked.set(Vec::new());
    for query in ["th", "ta", "thu", "tang", "party popper", "zq"] {
        ui.type_text(query);
        ui.run_until_idle()?;
        ui.press("enter cmd-a backspace");
    }
    assert_eq!(
        picked.get(),
        ["3️⃣", "🌮", "👍", ":tang:", "🎉", ":team_zq:"]
    );
    ui.type_text("roflrolling");
    ui.run_until_idle()?;
    assert!(ui.text_bounds("No emoji found").is_some());
    Ok(())
}

#[rouge_core::test]
fn arrow_keys_walk_the_grid_by_cell_and_by_row() -> TestResult {
    let picked = signal(Vec::<String>::new());
    let mut ui = component_test().size(400.0, 500.0).build(move || {
        view! {
            <div p=10.0 flex>
                <emoji_picker on_pick={move |emoji: String| picked.update(|all| all.push(emoji))}
                     frequent={vec!["fire", "tada", "eyes"]} test_id="emoji"/>
            </div>
        }
    });
    ui.run_until_idle()?;
    ui.click_on("emoji-search")?;
    ui.press("right right left enter");
    assert_eq!(picked.get(), ["🎉"]);
    Ok(())
}

#[rouge_core::test]
fn switching_category_builds_only_the_rows_in_view() -> TestResult {
    let mut ui = component_test().size(400.0, 500.0).build(move || {
        view! { <emoji_picker on_pick={|_: String| ()} test_id="emoji"/> }
    });
    let (switched, work) =
        ui.measure(|ui| ui.perform(AccessRole::Button, "People & body", Action::Click))?;
    assert!(switched?);
    work.at_most(&[
        ("elements_created", 200),
        ("elements_painted", 260),
        ("layout_computations", 700),
    ])?;
    Ok(())
}
