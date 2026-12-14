use rouge_reactive::testing::{Driver, TestResult, advance_time, pause_time};
use rouge_reactive::{poll_tasks, signal, sleep, spawn};
use std::time::{Duration, Instant};

#[test]
fn sleeps_add_up_and_complete_in_deadline_order() -> TestResult {
    let driver = Driver::new();
    let log = signal(Vec::new());
    let started = Instant::now();
    for ms in [30, 5, 15] {
        spawn(async move {
            sleep(Duration::from_millis(ms / 2)).await;
            sleep(Duration::from_millis(ms - ms / 2)).await;
            log.update(|l| l.push(ms));
        });
    }
    driver.run_until(|| log.with(Vec::len) == 3)?;
    assert_eq!(log.get(), [5, 15, 30]);
    assert!(
        started.elapsed() >= Duration::from_millis(30),
        "sequential sleeps add up"
    );
    Ok(())
}

#[test]
fn a_sleep_in_paused_time_waits_for_the_clock_to_pass_its_deadline() {
    let _driver = Driver::new();
    pause_time();
    let log = signal(Vec::new());
    for ms in [300, 100, 200] {
        spawn(async move {
            sleep(Duration::from_millis(ms)).await;
            log.update(|l| l.push(ms));
        });
    }
    poll_tasks();

    advance_time(Duration::from_millis(99));
    poll_tasks();
    assert!(log.with(Vec::is_empty));

    advance_time(Duration::from_millis(101));
    poll_tasks();
    assert_eq!(log.get(), [100, 200]);

    advance_time(Duration::from_secs(60));
    poll_tasks();
    assert_eq!(log.get(), [100, 200, 300]);
}

#[test]
fn zero_sleep_is_ready_on_first_poll() {
    let _driver = Driver::new();
    let done = signal(false);
    spawn(async move {
        sleep(Duration::ZERO).await;
        done.set(true);
    });
    poll_tasks();
    assert!(done.get());
}
