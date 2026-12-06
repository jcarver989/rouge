use crate::common::{open, plays, sample, show, themed};
use rouge::core::testing::TestResult;
use rouge::core::{InputKind, Point, Styled, div, text, window_handle};
use rouge::persist::MemoryStorage;
use rouge::reactive::signal;
use rouge::widgets::testing::component_test;
use rouge::widgets::tokens::BASE_SIZE;
use rouge::widgets::{button, sheet};
use rouge_stories::{Controls, Frame, Stories, StoriesError};
use std::rc::Rc;

#[rouge::test]
fn the_first_story_is_shown_and_choosing_another_replaces_it() -> TestResult {
    let script = r#"
        expect text wb-title "Buttons/Counter"
        expect exists count
        click wb-story-buttons-plain
        run 1
        expect text wb-title "Buttons/Plain"
        expect exists plain
        expect missing count
    "#;
    plays(&mut open(sample()), script)
}

#[rouge::test]
fn stories_are_listed_under_their_group_and_a_group_folds_away() -> TestResult {
    let mut ui = open(sample());
    let (group, story) = (
        ui.rect_of("wb-group-buttons")?,
        ui.rect_of("wb-story-buttons-plain")?,
    );
    assert!(story.origin.y > group.origin.y);
    let script = r"
        expect exists wb-story-canvas
        click wb-group-buttons
        run 1
        expect missing wb-story-buttons-plain
        expect exists wb-story-layout-presentation
        click wb-group-buttons
        run 1
        expect exists wb-story-buttons-plain
    ";
    plays(&mut ui, script)
}

#[rouge::test]
fn typing_in_the_search_field_keeps_only_the_stories_that_match() -> TestResult {
    let script = r"
        click wb-search
        type presen
        run 1
        expect exists wb-story-layout-presentation
        expect missing wb-story-buttons-plain
        expect missing wb-story-canvas
    ";
    plays(&mut open(sample()), script)
}

#[rouge::test]
fn a_phone_frame_with_touch_input_gives_the_story_a_compact_touch_presentation() -> TestResult {
    let mut ui = open(sample());
    let script = r#"
        click wb-story-layout-presentation
        run 1
        expect text presentation "Pointer Regular"
        click wb-frame-phone
        run 1
        expect text presentation "Pointer Compact"
        click wb-input-touch
        run 1
        expect text presentation "Touch Compact"
    "#;
    plays(&mut ui, script)?;
    let stage = ui.rect_of("wb-stage")?;
    assert_eq!((stage.size.width, stage.size.height), (390.0, 844.0));
    plays(
        &mut ui,
        "click wb-frame-fit\nrun 1\nexpect text presentation \"Touch Regular\"",
    )
}

#[rouge::test]
fn the_appearance_switch_changes_the_palette_the_story_draws_with() -> TestResult {
    let mut ui = open(sample());
    let mut seen = Vec::new();
    for step in [
        "wb-story-canvas",
        "wb-appearance-dark",
        "wb-appearance-light",
    ] {
        plays(&mut ui, &format!("click {step}\nrun 1"))?;
        seen.push(ui.text_of("canvas").ok_or("canvas")?);
    }
    assert_ne!(seen[0], seen[1]);
    assert_eq!(seen[0], seen[2]);
    Ok(())
}

#[rouge::test]
fn a_saved_story_and_its_saved_settings_are_restored_unless_code_sets_them() -> TestResult {
    let storage = MemoryStorage::default();
    storage.insert("story", "\"layout-presentation\"");
    storage.insert("frame", "\"Desktop\"");
    storage.insert("touch", "true");
    let saved = || sample().storage(Rc::new(storage.clone()));
    let script = r#"
        expect text wb-title "Layout/Presentation"
        expect text presentation "Touch Regular"
    "#;
    plays(&mut open(saved()), script)?;
    let script = "expect text presentation \"Touch Compact\"";
    plays(&mut open(saved().frame(Frame::Phone)), script)
}

#[rouge::test]
fn choosing_a_story_and_changing_a_control_are_saved() -> TestResult {
    let storage = MemoryStorage::default();
    let mut ui = open(sample().storage(Rc::new(storage.clone())));
    plays(
        &mut ui,
        "click wb-control-disabled\nclick wb-story-buttons-plain\nrun 1",
    )?;
    drop(ui);
    assert_eq!(storage.get("story").as_deref(), Some("\"buttons-plain\""));
    assert_eq!(
        storage.get("control-buttons-counter-disabled").as_deref(),
        Some("true")
    );
    Ok(())
}

