use rouge_reactive::testing::{counter, in_root, recorder};
use rouge_reactive::{Scope, batch, effect, memo, signal, untrack};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[test]
fn memo_is_lazy() {
    in_root(|| {
        let s = signal(2);
        let (runs, bump) = counter();
        let m = memo(move || {
            bump();
            s.get() * 2
        });
        assert_eq!(runs.get(), 0, "memo must not run before first read");
        assert_eq!(m.get(), 4);
        assert_eq!(runs.get(), 1);
        s.set(3);
        assert_eq!(runs.get(), 1, "unobserved memo must not recompute eagerly");
        assert_eq!(m.get(), 6);
        assert_eq!(runs.get(), 2);
    });
}

#[test]
fn memo_is_cached_while_an_effect_watches_it() {
    in_root(|| {
        let s = signal(2);
        let (runs, bump) = counter();
        let m = memo(move || {
            bump();
            s.get() * 2
        });
        effect(move || {
            m.get();
        });
        assert_eq!((m.get(), m.get_untracked(), runs.get()), (4, 4, 1));
        s.set(3);
        assert_eq!((m.get(), m.get_untracked(), runs.get()), (6, 6, 2));
    });
}

#[test]
fn an_unwatched_memo_recomputes_on_each_read_to_stay_current() {
    in_root(|| {
        let s = signal(1);
        let (runs, bump) = counter();
        let m = memo(move || {
            bump();
            s.get() + 1
        });
        assert_eq!((m.get_untracked(), m.get_untracked()), (2, 2));
        assert_eq!(
            runs.get(),
            2,
            "nothing would tell a cached value it went stale"
        );
        s.set(5);
        assert_eq!((m.get(), m.get_untracked()), (6, 6));
    });
}

#[test]
fn a_memo_unlinks_from_its_sources_when_its_last_effect_is_disposed() {
    in_root(|| {
        let s = signal(1);
        let m = memo(move || s.get() * 2);
        let (first, second) = (Scope::new(), Scope::new());
        for scope in [first, second] {
            scope.run(|| {
                effect(move || {
                    m.get();
                });
            });
        }
        assert!(s.is_observed() && m.is_observed());

        first.dispose();
        assert!(
            s.is_observed() && m.is_observed(),
            "one effect still watches the memo"
        );

        second.dispose();
        assert!(!m.is_observed(), "no effect watches the memo");
        assert!(!s.is_observed(), "so the memo let go of its source");
    });
}

#[test]
fn a_memo_unlinks_when_an_effect_stops_reading_it() {
    in_root(|| {
        let s = signal(1);
        let use_memo = signal(true);
        let m = memo(move || s.get() * 2);
        effect(move || {
            if use_memo.get() {
                m.get();
            }
        });
        assert!(s.is_observed());

        use_memo.set(false);
        assert!(!m.is_observed() && !s.is_observed());
    });
}

#[test]
fn reading_an_unwatched_memo_leaves_its_sources_unobserved() {
    in_root(|| {
        let s = signal(1);
        let inner = memo(move || s.get() + 1);
        let outer = memo(move || inner.get() * 10);

        assert_eq!(outer.get_untracked(), 20);
        assert!(
            !inner.is_observed() && !s.is_observed(),
            "an untracked read"
        );

        assert_eq!(outer.get(), 20);
        assert!(
            !inner.is_observed() && !s.is_observed(),
            "a tracked read outside any effect"
        );

        let (seen, record) = recorder();
        let trigger = signal(0);
        effect(move || {
            trigger.get();
            record((outer.get_untracked(), untrack(|| outer.get())));
        });
        assert!(!s.is_observed(), "reads an effect does not track");

        s.set(2);
        trigger.set(1);
        assert_eq!(*seen.borrow(), [(20, 20), (30, 30)]);
        assert!(!s.is_observed());
    });
}

#[test]
fn an_unwatched_memo_read_again_in_the_same_batch_is_computed_once() {
    in_root(|| {
        let s = signal(1);
        let (runs, bump) = counter();
        let m = memo(move || {
            bump();
            s.get() * 2
        });
        let seen = batch(|| {
            let first = (m.get_untracked(), m.get_untracked());
            s.set(2);
            (first, m.get_untracked())
        });
        assert_eq!((seen, runs.get()), (((2, 2), 4), 2));
        assert!(!s.is_observed(), "and lets go once the batch ends");
    });
}

#[test]
fn an_effect_that_peeks_at_a_memo_and_then_watches_it_computes_it_once() {
    in_root(|| {
        let s = signal(1);
        let (runs, bump) = counter();
        let m = memo(move || {
            bump();
            s.get() * 2
        });
        let (seen, record) = recorder();
        effect(move || {
            let (first, record) = (m.get_untracked(), record.clone());
            effect(move || record((first, m.get())));
        });
        assert_eq!((seen.borrow().clone(), runs.get()), (vec![(2, 2)], 1));
        assert!(s.is_observed());
    });
}

