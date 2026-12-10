use rouge_core::testing::{TestResult, TestUi, assert_near};
use rouge_core::view;
use rouge_core::{Color, Rect, Styled, UiPalette, div};
use rouge_reactive::signal;
use rouge_widgets::testing::component_test;
use rouge_widgets::tokens::ICON_SIZE;
use rouge_widgets::{IconName, breadcrumb};

#[rouge_core::test]
fn links_activate_by_pointer_and_keyboard_and_the_current_item_does_not() -> TestResult {
    let visited = signal(Vec::new());
    let mut ui = component_test()
        .size(320.0, 60.0)
        .clear(Color::WHITE)
        .build(move || {
            let go = move |place: &'static str| move || visited.update(|seen| seen.push(place));
            view! {
                <div p=10.0>
                    <breadcrumb test_id="path" link=("Library", go("library")) link=("Playlists", go("playlists"))
                         current="Late night"/>
                </div>
            }
        });
    let (first, second) = (ui.rect_of("path-0")?, ui.rect_of("path-1")?);
    let here = ui
        .text_bounds("Late night")
        .ok_or("the current item is drawn")?;
    assert!(first.max().x < second.origin.x && second.max().x < here.origin.x);
    ui.click_on("path-1")?;
    ui.click_at(here.center().x, here.center().y);
    assert_eq!(
        visited.get(),
        ["playlists"],
        "the current item is not a link"
    );
    ui.press("tab");
    ui.press("enter");
    assert_eq!(visited.get(), ["playlists", "library"]);
    ui.run_until_idle()?;
    let accent = UiPalette::light().map(Color::from).accent.to_rgba8();
    assert_near(
        ui.pixel(first.origin.x as u32, first.center().y as u32)?,
        accent,
        "focus border",
    );
    Ok(())
}

#[rouge_core::test]
fn a_long_current_item_is_clipped_to_the_room_the_breadcrumb_has() -> TestResult {
    let mut ui = component_test().size(320.0, 60.0).build(|| {
        view! {
            <div w=160.0 flex>
                <breadcrumb test_id="path" min_w=0.0 link=("Library", || {})
                     current="A playlist with a name far too long to fit"/>
            </div>
        }
    });
    let (path, here) = (ui.rect_of("path")?, ui.rect_of("path-current")?);
    assert!(path.max().x <= 160.0, "{path:?}");
    assert!(here.max().x <= path.max().x, "{here:?} in {path:?}");
    Ok(())
}

#[rouge_core::test]
fn icons_lead_crumbs_and_links_shrink_before_the_current_item() -> TestResult {
    let build = |width: f32| {
        component_test().size(480.0, 60.0).build(move || {
            view! {
                <div w=width flex>
                    <breadcrumb test_id="path" min_w=0.0 link=("Library", || {}) icon=IconName::Globe
                         link=("Glasswork", || {}) current="Takes" icon=IconName::Folder/>
                </div>
            }
        })
    };
    let (mut roomy, mut tight) = (build(480.0), build(210.0));
    let (r0, r1, rc) = (
        roomy.rect_of("path-0")?,
        roomy.rect_of("path-1")?,
        roomy.rect_of("path-current")?,
    );
    let inset = |ui: &mut TestUi, r: Rect, s: &str| {
        Ok::<_, &'static str>(ui.text_bounds(s).ok_or("label")?.origin.x - r.origin.x)
    };
    let bare = inset(&mut roomy, r1, "Glasswork")?;
    assert!(inset(&mut roomy, r0, "Library")? >= bare + ICON_SIZE);
    assert!(inset(&mut roomy, rc, "Takes")? >= bare + ICON_SIZE);
    let (t0, t1, tc) = (
        tight.rect_of("path-0")?,
        tight.rect_of("path-1")?,
        tight.rect_of("path-current")?,
    );
    assert_eq!(tc.size.width, rc.size.width);
    assert!(t0.size.width < r0.size.width && t0.size.width >= ICON_SIZE);
    assert!(t1.size.width < r1.size.width && tc.max().x <= 210.0);
    Ok(())
}

#[rouge_core::test]
fn links_past_the_limit_fold_into_a_menu_that_still_reaches_them() -> TestResult {
    let visited = signal(Vec::new());
    let mut ui = component_test().size(480.0, 240.0).build(move || {
        let go = move |p: &'static str| move || visited.update(|seen| seen.push(p));
        ["Workspace", "contextbridge", "desktop", "release", "notes"]
            .into_iter()
            .fold(breadcrumb(), |path, p| path.link(p, go(p)))
            .current("Draft")
            .max_links(3)
            .test_id("path")
    });
    for (i, shown) in [(0, true), (1, false), (2, false), (3, true), (4, true)] {
        assert_eq!(ui.bounds_of(&format!("path-{i}")).is_some(), shown);
    }
    assert!(ui.rect_of("path-0")?.max().x < ui.rect_of("path-more")?.origin.x);
    assert!(ui.rect_of("path-more")?.max().x < ui.rect_of("path-3")?.origin.x);
    ui.click_on("path-more")?;
    ui.run_until_idle()?;
    ui.click_text("desktop")?;
    ui.click_on("path-4")?;
    assert_eq!(visited.get(), ["desktop", "notes"]);
    Ok(())
}