#[rouge::test]
fn a_saved_story_that_no_longer_exists_falls_back_to_the_first() -> TestResult {
    let storage = MemoryStorage::default();
    storage.insert("story", "\"removed\"");
    let mut ui = open(sample().storage(Rc::new(storage)));
    plays(&mut ui, "expect text wb-title \"Buttons/Counter\"")
}

#[rouge::test]
fn the_sidebar_and_the_panel_fold_away_and_give_the_stage_their_room() -> TestResult {
    let mut ui = open(sample());
    let before = ui.rect_of("wb-stage")?;
    plays(
        &mut ui,
        "click wb-hide-sidebar\nclick wb-toggle-panel\nrun 1",
    )?;
    let after = ui.rect_of("wb-stage")?;
    assert_eq!(ui.bounds_of("wb-sidebar"), None);
    assert_eq!(ui.rect_of("wb-panel")?.size.height, 0.0);
    let grown = (
        after.size.width - before.size.width,
        after.size.height - before.size.height,
    );
    assert_eq!(grown, (264.0, 240.0));
    plays(
        &mut ui,
        "click wb-show-sidebar\nclick wb-toggle-panel\nrun 1",
    )?;
    assert_eq!(ui.rect_of("wb-stage")?, before);
    Ok(())
}

#[rouge::test]
fn dragging_a_divider_resizes_the_sidebar_and_the_panel_within_their_limits() -> TestResult {
    let mut ui = open(sample());
    let (sidebar, panel) = (ui.rect_of("wb-sidebar")?, ui.rect_of("wb-panel")?);
    let edge = Point::new(sidebar.max().x - 2.0, sidebar.center().y);
    ui.drag(edge, Point::new(edge.x + 100.0, edge.y));
    assert_eq!(ui.rect_of("wb-sidebar")?.size.width, 364.0);
    let top = Point::new(panel.center().x, panel.origin.y + 2.0);
    ui.drag(top, Point::new(top.x, top.y - 160.0));
    let taller = ui.rect_of("wb-panel")?;
    assert_eq!(taller.size.height, 400.0);
    let top = Point::new(taller.center().x, taller.origin.y + 2.0);
    ui.drag(top, Point::new(top.x, taller.max().y));
    assert_eq!(ui.rect_of("wb-panel")?.size.height, 96.0);
    Ok(())
}

#[rouge::test]
fn the_layout_of_the_workbench_is_saved_and_restored() -> TestResult {
    let storage = MemoryStorage::default();
    storage.insert("sidebar", "false");
    storage.insert("panel-height", "320.0");
    let mut ui = open(sample().storage(Rc::new(storage.clone())));
    assert_eq!(ui.bounds_of("wb-sidebar"), None);
    assert_eq!(ui.rect_of("wb-panel")?.size.height, 320.0);
    plays(
        &mut ui,
        "click wb-show-sidebar\nclick wb-toggle-panel\nrun 1",
    )?;
    drop(ui);
    assert_eq!(storage.get("sidebar").as_deref(), Some("true"));
    assert_eq!(storage.get("panel").as_deref(), Some("false"));
    Ok(())
}

#[rouge::test]
fn in_a_narrow_window_the_sidebar_is_a_drawer_that_closes_on_a_choice() -> TestResult {
    let mut ui = show(sample().workbench(), (610.0, 800.0));
    assert_eq!(ui.bounds_of("wb-sidebar"), None);
    let stage = ui.rect_of("wb-stage")?;
    let script = r#"
        click wb-show-sidebar
        run 1
        expect exists wb-story-canvas
        click wb-story-buttons-plain
        run 1
        expect text wb-title "Buttons/Plain"
        expect missing wb-story-canvas
        expect fit
    "#;
    plays(&mut ui, script)?;
    assert_eq!(ui.rect_of("wb-stage")?.size.width, stage.size.width);
    Ok(())
}

#[rouge::test]
fn on_a_phone_the_stories_are_the_first_page_and_back_returns_to_them() -> TestResult {
    let mut ui = component_test()
        .size(390.0, 844.0)
        .input(InputKind::Touch)
        .build(move || sample().workbench());
    ui.run(1.0);
    let script = r#"
        expect exists wb-search
        expect fit
        click wb-story-layout-presentation
        run 1
        expect missing wb-search
        expect text wb-title "Layout/Presentation"
        expect fit
        click wb-show-sidebar
        run 1
        expect exists wb-search
    "#;
    plays(&mut ui, script)
}

