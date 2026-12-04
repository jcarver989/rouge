use rouge_core::testing::{TestResult, counter};
use rouge_core::view;
use rouge_core::{ImageData, Styled, div};
use rouge_reactive::Runtime;
use rouge_widgets::testing::component_test;
use rouge_widgets::{avatar, link_preview, quote};

#[test]
fn a_quote_is_one_clipped_line_that_jumps_to_its_source_and_can_be_removed() -> TestResult {
    let _entered = Runtime::new().enter();
    let ((jumps, jump), (removals, remove)) = (counter(), counter());
    let mut ui = component_test().size(320.0, 80.0).build(move || {
        let excerpt = "Does the composer keep its radius when it docks in the thread panel, or drop to a surface?";
        view! {
            <div p=10.0 flex w=300.0>
                <quote excerpt avatar={avatar("Dan Reyes".to_owned())} on_click=jump on_dismiss=remove
                     test_id="quote" flex_1/>
            </div>
        }
    });
    ui.run(0.3);
    let at = ui.rect_of("quote")?;
    assert!(at.size.height < 40.0, "one line: {at:?}");
    assert!(at.max().x <= 310.0, "clipped to its width");
    assert!(ui.text_bounds("D").is_some(), "with a small avatar");
    ui.click_on("quote-dismiss")?;
    assert_eq!(
        (jumps.get(), removals.get()),
        (0, 1),
        "removing does not jump"
    );
    ui.click_on("quote")?;
    assert_eq!(jumps.get(), 1);
    Ok(())
}

#[test]
fn a_link_preview_names_the_site_and_title_beside_an_image() -> TestResult {
    let _entered = Runtime::new().enter();
    let (opened, open) = counter();
    let picture = ImageData::rgba8(1, 1, vec![0, 0, 255, 255])?;
    let mut ui = component_test().size(560.0, 140.0).build(move || {
        view! {
            <div p=10.0 flex>
                <link_preview site="github.com" title="feat(rouge-widgets): message row and reactions"
                     summary="Adds the chat widgets." picture on_click=open test_id="preview"/>
            </div>
        }
    });
    ui.run(0.3);
    let (card, image) = (ui.rect_of("preview")?, ui.rect_of("preview-image")?);
    assert!(card.size.width <= 480.0);
    assert_eq!(image.size.width, 64.0);
    assert!(
        image.origin.x > ui.text_bounds("github.com").ok_or("site")?.max().x,
        "the image trails"
    );
    assert!(ui.text_bounds("Adds the chat widgets.").is_some());
    ui.click_on("preview")?;
    assert_eq!(opened.get(), 1);
    Ok(())
}
