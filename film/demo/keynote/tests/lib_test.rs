use keynote::{FPS, FRAMES, Film, chapter};
use rouge::core::{Outline, testing::TestResult};
use rouge::prelude::*;
use rouge::widgets::testing::component_test;
use std::error::Error;
use std::fs::write;
use tempfile::tempdir;

#[test]
fn chapters_begin_on_the_locked_frames() {
    let starts = [
        0, 495, 1080, 1620, 2700, 3060, 3780, 4500, 5040, 5760, 6840, 7560, 7920, 8100, 8550, 8880,
        9180, 9540, 9720, 9990, 10260, 10440, 11160,
    ];
    assert_eq!(FPS, 60);
    assert_eq!(FRAMES, 12780);
    for (index, start) in starts.into_iter().enumerate() {
        assert_eq!(chapter(start), index);
        if start > 0 {
            assert_eq!(chapter(start - 1), index - 1);
        }
    }
    assert_eq!(chapter(FRAMES - 1), 22);
}

#[rouge::test]
fn the_credit_follows_black_and_holds_until_the_poster() -> TestResult {
    let film = film_with_test_plates()?;
    let frame = signal(193 * FPS + FPS / 2);
    let mut ui = component_test()
        .size(960., 540.)
        .build(move || film.view(frame));
    let black = ui.render()?;
    let (pixels, _) = black.pixels.as_chunks::<4>();
    assert!(pixels.iter().all(|&p| p == [0, 0, 0, 255]));
    frame.set(195 * FPS);
    ui.advance(0.);
    let reveal = ui.render()?.digest();
    assert_ne!(reveal, black.digest());
    frame.set(198 * FPS);
    ui.advance(0.);
    assert_ne!(ui.render()?.digest(), reveal);
    frame.set(205 * FPS);
    ui.advance(0.);
    let scrub = ui.render()?.digest();
    assert_ne!(scrub, black.digest());
    frame.set(203 * FPS);
    ui.advance(0.);
    assert_ne!(ui.render()?.digest(), scrub);
    frame.set(211 * FPS);
    ui.advance(0.);
    let credit = ui.render()?.digest();
    assert_ne!(credit, black.digest());
    frame.set(FRAMES - 1);
    ui.advance(0.);
    assert_eq!(ui.render()?.digest(), credit);
    frame.set(FRAMES);
    ui.advance(0.);
    assert_ne!(ui.render()?.digest(), credit);
    Ok(())
}

#[rouge::test]
fn scrubbing_back_then_dragging_the_phone_updates_all_three_clocks_without_advancing() -> TestResult
{
    let film = film_with_test_plates()?;
    let frame = signal(191 * FPS);
    let mut ui = component_test()
        .size(1280., 784.)
        .build(move || film.scrub(frame));
    ui.play("drag @1100,752 924.5 752")?;
    let paused = frame.get();
    assert_eq!(chapter(paused), 16);
    assert_clocks(&ui.outline(), "5:45 AM");
    ui.play("drag @1079,497 1127.2 497")?;
    assert_clocks(&ui.outline(), "7:30 AM");
    ui.play("drag @1127,497 1060 497")?;
    assert_clocks(&ui.outline(), "5:30 AM");
    assert_eq!(frame.get(), paused);
    Ok(())
}

#[rouge::test]
fn the_same_frame_drives_live_apps_after_seeking_in_either_direction() -> TestResult {
    let film = film_with_test_plates()?;
    let frame = signal(149 * FPS);
    let mut ui = component_test()
        .size(1280., 720.)
        .scale(2.)
        .build(move || film.view(frame));
    ui.play("expect text clock \"5:45 AM\"")?;
    ui.play("click time")?;
    ui.play("expect text clock \"7:30 AM\"")?;
    frame.set(151 * FPS);
    ui.play("expect text clock \"7:30 AM\"")?;
    frame.set(9440);
    ui.advance(0.);
    assert_clocks(&ui.outline(), "6:43 AM");
    ui.play("click time#1")?;
    assert_clocks(&ui.outline(), "7:30 AM");
    frame.set(163 * FPS);
    ui.play("expect text total \"10,000\"")?;
    frame.set(169 * FPS);
    ui.play("expect exists exposure")?;
    frame.set(172 * FPS);
    ui.play("expect missing exposure")?;
    ui.play("expect exists mountain")?;
    let before = ui.render()?.digest();
    frame.set(177 * FPS);
    ui.advance(0.);
    assert_ne!(ui.render()?.digest(), before);
    frame.set(172 * FPS);
    ui.advance(0.);
    assert_eq!(ui.render()?.digest(), before);
    frame.set(67 * FPS);
    ui.play("expect exists sheet")?;
    ui.set_size(Size::new(1920., 1080.));
    for i in 4295..4320 {
        frame.set(i);
        ui.advance(0.);
        ui.render()?;
    }
    frame.set(75 * FPS + 30);
    ui.play("expect missing sheet")?;
    ui.render()?;
    frame.set(149 * FPS);
    ui.play("expect text clock \"5:45 AM\"")?;
    Ok(())
}

fn assert_clocks(screens: &Outline, expected: &str) {
    let times = screens
        .nodes
        .iter()
        .filter(|node| node.test_id.as_deref() == Some("clock"))
        .map(|node| node.label.as_deref())
        .collect::<Vec<_>>();
    assert_eq!(times, [Some(expected); 3]);
}

fn film_with_test_plates() -> Result<Film, Box<dyn Error>> {
    let dir = tempdir()?;
    let image = component_test()
        .size(16., 9.)
        .build(|| div().size_full().bg(Color::BLUE))
        .render()?
        .to_png()?;
    for file in Film::plates() {
        write(dir.path().join(file), &image)?;
    }
    Ok(Film::load(dir.path())?)
}
