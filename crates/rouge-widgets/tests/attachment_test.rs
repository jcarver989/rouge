use rouge_core::testing::{TestResult, counter};
use rouge_core::view;
use rouge_core::{ImageData, ImageSource, Styled, div};
use rouge_reactive::signal;
use rouge_widgets::testing::component_test;
use rouge_widgets::{AttachmentState, IconName, file_card, file_chip, lightbox, thumbnail};

#[rouge_core::test]
fn a_file_chip_names_its_file_on_one_line_and_can_be_removed() -> TestResult {
    let (removed, remove) = counter();
    let mut ui = component_test().size(300.0, 60.0).build(move || {
        view! {
            <div p=10.0 flex gap=4.0>
                <file_chip icon=IconName::FileText name="roadmap.md" test_id="plain"/>
                <file_chip icon=IconName::Image name="frame-01.png" on_remove=remove test_id="removable"/>
            </div>
        }
    });
    ui.run_until_idle()?;
    assert_eq!(ui.rect_of("plain")?.size.height, 24.0);
    assert!(ui.bounds_of("plain-remove").is_none());
    ui.click_on("removable-remove")?;
    assert_eq!(removed.get(), 1);
    Ok(())
}

#[rouge_core::test]
fn a_thumbnail_in_a_tray_can_be_removed_and_veils_while_it_is_busy() -> TestResult {
    let red = ImageSource::Data(ImageData::rgba8(1, 1, vec![255, 0, 0, 255])?);
    let (removed, remove) = counter();
    let state = signal(AttachmentState::Busy);
    let mut ui = component_test().size(200.0, 120.0).build(move || {
        view! {
            <div p=10.0 flex>
                <thumbnail source={red.clone()} side=64.0 name="pixel.png" state={move || state.get()}
                     on_remove=remove test_id="thumb"/>
            </div>
        }
    });
    ui.run_until_idle()?;
    let thumb = ui.rect_of("thumb")?;
    let corner = (thumb.origin.x as u32 + 6, thumb.max().y as u32 - 6);
    let [veiled, ..] = ui.pixel(corner.0, corner.1)?;
    state.set(AttachmentState::Ready);
    ui.run_until_idle()?;
    let [shown, ..] = ui.pixel(corner.0, corner.1)?;
    assert!(veiled < shown, "a busy thumbnail is dimmed");
    ui.click_on("thumb-remove")?;
    assert_eq!(removed.get(), 1);
    Ok(())
}

#[rouge_core::test]
fn a_lightbox_fits_both_edges_of_a_wide_image_inside_a_smaller_window() -> TestResult {
    let red = [255, 0, 0, 255];
    let blue = [0, 0, 255, 255];
    let row = [
        red.repeat(128),
        [0, 0, 0, 255].repeat(2304),
        blue.repeat(128),
    ]
    .concat();
    let image = ImageData::rgba8(2560, 1080, row.repeat(1080))?;
    let shown = signal(Some(ImageSource::Data(image)));
    let mut ui = component_test().size(480.0, 320.0).build(move || {
        view! { <div size_full><lightbox shown test_id="lightbox"/></div> }
    });
    ui.run_until_idle()?;
    let image = ui.rect_of("lightbox-image")?;
    assert!(image.origin.x >= 0.0 && image.max().x <= 480.0, "{image:?}");
    let y = image.center().y as u32;
    assert_eq!(ui.pixel(image.origin.x as u32 + 8, y)?, red);
    assert_eq!(ui.pixel(image.max().x as u32 - 8, y)?, blue);
    Ok(())
}