#[rouge::test]
fn a_narrow_toolbar_keeps_the_display_settings_behind_a_button() -> TestResult {
    let script = r"
        expect missing wb-frame-phone
        click wb-display
        run 1
        click wb-frame-phone
        run 1
        expect exists wb-frame-phone
    ";
    let mut ui = show(sample().workbench(), (700.0, 800.0));
    plays(&mut ui, script)?;
    assert_eq!(ui.rect_of("wb-stage")?.size.width, 390.0);
    Ok(())
}

#[rouge::test]
fn a_story_alone_fills_the_window_and_reads_the_windows_own_presentation() -> TestResult {
    let solo = sample().solo("Layout/Presentation")?;
    let mut ui = component_test()
        .size(390.0, 844.0)
        .input(InputKind::Touch)
        .build(move || solo);
    ui.run(1.0);
    let stage = ui.rect_of("wb-stage")?;
    assert_eq!((stage.size.width, stage.size.height), (390.0, 844.0));
    assert_eq!(ui.text_of("presentation").as_deref(), Some("Touch Compact"));
    Ok(())
}

#[rouge::test]
fn a_story_alone_takes_touch_and_the_appearance_from_the_stories() -> TestResult {
    let solo = sample().touch(true).solo("Layout/Presentation")?;
    let script = "expect text presentation \"Touch Regular\"";
    plays(&mut show(solo, (800.0, 600.0)), script)?;
    let mut seen = Vec::new();
    for dark in [false, true] {
        let ui = show(sample().dark(dark).solo("Canvas")?, (800.0, 600.0));
        seen.push(ui.text_of("canvas").ok_or("canvas")?);
    }
    assert_ne!(seen[0], seen[1]);
    Ok(())
}

#[rouge::test]
fn the_wrapper_surrounds_every_story() -> TestResult {
    let stories = sample().wrap(|story| div().p(16.0).test_id("wrapper").child(story));
    let mut ui = show(stories.solo("Buttons/Plain")?, (800.0, 600.0));
    let (wrapper, plain) = (ui.rect_of("wrapper")?, ui.rect_of("plain")?);
    assert!(wrapper.contains(plain.center()), "{wrapper} holds {plain}");
    Ok(())
}

#[rouge::test]
fn a_name_with_more_parts_nests_its_groups_and_folding_one_hides_what_is_inside() -> TestResult {
    let mut ui = open(sample());
    let (outer, inner, story) = (
        ui.rect_of("wb-group-inputs")?,
        ui.rect_of("wb-group-inputs-range")?,
        ui.rect_of("wb-story-inputs-range-states")?,
    );
    assert!(outer.origin.y < inner.origin.y && inner.origin.y < story.origin.y);
    let script = r"
        click wb-group-inputs
        run 1
        expect missing wb-group-inputs-range
        expect missing wb-story-inputs-range-states
        click wb-group-inputs
        run 1
        click wb-story-inputs-range-states
        run 1
        expect exists states
    ";
    plays(&mut ui, script)
}

#[rouge::test]
fn choosing_a_theme_changes_the_palette_and_the_choice_is_saved() -> TestResult {
    let storage = MemoryStorage::default();
    let mut ui = open(themed().storage(Rc::new(storage.clone())));
    plays(&mut ui, "click wb-story-canvas\nrun 1\nexpect fit")?;
    let plain = ui.text_of("canvas").ok_or("canvas")?;
    plays(&mut ui, "click wb-theme\nrun 1\nclick \"Rose\"\nrun 1")?;
    assert_ne!(ui.text_of("canvas").ok_or("canvas")?, plain);
    drop(ui);
    assert_eq!(storage.get("theme").as_deref(), Some("\"Rose\""));
    let alone = show(themed().in_theme("rose").solo("Canvas")?, (800.0, 600.0));
    assert_ne!(alone.text_of("canvas").ok_or("canvas")?, plain);
    Ok(())
}

