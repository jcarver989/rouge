use rouge_core::Corners;
use rouge_core::testing::{TestResult, TestUi, TestUiBuilder, assert_near};
use rouge_core::{
    Appearance, AppearanceMode, Color, Div, Fill, Ground, Ink, Palette, Styled, Theme, appearance,
    appearance_mode, div, scheme, text,
};
use rouge_reactive::signal;
use rouge_theme::{
    ButtonVariant, ControlState, InteractionState, NoticeTone, Rgba, Scheme, SelectionState,
    UiPalette,
};

#[rouge_core::test]
fn a_default_theme_is_provided_and_switching_it_repaints_bound_props_only() -> TestResult {
    let (mut ui, theme) = TestUiBuilder::default().build_with(|| {
        let theme = Theme::current();
        let root = div()
            .size_full()
            .bg(Ground::Elevated)
            .rounded(Corners::all(8.0));
        (root, theme)
    });
    assert_eq!(theme.get_untracked(), UiPalette::light().map(Color::from));
    let elevated = Color::from(UiPalette::light().elevated).to_rgba8();
    assert_near(ui.pixel(100, 50)?, elevated, "light surface");
    let (layouts, _) = ui.passes();
    theme.set(Palette {
        elevated: Color::RED,
        ..UiPalette::dark().map(Color::from)
    });
    ui.advance(0.0);
    assert_near(ui.pixel(100, 50)?, [255, 0, 0, 255], "new surface colour");
    assert_eq!(ui.passes().0, layouts, "a theme switch needs no layout");
    assert_eq!(theme.get_untracked().text, UiPalette::dark().text.into());
    Ok(())
}

#[rouge_core::test]
fn a_shared_ui_palette_resolves_component_styles_with_its_alpha() {
    let ui = UiPalette {
        accent: Rgba::new(220, 140, 100, 128),
        accent_foreground: Rgba::new(30, 40, 60, 96),
        info: Rgba::new(30, 180, 240, 64),
        ..UiPalette::default()
    };
    let theme = Theme::new(ui);
    let primary = Theme::control_style(
        ButtonVariant::Primary,
        ControlState::new(InteractionState::Rest),
    );
    let fill = primary.background.unwrap_or_default();
    assert_eq!(fill, Fill::Ground(Ground::Accent));
    assert_eq!(theme.resolve(fill), Color::from(ui.accent));
    assert_eq!(theme.resolve(fill).to_rgba8()[3], 128);
    assert_eq!(
        theme.resolve(Fill::Ink(Theme::notice_style(NoticeTone::Info).foreground)),
        Color::from(ui.info)
    );
    let focused = Theme::selection_style(SelectionState::Focused);
    assert_eq!(
        (focused.foreground, focused.background),
        (Ink::Text, Some(Fill::Ground(Ground::Accent))),
        "a selection asks for plain text and lets its accent ground ink it"
    );
    assert_eq!(theme.get_untracked().canvas, Color::from(ui.canvas));
}

#[rouge_core::test]
fn a_theme_switch_runs_no_effects_and_repaints_roles_hover_and_inherited_text() -> TestResult {
    let (mut ui, theme) = TestUiBuilder::default().build_with(|| {
        let theme = Theme::current();
        let cell = |index: usize| {
            div()
                .test_id(format!("cell-{index}"))
                .size(10.0)
                .bg(Ground::Surface)
                .border(1.0)
                .border_color(Ink::Border)
                .hover(|style| style.bg(Ground::Accent))
                .child(text("x"))
        };
        let root = div()
            .size_full()
            .flex()
            .flex_wrap()
            .text_color(Ink::Muted)
            .children((0..200).map(cell));
        (root, theme)
    });
    ui.hover_on("cell-0")?;
    let before = ui.stats();
    theme.set(Palette {
        accent: Color::GREEN,
        ..UiPalette::dark().map(Color::from)
    });
    ui.advance(0.0);
    let work = ui.stats() - before;
    assert_eq!(work.reactive.effects_run, 0, "roles resolve at paint");
    assert_eq!((work.layouts, work.paints), (0, 1));
    assert_near(
        ui.pixel(5, 5)?,
        [0, 255, 0, 255],
        "the hovered cell takes the new accent",
    );
    let surface = Color::from(UiPalette::dark().surface).to_rgba8();
    assert_near(ui.pixel(25, 5)?, surface, "others the new surface");
    Ok(())
}