#[test]
fn a_memo_handed_between_effects_in_one_batch_keeps_its_value() {
    in_root(|| {
        let s = signal(1);
        let (runs, bump) = counter();
        let m = memo(move || {
            bump();
            s.get() * 2
        });
        let old = Scope::new();
        old.run(|| {
            effect(move || {
                m.get();
            });
        });
        let (seen, record) = recorder();
        batch(|| {
            old.dispose();
            effect(move || record(m.get()));
        });
        assert_eq!((seen.borrow().clone(), runs.get()), (vec![2], 1));
        s.set(2);
        assert_eq!((seen.borrow().clone(), runs.get()), (vec![2, 4], 2));
    });
}

#[test]
fn unlinking_cascades_through_a_chain_of_memos_and_stops_at_a_watched_one() {
    in_root(|| {
        let s = signal(1);
        let a = memo(move || s.get() + 1);
        let b = memo(move || a.get() + 1);
        let c = memo(move || b.get() + 1);
        let (near, far) = (Scope::new(), Scope::new());
        near.run(|| {
            effect(move || {
                a.get();
            });
        });
        far.run(|| {
            effect(move || {
                c.get();
            });
        });
        assert!(a.is_observed() && b.is_observed() && c.is_observed());

        far.dispose();
        assert!(!c.is_observed() && !b.is_observed());
        assert!(
            a.is_observed() && s.is_observed(),
            "another effect still watches `a`"
        );

        near.dispose();
        assert!(!a.is_observed() && !s.is_observed());
    });
}

#[test]
fn a_memo_that_is_watched_again_relinks_and_reads_fresh_values() {
    in_root(|| {
        let s = signal(1);
        let (runs, bump) = counter();
        let a = memo(move || s.get() + 1);
        let b = memo(move || {
            bump();
            a.get() * 10
        });
        let scope = Scope::new();
        scope.run(|| {
            effect(move || {
                b.get();
            });
        });
        scope.dispose();
        s.set(2);
        assert!(!s.is_observed());

        let (seen, record) = recorder();
        effect(move || record(b.get()));
        assert!(s.is_observed() && a.is_observed() && b.is_observed());
        s.set(3);
        assert_eq!(*seen.borrow(), [30, 40]);
        assert_eq!(runs.get(), 3, "one run each time the value changed");
    });
}

#[test]
fn an_unwatched_memo_read_inside_a_batch_is_current() {
    in_root(|| {
        let s = signal(1);
        let m = memo(move || s.get() * 2);
        assert_eq!(m.get(), 2);
        batch(|| {
            s.set(4);
            assert_eq!(m.get_untracked(), 8);
            s.set(5);
            assert_eq!(m.get_untracked(), 10);
        });
        assert!(!s.is_observed());
    });
}

#[test]
fn memo_short_circuits_when_value_unchanged() {
    in_root(|| {
        let s = signal(1);
        let parity = memo(move || s.get() % 2);
        let (runs, bump) = counter();
        effect(move || {
            parity.get();
            bump();
        });
        assert_eq!(runs.get(), 1);
        s.set(3);
        s.set(5);
        assert_eq!(
            runs.get(),
            1,
            "effect must not re-run when memo value is equal"
        );
        s.set(4);
        assert_eq!(runs.get(), 2);
    });
}

#[test]
fn diamond_is_glitch_free_and_runs_once() {
    in_root(|| {
        let a = signal(1);
        let b = memo(move || a.get() + 1);
        let c = memo(move || a.get() * 10);
        let (seen, record) = recorder();
        effect(move || record((b.get(), c.get())));
        a.set(2);
        a.set(3);
        assert_eq!(*seen.borrow(), vec![(2, 10), (3, 20), (4, 30)]);
    });
}

#[test]
fn deep_chain_propagates() {
    in_root(|| {
        let s = signal(0u64);
        let mut m = memo(move || s.get());
        for _ in 0..200 {
            let prev = m;
            m = memo(move || prev.get() + 1);
        }
        let out = Rc::new(Cell::new(0));
        let out2 = out.clone();
        effect(move || out2.set(m.get()));
        assert_eq!(out.get(), 200);
        s.set(5);
        assert_eq!(out.get(), 205);
    });
}

#[test]
fn reads_inside_batch_see_fresh_memos() {
    in_root(|| {
        let a = signal(1);
        let double = memo(move || a.get() * 2);
        batch(|| {
            a.set(5);
            assert_eq!(double.get(), 10);
        });
    });
}

#[test]
fn memo_owned_nodes_are_disposed_on_recompute() {
    in_root(|| {
        let s = signal(0);
        let owned = Rc::new(RefCell::new(Vec::new()));
        let owned2 = owned.clone();
        let m = memo(move || {
            owned2.borrow_mut().push(signal(s.get()));
            s.get()
        });
        for i in 0..10 {
            s.set(i);
            m.get();
        }
        let alive = owned.borrow().iter().filter(|o| o.is_alive()).count();
        assert_eq!(
            (owned.borrow().len(), alive),
            (10, 1),
            "only the latest run's signal survives"
        );
    });
}
