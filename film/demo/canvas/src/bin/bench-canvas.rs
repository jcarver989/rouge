use rouge::core::testing::TestError;
use rouge::prelude::*;
use rouge::widgets::testing::component_test;
use std::time::Instant;
use tide_canvas::{LAYERS, SUBJECT, canvas};

const FRAMES: u32 = 300;

fn main() -> Result<(), TestError> {
    let _entered = Runtime::new().enter();
    let clock = Instant::now();
    let mut ui = component_test()
        .size(1280.0, 720.0)
        .scale(1.5)
        .build(|| canvas(false));
    ui.advance(0.0);
    ui.draw()?;
    ui.wait()?;
    println!("layers {LAYERS}");
    println!("mount_ms {:.1}", clock.elapsed().as_secs_f64() * 1000.0);
    ui.pointer_moved(Point::new(500.0, 360.0));
    let passes = ui.passes();
    for (name, gpu) in [("cpu", false), ("cpu_gpu", true)] {
        let clock = Instant::now();
        for frame in 0..FRAMES {
            let way = if frame < FRAMES / 2 { -3.0 } else { 3.0 };
            ui.scroll(Point::new(way, way * 0.5));
            ui.advance(1.0 / 120.0);
            ui.draw()?;
            if gpu {
                ui.wait()?;
            }
        }
        let cost = clock.elapsed().as_secs_f64() * 1000.0 / f64::from(FRAMES);
        println!("pan_{name}_ms {cost:.3}");
        let clock = Instant::now();
        for frame in 0..FRAMES {
            let factor = if frame < FRAMES / 2 {
                0.985
            } else {
                1.0 / 0.985
            };
            ui.pinch(factor);
            ui.advance(1.0 / 120.0);
            ui.draw()?;
            if gpu {
                ui.wait()?;
            }
        }
        let cost = clock.elapsed().as_secs_f64() * 1000.0 / f64::from(FRAMES);
        println!("zoom_{name}_ms {cost:.3}");
    }
    let after = ui.passes();
    println!(
        "layouts {} paints {}",
        after.0 - passes.0,
        after.1 - passes.1
    );
    let clock = Instant::now();
    ui.click_on(&format!("layer-{SUBJECT}"))?;
    ui.draw()?;
    ui.wait()?;
    println!("select_ms {:.1}", clock.elapsed().as_secs_f64() * 1000.0);
    Ok(())
}