#[rouge_core::test]
fn a_layered_element_takes_its_role_background_from_the_theme_it_was_built_under() -> TestResult {
    let mut ui = TestUi::new(|| {
        Theme::provide(UiPalette::dark());
        div()
            .size_full()
            .child(div().layer().size_full().bg(Ground::Canvas))
    });
    let canvas = Color::from(UiPalette::dark().canvas).to_rgba8();
    assert_near(
        ui.pixel(100, 50)?,
        canvas,
        "the dark canvas, not the default light one",
    );
    Ok(())
}

#[rouge_core::test]
fn a_subtree_can_provide_its_own_theme() {
    let (_ui, seen) = TestUiBuilder::default().build_with(|| {
        Theme::provide(UiPalette::dark());
        (div(), Theme::current().get_untracked())
    });
    assert_eq!(seen, UiPalette::dark().map(Color::from));
}

#[rouge_core::test]
fn the_root_theme_and_clear_colour_start_in_the_system_appearance() {
    let (ui, theme) = TestUiBuilder::default()
        .appearance(Appearance::Dark)
        .build_with(|| (div(), Theme::current()));
    let dark = UiPalette::dark().map(Color::from);
    assert_eq!(theme.get_untracked(), dark);
    assert_eq!(ui.clear_color(), dark.canvas);
}

#[rouge_core::test]
fn the_default_root_theme_follows_the_system_appearance() {
    let (mut ui, theme) = TestUiBuilder::default().build_with(|| (div(), Theme::current()));
    ui.set_appearance(Appearance::Dark);
    assert_eq!(theme.get_untracked(), UiPalette::dark().map(Color::from));
    ui.set_appearance(Appearance::Light);
    assert_eq!(theme.get_untracked(), UiPalette::light().map(Color::from));
}

#[rouge_core::test]
fn a_chosen_appearance_mode_holds_until_the_app_returns_to_the_system() {
    let (mut ui, (mode, appearance, theme)) = TestUiBuilder::default()
        .build_with(|| (div(), (appearance_mode(), appearance(), Theme::current())));
    let dark = UiPalette::dark().map(Color::from);
    mode.set(AppearanceMode::Dark);
    ui.advance(0.0);
    assert_eq!(
        (appearance.get_untracked(), theme.get_untracked()),
        (Appearance::Dark, dark)
    );
    ui.set_appearance(Appearance::Light);
    assert_eq!(
        (appearance.get_untracked(), theme.get_untracked()),
        (Appearance::Dark, dark),
        "a chosen mode ignores the system"
    );
    mode.set(AppearanceMode::System);
    ui.advance(0.0);
    assert_eq!(
        (appearance.get_untracked(), theme.get_untracked()),
        (Appearance::Light, UiPalette::light().map(Color::from))
    );
}

#[rouge_core::test]
fn a_chosen_scheme_is_worn_in_each_appearance_until_the_app_sets_its_own_palette() {
    let (mut ui, (scheme, theme)) =
        TestUiBuilder::default().build_with(|| (div(), (scheme(), Theme::current())));
    let rio = |appearance| Scheme::Rio.palette(appearance).map(Color::from);
    scheme.set(Scheme::Rio);
    ui.advance(0.0);
    assert_eq!(theme.get_untracked(), rio(Appearance::Light));
    ui.set_appearance(Appearance::Dark);
    assert_eq!(
        theme.get_untracked(),
        rio(Appearance::Dark),
        "the scheme follows the system"
    );
    scheme.set(Scheme::Nisene);
    ui.advance(0.0);
    assert_eq!(theme.get_untracked(), UiPalette::dark().map(Color::from));

    let custom = UiPalette {
        accent: Rgba::new(220, 140, 100, 255),
        ..UiPalette::dark()
    };
    theme.set(custom);
    scheme.set(Scheme::Rio);
    ui.advance(0.0);
    assert_eq!(
        theme.get_untracked(),
        custom.map(Color::from),
        "a palette of the app's own is kept"
    );
}

