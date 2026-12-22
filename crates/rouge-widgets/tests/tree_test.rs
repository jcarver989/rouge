use rouge_core::testing::TestResult;
use rouge_core::{Styled, div, view};
use rouge_reactive::signal;
use rouge_widgets::testing::component_test;
use rouge_widgets::*;

#[rouge_core::test]
fn nested_tree_keeps_full_hit_width_and_separates_toggle_from_selection() -> TestResult {
    let (mut ui, counts) = component_test().build_with(|| {
        let counts = signal((0, 0));
        let root = view! {
            <div flex col w_full>
                <tree_row test_id="root" label="Root" expanded=true/>
                <tree_row test_id="child" label="Child" depth=2 expanded=false icon=IconName::Folder
                          selection=SelectionState::Selected on_click={move || counts.update(|v| v.0 += 1)}
                          on_toggle={move || counts.update(|v| v.1 += 1)}/>
            </div>
        };
        (root, counts)
    });
    assert!(ui.center_of("child-toggle")?.x > ui.center_of("root-toggle")?.x + 20.0);
    ui.click_on("child-toggle")?;
    let child = ui.center_of("child")?;
    ui.click_at(190.0, child.y);
    assert_eq!(counts.get(), (1, 1));
    Ok(())
}

#[rouge_core::test]
fn labels_line_up_whatever_leads_the_row() -> TestResult {
    let mut ui = component_test().build(|| {
        view! {
            <div flex col w_full>
                <tree_row test_id="tree" label="Tree" expanded=true/>
                <tree_row test_id="leaf" label="Leaf"/>
                <list_row leading={div().size(8.0)}><div test_id="narrow">"Narrow"</div></list_row>
                <list_row leading={div().size(20.0)}><div test_id="wide">"Wide"</div></list_row>
                <list_row media={div().size(20.0)}><div test_id="media">"Media"</div></list_row>
                <tree_branch depth=0>
                    <list_row leading={div().size(16.0).test_id("branch")}>"Branch"</list_row>
                </tree_branch>
                <tree_row test_id="child" label="Child" depth=1/>
            </div>
        }
    });
    let mut left = |name| ui.rect_of(name).map(|rect| rect.origin.x);
    let label = left("tree-label")?;
    assert_eq!(
        [left("leaf-label")?, left("narrow")?, left("wide")?],
        [label; 3]
    );
    assert_eq!(left("media")?, label + 4.0);
    assert_eq!(left("branch")?, left("child-label")?);
    Ok(())
}

#[rouge_core::test]
fn trailing_controls_activate_without_selecting_the_row() -> TestResult {
    let (mut ui, (clicks, checked)) = component_test().build_with(|| {
        let (clicks, checked) = (signal(0), signal(false));
        let root = view! {
            <div flex col w_full>
                <tree_row test_id="row" label="Row" on_click={move || clicks.update(|v| *v += 1)}>
                    <checkbox checked test_id="row-check"/>
                </tree_row>
            </div>
        };
        (root, (clicks, checked))
    });
    ui.click_on("row-check")?;
    assert_eq!((clicks.get(), checked.get()), (0, true));
    ui.click_on("row-label")?;
    assert_eq!((clicks.get(), checked.get()), (1, true));
    Ok(())
}