#[rouge::test]
fn the_interface_size_zooms_the_window_and_the_choice_is_saved() -> TestResult {
    let zoom = |stories: Stories| -> Result<f32, StoriesError> {
        let mut ui = show(stories.solo("Buttons/Plain")?, (800.0, 600.0));
        ui.advance(0.0);
        Ok(ui.scale() * BASE_SIZE)
    };
    assert_eq!(zoom(sample())?, BASE_SIZE);
    assert_eq!(zoom(sample().interface_size(24.0))?, 24.0);
    let storage = MemoryStorage::default();
    let mut ui = open(sample().storage(Rc::new(storage.clone())));
    plays(
        &mut ui,
        "click wb-interface-size\nrun 1\nclick \"20 px\"\nrun 1",
    )?;
    drop(ui);
    assert_eq!(storage.get("interface-size").as_deref(), Some("20.0"));
    Ok(())
}

#[rouge::test]
fn the_outline_tab_lists_what_the_stage_shows_and_follows_the_chosen_story() -> TestResult {
    let mut ui = open(sample());
    plays(&mut ui, "click \"Outline\"\nrun 1")?;
    let first = ui.text_of("wb-outline").ok_or("outline")?;
    assert!(
        first.contains("count") && !first.contains("wb-search"),
        "{first}"
    );
    plays(&mut ui, "click wb-story-buttons-plain\nrun 1")?;
    let next = ui.text_of("wb-outline").ok_or("outline")?;
    assert!(next.contains("plain") && !next.contains("count"), "{next}");
    Ok(())
}

#[rouge::test]
fn an_overlay_opens_inside_the_frame_of_the_stage() -> TestResult {
    let stories = sample().frame(Frame::Phone).story("Sheet", |_| {
        let open = signal(false);
        let trigger = button("Open")
            .test_id("open")
            .on_click(move || open.set(true));
        let sheet = sheet(open, || text("Inside").test_id("inside")).test_id("sheet");
        div().child(trigger).child(sheet)
    });
    let mut ui = open(stories);
    plays(&mut ui, "click wb-story-sheet\nrun 1\nclick open\nrun 2")?;
    let (stage, sheet) = (ui.rect_of("wb-stage")?, ui.rect_of("sheet")?);
    assert!(
        stage.contains(sheet.origin) && sheet.max().x <= stage.max().x,
        "{sheet} is outside {stage}"
    );
    Ok(())
}

#[rouge::test]
fn a_story_that_navigates_the_window_elsewhere_stays_chosen() -> TestResult {
    let stories = sample().story("Router", |_| {
        let window = window_handle();
        button("Go")
            .test_id("go")
            .on_click(move || window.navigate("/inbox"))
    });
    let script = r#"
        click wb-story-router
        run 1
        click go
        run 1
        expect text wb-title "Router"
        expect exists go
    "#;
    plays(&mut open(stories), script)
}

#[rouge::test]
fn a_story_alone_follows_the_input_of_the_window() -> TestResult {
    let solo = sample().solo("Layout/Presentation")?;
    let script = r#"
        expect text presentation "Pointer Regular"
        input touch
        run 1
        expect text presentation "Touch Regular"
    "#;
    plays(&mut show(solo, (800.0, 600.0)), script)
}

#[rouge::test]
fn the_states_show_the_story_once_for_each_combination_of_its_named_controls() -> TestResult {
    let mut ui = open(sample());
    let script = r#"
        click wb-view-states
        run 1
        expect exists wb-state-3
        expect missing wb-state-4
        expect text wb-state-0 "Primary · not disabledCount 0Primary"
        expect text wb-state-3 "Secondary · disabledCount 0Secondary"
        expect missing wb-control-label
        click wb-story-buttons-plain
        run 1
        expect missing wb-view-states
        expect exists plain
        click wb-story-buttons-counter
        run 1
        click wb-view-playground
        run 1
        expect exists wb-control-label
        expect missing wb-state-0
    "#;
    plays(&mut ui, script)
}

#[rouge::test]
fn a_number_in_the_states_is_shown_at_its_least_its_default_and_its_greatest() -> TestResult {
    let stories = Stories::new()
        .story("Level", |controls: Controls| {
            let level = controls.number("level", 0.5, 0.0..=1.0);
            text(move || format!("{:.1}", level.get())).test_id("level")
        })
        .states(["level"]);
    let mut ui = show(stories.show_states(true).solo("Level")?, (800.0, 600.0));
    let script = r#"
        expect text wb-state-0 "level 00.0"
        expect text wb-state-1 "level 0.50.5"
        expect text wb-state-2 "level 11.0"
        expect missing wb-state-3
    "#;
    plays(&mut ui, script)
}
