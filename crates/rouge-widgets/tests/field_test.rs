use rouge_core::access::{Action, ActionData, Role};
use rouge_core::testing::{TestError, TestResult, TestUi, assert_near};
use rouge_core::view;
use rouge_core::{Color, Rect, Styled, UiPalette, div};
use rouge_reactive::signal;
use rouge_widgets::testing::component_test;
use rouge_widgets::{field, text_input};

#[rouge_core::test]
fn a_field_names_the_control_inside_it() -> TestResult {
    let (name, link) = (signal(String::from("Late night")), signal(String::new()));
    let mut ui = component_test().size(300.0, 200.0).build(move || {
        view! {
            <div flex col gap=8.0>
                <field label="Playlist name"><text_input value=name/></field>
                <text_input value=link placeholder="Share link"/>
            </div>
        }
    });
    let node = ui.access_node(Role::TextInput, "Playlist name")?;
    assert_eq!(node.value.as_deref(), Some("Late night"));
    let typed = ActionData::Value("Early".into());
    assert!(ui.perform_with(Role::TextInput, "Playlist name", Action::SetValue, typed)?);
    assert_eq!(name.get(), "Early");
    ui.access_node(Role::TextInput, "Share link")?;
    Ok(())
}

#[rouge_core::test]
fn an_error_replaces_the_hint_and_turns_the_control_border_destructive() -> TestResult {
    let error = signal(None::<String>);
    let mut ui = component_test()
        .size(300.0, 120.0)
        .clear(Color::WHITE)
        .build(move || {
            let name = signal(String::new());
            let input = view! {
                <div test_id="input">
                    <text_input value=name w=200.0/>
                </div>
            };
            view! {
                <div p=10.0>
                    <field label="Playlist name".to_owned() test_id="name" hint="Shown on your profile" error=error>
                        {input}
                    </field>
                </div>
            }
        });
    let palette = UiPalette::light().map(Color::from);
    let input = ui.rect_of("input")?;
    let edge = (input.origin.x as u32, input.center().y as u32);
    let label = ui
        .text_bounds("Playlist name")
        .ok_or("the label is drawn")?;
    assert!(
        label.max().y <= input.origin.y,
        "the label sits above the control"
    );
    assert!(ui.text_bounds("Shown on your profile").is_some());
    assert_near(
        ui.pixel(edge.0, edge.1)?,
        palette.border.to_rgba8(),
        "resting border",
    );
    let created = ui.stats().elements_created;
    error.set(Some("A playlist needs a name".into()));
    ui.run_until_idle()?;
    assert!(ui.text_bounds("Shown on your profile").is_none());
    let note = ui
        .text_bounds("A playlist needs a name")
        .ok_or("the error is drawn")?;
    assert!(
        note.origin.y >= input.max().y,
        "the error sits below the control"
    );
    assert_near(
        ui.pixel(edge.0, edge.1)?,
        palette.destructive.to_rgba8(),
        "destructive border",
    );
    assert_eq!(ui.stats().elements_created, created, "no remount");
    error.set(None);
    ui.run_until_idle()?;
    assert!(ui.text_bounds("Shown on your profile").is_some());
    ui.press("tab");
    ui.run_until_idle()?;
    let (lit, accent) = (ui.pixel(edge.0, edge.1)?, palette.accent.to_rgba8());
    assert!(
        lit.iter()
            .zip(accent)
            .all(|(lit, flat)| lit.abs_diff(flat) <= 8),
        "the focus border is the accent {accent:?} under the aurora, got {lit:?}"
    );
    Ok(())
}

#[rouge_core::test]
fn a_control_with_an_error_keeps_only_its_destructive_border_when_focused() -> TestResult {
    let error = signal(Some(String::from("A playlist needs a name")));
    let mut ui = component_test()
        .size(300.0, 120.0)
        .clear(Color::WHITE)
        .build(move || {
            let name = signal(String::new());
            view! {
                <div p=10.0 size_full bg=Color::WHITE>
                    <field label="Playlist name".to_owned() error=error>
                        <div test_id="input"><text_input value=name w=200.0/></div>
                    </field>
                </div>
            }
        });
    let input = ui.rect_of("input")?;
    let dry = around(&mut ui, input)?;
    ui.press("tab");
    ui.run_until_idle()?;
    assert_eq!(
        around(&mut ui, input)?,
        dry,
        "no light around an invalid control"
    );
    error.set(None);
    ui.run_until_idle()?;
    assert_ne!(
        around(&mut ui, input)?,
        dry,
        "the light returns once it is valid"
    );
    Ok(())
}

fn around(ui: &mut TestUi, at: Rect) -> Result<Vec<[u8; 4]>, TestError> {
    (1..8)
        .map(|along| {
            let x = at.origin.x + 20.0 * along as f32;
            ui.pixel(x as u32, (at.max().y + 1.0) as u32)
        })
        .collect()
}
