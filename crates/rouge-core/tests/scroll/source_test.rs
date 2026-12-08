use rouge_core::{VirtualItems, VirtualSource, virtual_items};
use rouge_reactive::{Runtime, batch, keyed_list, signal};

#[test]
fn a_keyed_list_keys_rows_by_its_own_keys_and_remounts_a_key_inserted_again() {
    let _rt = Runtime::new().enter();
    let list = keyed_list(|(id, _): &(&'static str, u32)| *id);
    list.extend([("a", 1), ("b", 2)]);
    assert_eq!((list.key(1), list.index_of(&"b")), (Some("b"), Some(1)));
    assert_eq!(list.with_item(1, |(_, plays)| *plays), Some(2));
    let first = list.entry(0);
    batch(|| {
        list.remove(&"a");
        list.prepend(("a", 3));
    });
    assert_eq!(list.key(0), Some("a"), "the key stays the same");
    assert_ne!(list.entry(0), first, "but the entry is a new one");
    assert_eq!(list.with_item(0, |(_, plays)| *plays), Some(3));
}

#[test]
fn indexed_sources_key_rows_by_index_and_lend_their_items() {
    let _rt = Runtime::new().enter();
    let words = signal(vec!["alpha", "beta"]);
    assert_eq!(
        (words.len(), words.key(1), words.key(2)),
        (2, Some(1), None)
    );
    assert_eq!(words.with_item(1, |word| word.len()), Some(4));
    assert_eq!(words.read_only().with_item(0, |word| *word), Some("alpha"));
    let squares = virtual_items(|| 3, |index| index * index);
    assert_eq!(
        (squares.len(), squares.key(2), squares.key(3)),
        (3, Some(2), None)
    );
    assert_eq!(squares.index_of(&2), Some(2));
    assert_eq!(squares.with_item(2, |square| *square), Some(4));
    assert_eq!(squares.with_item(3, |square| *square), None);
}
