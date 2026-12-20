use daybreak::{daybreak, relief};
use rouge::core::testing::TestResult;
use rouge::widgets::testing::component_test;

#[rouge::test]
fn changing_the_time_moves_the_sun() -> TestResult {
    let image = relief()?;
    let mut ui = component_test()
        .size(1280.0, 720.0)
        .build(move || daybreak(image));
    ui.play("expect text clock \"5:45 AM\"")?;
    let before = ui.render_of("mountain")?;
    ui.play("click time")?;
    ui.play("expect text clock \"7:30 AM\"")?;
    assert_ne!(before.digest(), ui.render_of("mountain")?.digest());
    Ok(())
}