#[rouge_core::test]
fn a_custom_root_palette_is_kept_when_the_system_appearance_changes() {
    let custom = UiPalette {
        accent: Rgba::new(220, 140, 100, 255),
        ..UiPalette::light()
    };
    let (mut ui, theme) = TestUiBuilder::default()
        .palette(custom)
        .build_with(|| (div(), Theme::current()));
    ui.set_appearance(Appearance::Dark);
    assert_eq!(theme.get_untracked(), custom.map(Color::from));
}

#[rouge_core::test]
fn content_on_an_accent_fill_takes_the_accent_foreground_and_returns_when_it_leaves() -> TestResult
{
    let selected = signal(false);
    let mut ui = TestUiBuilder::default().size(200.0, 100.0).build(move || {
        let swatch =
            |left: f32, fill: Fill| div().absolute().left(left).top(10.0).size(20.0).bg(fill);
        div()
            .size_full()
            .bg(Ground::Surface)
            .selected(|style| style.bg(Ground::Accent))
            .is_selected(move || selected.get())
            .child(ink_swatch(10.0, Ink::Text))
            .child(ink_swatch(40.0, Ink::Positive))
            .child(swatch(70.0, Fill::Ground(Ground::Surface)))
            .child(swatch(100.0, Fill::Ink(Ink::Border)).layer())
    });
    let light = UiPalette::light().map(Color::from);
    let at = |ui: &mut TestUi, x: u32| ui.pixel(x, 20);
    let swatches = |ui: &mut TestUi| {
        [15, 45, 75, 105]
            .into_iter()
            .map(|x| ui.pixel(x, 20))
            .collect::<Result<Vec<_>, _>>()
    };
    let rest = swatches(&mut ui)?;
    assert_near(rest[0], light.text.to_rgba8(), "text at rest");
    assert_near(rest[1], light.positive.to_rgba8(), "a tone at rest");

    selected.set(true);
    ui.advance(0.0);
    let ink = light.accent_foreground.to_rgba8();
    assert_near(
        at(&mut ui, 150)?,
        light.accent.to_rgba8(),
        "the fill is the accent",
    );
    assert_near(
        at(&mut ui, 15)?,
        ink,
        "text reads in the accent's foreground",
    );
    assert_near(at(&mut ui, 45)?, ink, "and so do tones");
    let well = at(&mut ui, 75)?;
    assert_ne!(
        well, rest[2],
        "a surface inside becomes a tint of the foreground"
    );
    assert_ne!(well, light.accent.to_rgba8());
    assert_ne!(at(&mut ui, 105)?, rest[3], "a layered child follows too");

    selected.set(false);
    ui.advance(0.0);
    assert_eq!(
        swatches(&mut ui)?,
        rest,
        "leaving the fill restores every colour"
    );
    Ok(())
}

