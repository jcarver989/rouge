#![cfg(all(feature = "persist", not(target_arch = "wasm32")))]

use rouge::core::testing::{TestResult, TestUi, TestUiBuilder};
use rouge::persist::{FileStorage, MemoryStorage, Storage};
use rouge::prelude::*;
use std::fs::read_to_string;
use std::rc::Rc;

#[rouge::test]
fn a_persisted_signal_is_saved_when_its_window_closes_and_restored_on_the_next() {
    let storage = MemoryStorage::default();
    let (ui, count) = window(storage.clone(), 1);
    count.set(7);
    drop(ui);
    assert_eq!(storage.get("count").as_deref(), Some("7"));
    let (_ui, restored) = window(storage, 0);
    assert_eq!(restored.get_untracked(), 7);
}

#[rouge::test]
fn unreadable_saved_state_is_ignored() {
    let storage = MemoryStorage::default();
    storage.insert("count", "not json");
    let (_ui, count) = window(storage, 3);
    assert_eq!(count.get_untracked(), 3);
}

#[rouge::test]
fn file_storage_keeps_each_key_in_its_own_file() -> TestResult {
    let dir = tempfile::tempdir()?;
    let storage = FileStorage::new(dir.path().join("nested"));
    drop(storage.write("count", "7".to_owned()));
    drop(storage);
    assert_eq!(read_to_string(dir.path().join("nested/count.json"))?, "7");
    let (mut ui, restored) = window(FileStorage::new(dir.path().join("nested")), 0);
    assert!(ui.wait_until(|_| restored.get_untracked() == 7));
    Ok(())
}

#[rouge::test]
fn file_storage_removes_a_key_after_its_earlier_writes() -> TestResult {
    let dir = tempfile::tempdir()?;
    let storage = FileStorage::new(dir.path());
    drop(storage.write("count", "7".to_owned()));
    drop(storage.write("other", "8".to_owned()));
    drop(storage.remove("count"));
    drop(storage.remove("never-written"));
    drop(storage);
    assert!(!dir.path().join("count.json").exists());
    assert_eq!(read_to_string(dir.path().join("other.json"))?, "8");
    Ok(())
}

#[rouge::test]
fn file_storage_removes_every_key_with_a_prefix() -> TestResult {
    let dir = tempfile::tempdir()?;
    let storage = FileStorage::new(dir.path());
    drop(storage.write("ada.count", "7".to_owned()));
    drop(storage.write("ada.other", "8".to_owned()));
    drop(storage.write("adam.count", "9".to_owned()));
    drop(storage.remove_prefix("ada."));
    drop(storage);
    assert!(!dir.path().join("ada.count.json").exists());
    assert!(!dir.path().join("ada.other.json").exists());
    assert_eq!(read_to_string(dir.path().join("adam.count.json"))?, "9");
    Ok(())
}

#[rouge::test]
fn memory_storage_removes_every_key_with_a_prefix() {
    let storage = MemoryStorage::default();
    storage.insert("ada.count", "7");
    storage.insert("adam.count", "9");
    drop(storage.remove_prefix("ada."));
    assert_eq!(storage.get("ada.count"), None);
    assert_eq!(storage.get("adam.count").as_deref(), Some("9"));
}

fn window(storage: impl Storage + 'static, initial: u32) -> (TestUi, Signal<u32>) {
    let (mut ui, count) = TestUiBuilder::default().build_with(move || {
        provide_storage(Rc::new(storage));
        (div(), persisted("count", signal(initial)))
    });
    ui.advance(0.0);
    (ui, count)
}