#[rouge_core::test]
fn a_lightbox_steps_through_images_with_its_buttons_and_the_arrow_keys() -> TestResult {
    let red = ImageSource::Data(ImageData::rgba8(1, 1, vec![255, 0, 0, 255])?);
    let shown = signal(Some(red));
    let at = signal(0_i32);
    let mut ui = component_test().size(480.0, 320.0).build(move || {
        view! {
            <div size_full>
                <lightbox shown on_previous={move || at.update(|at| *at -= 1)}
                     on_next={move || at.update(|at| *at += 1)} test_id="lightbox"/>
            </div>
        }
    });
    ui.run_until_idle()?;
    ui.click_on("lightbox-next")?;
    ui.click_on("lightbox-next")?;
    ui.click_on("lightbox-previous")?;
    assert_eq!(at.get(), 1);
    ui.press("right");
    ui.press("left");
    ui.press("left");
    assert_eq!(at.get(), 0);
    Ok(())
}

#[rouge_core::test]
fn a_file_card_shows_its_kind_and_size_and_offers_a_download() -> TestResult {
    let (downloads, download) = counter();
    let mut ui = component_test().size(320.0, 80.0).build(move || {
        view! {
            <div p=10.0 flex>
                <file_card icon=IconName::FileDiff name="chat-tokens.patch" detail="Patch · 4.1 KB"
                     on_download=download test_id="card"/>
            </div>
        }
    });
    ui.run_until_idle()?;
    let card = ui.rect_of("card")?;
    assert_eq!((card.size.width, card.size.height), (280.0, 44.0));
    assert!(ui.text_bounds("Patch · 4.1 KB").is_some());
    ui.click_on("card-download")?;
    assert_eq!(downloads.get(), 1);
    Ok(())
}

#[rouge_core::test]
fn a_file_card_in_a_tray_can_be_removed_and_swaps_its_icon_while_it_is_busy() -> TestResult {
    let (removed, remove) = counter();
    let state = signal(AttachmentState::Busy);
    let mut ui = component_test().size(320.0, 80.0).build(move || {
        view! {
            <div p=10.0 flex>
                <file_card icon=IconName::File name="budget.pdf" detail="1.2 MB" state={move || state.get()}
                     on_remove=remove test_id="card"/>
            </div>
        }
    });
    ui.run_until_idle()?;
    let card = ui.rect_of("card")?;
    let tile = (card.origin.x as u32 + 22, card.center().y as u32);
    let busy = ui.pixel(tile.0, tile.1)?;
    state.set(AttachmentState::Ready);
    ui.run_until_idle()?;
    assert_ne!(
        busy,
        ui.pixel(tile.0, tile.1)?,
        "a busy card shows a spinner in place of its icon"
    );
    ui.click_on("card-remove")?;
    assert_eq!(removed.get(), 1);
    Ok(())
}

#[rouge_core::test]
fn a_thumbnail_counts_what_it_hides_and_opens_a_lightbox_that_escape_closes() -> TestResult {
    let red = ImageSource::Data(ImageData::rgba8(1, 1, vec![255, 0, 0, 255])?);
    let shown = signal(None::<ImageSource>);
    let mut ui = component_test().size(480.0, 320.0).build(move || {
        let picked = red.clone();
        view! {
            <div p=10.0 flex size_full>
                <thumbnail source={red.clone()} more=3 on_click={move || shown.set(Some(picked.clone()))}
                     test_id="thumb"/>
                <lightbox shown test_id="lightbox"/>
            </div>
        }
    });
    ui.run_until_idle()?;
    let thumb = ui.rect_of("thumb")?;
    assert_eq!(thumb.size.width, 96.0);
    assert!(ui.text_bounds("+3").is_some());
    ui.click_on("thumb")?;
    ui.run_until_idle()?;
    assert!(shown.get().is_some());
    let image = ui.rect_of("lightbox-image")?;
    let [r, g, _, _] = ui.pixel(image.center().x as u32, image.center().y as u32)?;
    assert!(r > 200 && g < 60, "the image fills the lightbox");
    ui.press("escape");
    ui.run_until_idle()?;
    assert!(shown.get().is_none(), "escape dismisses it");
    Ok(())
}