#[rouge_core::test]
fn every_fill_is_a_ground_that_stands_out_and_inks_its_own_content() -> TestResult {
    let light = UiPalette::light().map(Color::from);
    let (dark, wash) = (Color::rgb(0x10_10_10), Color::BLACK.with_alpha(0.04));
    let (accent, raw) = (Ground::Accent, |color| Fill::Ink(Ink::Color(color)));
    let cases = [
        (
            accent,
            Fill::Ground(accent),
            light.accent_foreground,
            light.accent,
            "the same hue again swaps with its foreground",
        ),
        (
            accent,
            Fill::Ground(Ground::Destructive),
            light.destructive,
            light.destructive_foreground,
            "another hue keeps its colour and brings its own foreground",
        ),
        (
            accent,
            Fill::Ground(Ground::Positive),
            light.positive,
            light.canvas,
            "a status hue reads in whichever of text and canvas contrasts more",
        ),
        (
            accent,
            Fill::Inherit,
            light.accent,
            light.accent_foreground,
            "an inherited fill is its ground and keeps the ground's ink",
        ),
        (
            Ground::Canvas,
            raw(dark),
            dark,
            light.canvas,
            "a dark colour turns text light",
        ),
        (
            Ground::Canvas,
            raw(wash),
            wash.over(light.canvas),
            light.text,
            "a faint wash keeps the text of the theme",
        ),
    ];
    let mut ui = TestUiBuilder::default().size(360.0, 100.0).build(move || {
        let bands =
            cases.map(|(outer, inner, ..)| div().w(60.0).h_full().bg(outer).child(well(inner)));
        div().size_full().flex().children(bands)
    });
    for (band, (_, _, fill, ink, name)) in (0..).zip(cases) {
        let left = band * 60 + 10;
        assert_near(ui.pixel(left + 3, 13)?, fill.to_rgba8(), name);
        assert_near(ui.pixel(left + 20, 30)?, ink.to_rgba8(), name);
    }
    Ok(())
}

#[rouge_core::test]
fn an_app_hue_keeps_its_colour_until_it_would_vanish_into_its_ground() -> TestResult {
    let selected = signal(false);
    let light = UiPalette::light().map(Color::from);
    let (blue, yellow) = (light.accent, Color::rgb(0xff_ff_66));
    let mut ui = TestUiBuilder::default().size(200.0, 100.0).build(move || {
        div()
            .size_full()
            .bg(Ground::Surface)
            .selected(|style| style.bg(Ground::Accent))
            .is_selected(move || selected.get())
            .child(ink_swatch(10.0, Ink::Hue(blue)))
            .child(ink_swatch(40.0, Ink::Hue(yellow)))
            .child(ink_swatch(70.0, Ink::Color(blue)))
    });
    assert_near(ui.pixel(15, 20)?, blue.to_rgba8(), "a hue at rest");
    assert_near(ui.pixel(45, 20)?, yellow.to_rgba8(), "another hue at rest");

    selected.set(true);
    ui.advance(0.0);
    assert_near(
        ui.pixel(15, 20)?,
        light.accent_foreground.to_rgba8(),
        "a hue that would vanish takes the ground's ink",
    );
    assert_near(
        ui.pixel(45, 20)?,
        yellow.to_rgba8(),
        "a hue that stands out keeps its colour",
    );
    assert_near(
        ui.pixel(75, 20)?,
        blue.to_rgba8(),
        "a plain colour never changes",
    );
    Ok(())
}

#[rouge_core::test]
fn a_declared_ground_inks_content_that_sits_over_a_fill_it_is_not_inside() -> TestResult {
    let over = signal(false);
    let mut ui = TestUiBuilder::default().size(200.0, 100.0).build(move || {
        let ground = move || {
            if over.get() {
                Fill::Ground(Ground::Accent)
            } else {
                Fill::default()
            }
        };
        div().size_full().bg(Ground::Canvas).child(
            div()
                .size_full()
                .ground(ground)
                .child(ink_swatch(10.0, Ink::Text)),
        )
    });
    let light = UiPalette::light().map(Color::from);
    assert_near(ui.pixel(15, 20)?, light.text.to_rgba8(), "text at rest");
    over.set(true);
    ui.advance(0.0);
    assert_near(
        ui.pixel(15, 20)?,
        light.accent_foreground.to_rgba8(),
        "the content reads as it would on the accent",
    );
    assert_near(
        ui.pixel(100, 60)?,
        light.canvas.to_rgba8(),
        "and the ground itself paints nothing",
    );
    Ok(())
}

fn well(fill: Fill) -> Div {
    div()
        .absolute()
        .left(10.0)
        .top(10.0)
        .size(40.0)
        .bg(fill)
        .child(ink_swatch(10.0, Ink::Text))
}

fn ink_swatch(left: f32, ink: Ink) -> Div {
    div()
        .absolute()
        .left(left)
        .top(10.0)
        .size(20.0)
        .border(10.0)
        .border_color(ink)
}
