use rouge_core::testing::TestResult;
use rouge_core::{Commit, Credit, Debt, Frame};

#[test]
fn a_credit_numbers_each_commit_and_returns_when_the_last_is_acknowledged() -> TestResult {
    let mut credit = Credit::default();
    assert!(credit.available());
    let first = credit.send(Commit::default());
    assert_eq!(first.seq, 1);
    assert!(!credit.available());
    credit.acknowledge(&shown(first.seq));
    assert!(credit.available());
    let second = credit.send(Commit::default());
    assert_eq!(second.seq, 2);
    credit.acknowledge(&shown(first.seq));
    assert!(
        !credit.available(),
        "an older acknowledgement does not count"
    );
    credit.acknowledge(&shown(second.seq));
    assert!(credit.available());
    Ok(())
}

#[test]
fn a_required_commit_is_sent_while_another_is_in_flight_and_its_answer_covers_both() -> TestResult {
    let mut credit = Credit::default();
    let stale = credit.send(Commit::default());
    credit.require();
    assert!(credit.due());
    assert!(credit.available(), "a required commit need not wait");
    let required = credit.send(Commit::default());
    assert!(!credit.due());
    assert!(
        !credit.available(),
        "and once it is sent, the next one does"
    );
    credit.acknowledge(&shown(required.seq));
    credit.acknowledge(&shown(stale.seq));
    assert!(
        credit.available() && credit.settled(),
        "a late answer to the older commit changes nothing"
    );
    Ok(())
}

#[test]
fn a_required_commit_is_due_until_sent_and_settled_once_it_is_acknowledged() -> TestResult {
    let mut credit = Credit::default();
    let before = credit.send(Commit::default());
    credit.require();
    assert!(credit.due());
    credit.acknowledge(&shown(before.seq));
    assert!(
        !credit.settled(),
        "acknowledged, but laid out before it was required"
    );
    let carrying = credit.send(Commit::default());
    assert!(!credit.due());
    assert!(!credit.settled());
    credit.acknowledge(&shown(carrying.seq));
    assert!(credit.settled());
    Ok(())
}

#[test]
fn a_debt_answers_the_newest_commit_once() -> TestResult {
    let mut debt = Debt::default();
    assert!(!debt.due(), "nothing is due before the first commit");
    assert_eq!(debt.answer((100, 100), None), None);
    debt.receive(1);
    debt.receive(2);
    assert!(debt.due());
    let answered = debt.answer((100, 100), None);
    assert_eq!(answered.map(|frame| frame.seq), Some(2));
    assert_eq!(debt.answer((100, 100), None), None, "only once");
    assert!(debt.due(), "answered is not shown");
    debt.show();
    assert!(!debt.due());
    Ok(())
}

#[test]
fn a_lost_target_is_due_again_without_owing_an_answer() -> TestResult {
    let mut debt = Debt::default();
    debt.receive(1);
    debt.show();
    debt.answer((100, 100), None);
    debt.lose();
    assert!(debt.lost() && debt.due());
    assert_eq!(debt.answer((100, 100), None), None);
    debt.show();
    assert!(!debt.lost() && !debt.due());
    Ok(())
}

#[test]
fn a_debt_holds_until_the_required_commit_arrives_and_settles_once_it_is_answered() -> TestResult {
    let mut debt = Debt::default();
    debt.receive(1);
    debt.require();
    assert!(debt.held(), "the next commit is laid out for the new size");
    assert!(!debt.settled());
    debt.receive(2);
    assert!(!debt.held());
    assert!(!debt.settled());
    debt.show();
    debt.answer((120, 80), None);
    assert!(debt.settled());
    Ok(())
}

#[test]
fn both_halves_agree_on_which_commit_is_required() -> TestResult {
    let (mut credit, mut debt) = (Credit::default(), Debt::default());
    let first = credit.send(Commit::default());
    debt.receive(first.seq);
    credit.require();
    debt.require();
    let required = credit.send(Commit::default());
    assert!(debt.held());
    debt.receive(required.seq);
    assert!(!debt.held());
    debt.show();
    let answered = debt
        .answer((120, 80), None)
        .ok_or("the required commit is owed")?;
    credit.acknowledge(&answered);
    assert!(credit.settled() && debt.settled() && credit.available());
    Ok(())
}

fn shown(seq: u64) -> Frame {
    Frame {
        seq,
        size: (100, 100),
        composite: None,
    }
}
