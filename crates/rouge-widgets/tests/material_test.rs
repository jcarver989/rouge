use crate::common::builder;
use rouge_core::testing::{TestError, TestResult};
use rouge_core::view;
use rouge_core::{Color, Styled, UiPalette, div};
use rouge_reactive::Runtime;
use rouge_widgets::{Material, MaterialExt, Materials, UiStyle};

#[test]
fn each_water_lets_through_more_of_the_page_than_the_one_before() -> TestResult {
    let [foam, sea_glass, mist, dew] = [
        Material::Foam,
        Material::SeaGlass,
        Material::Mist,
        Material::Dew,
    ]
    .map(|material| centre(material, Materials::Water));
    let (foam, sea_glass, mist, dew) = (foam?, sea_glass?, mist?, dew?);
    assert_eq!(
        foam,
        Color::from(UiPalette::light().elevated).to_rgba8(),
        "foam is opaque"
    );
    assert!(
        sea_glass[1] > mist[1] && mist[1] > dew[1],
        "tint fades from {sea_glass:?} through {mist:?} to {dew:?}"
    );
    assert!(dew[0] > 220 && dew[1] < 40, "dew is almost clear");
    Ok(())
}

#[test]
fn deep_drains_the_colour_of_the_page_instead_of_going_black() -> TestResult {
    let [red, green, blue, _] = centre(Material::Deep, Materials::Water)?;
    assert!(red < 230, "the page sinks: {red}");
    assert!(
        green > 16 && blue > 16,
        "and loses saturation: {green} {blue}"
    );
    assert!(red > green, "but keeps its hue");
    Ok(())
}

#[test]
fn without_transparency_every_water_is_an_opaque_stand_in() -> TestResult {
    let light = UiPalette::light();
    for (material, role) in [
        (Material::SeaGlass, light.elevated),
        (Material::Mist, light.chrome),
        (Material::Dew, light.elevated),
    ] {
        assert_eq!(
            centre(material, Materials::Solid)?,
            Color::from(role).to_rgba8(),
            "{material:?}"
        );
    }
    Ok(())
}

#[rouge_core::test]
fn dew_bends_the_page_at_its_edge_and_keeps_its_middle_sharp() -> TestResult {
    let striped = |material: Material| {
        let mut ui = builder().build(move || {
            view! {
                <div size_full flex>
                    <div w=100.0 h_full bg=Color::RED/>
                    <div flex_1 h_full bg=Color::BLUE/>
                    <div absolute left=40.0 top=40.0 w=120.0 h=80.0 material=material/>
                </div>
            }
        });
        Ok::<_, TestError>((ui.pixel(96, 80)?, ui.pixel(60, 80)?))
    };
    let (seam, middle) = striped(Material::Dew)?;
    assert!(
        middle[0] > 220 && middle[2] < 40,
        "away from the seam the page is sharp"
    );
    let (frosted, _) = striped(Material::SeaGlass)?;
    assert!(
        seam[2] < frosted[2],
        "dew keeps the seam crisp where sea glass smears it: {seam:?} and {frosted:?}"
    );
    Ok(())
}

fn centre(material: Material, materials: Materials) -> Result<[u8; 4], TestError> {
    let _entered = Runtime::new().enter();
    let mut ui = builder().build(move || {
        UiStyle {
            materials,
            ..UiStyle::current()
        }
        .provide();
        view! {
            <div size_full bg=Color::RED>
                <div absolute left=40.0 top=40.0 w=120.0 h=80.0 material=material/>
            </div>
        }
    });
    ui.pixel(100, 80)
}
