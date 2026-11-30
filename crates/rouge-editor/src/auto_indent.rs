use crate::EditError;
use crate::editor::Filter;
use crate::selection::{Selection, SelectionRange};
use crate::transaction::Transaction;

#[derive(Clone, Copy, Debug, Default)]
pub struct AutoIndent;

impl Filter for AutoIndent {
    fn filter(&self, transaction: &mut Transaction) -> Result<(), EditError> {
        let (before, doc) = (transaction.before(), transaction.doc());
        let mut indents = Vec::new();
        for edit in doc.edits_since(before.version()).edits() {
            if !doc.text().slice(edit.new.clone())?.eq_str("\n") {
                continue;
            }
            let line = before.text().to_point(edit.old.start)?.line;
            let start = before.text().line_range(line)?.start;
            let lead = before.text().slice(start..edit.old.start)?.to_string();
            let indent = &lead[..lead.len() - lead.trim_start_matches([' ', '\t']).len()];
            if !indent.is_empty() {
                indents.push((edit.new.end, indent.to_owned()));
            }
        }
        for (at, indent) in indents.iter().rev() {
            transaction.replace(*at..*at, indent)?;
        }
        if let Some(selection) = transaction.selection().filter(|_| !indents.is_empty()) {
            let shift = |offset: usize| {
                let moved = indents.iter().filter(|(at, _)| *at <= offset);
                offset + moved.map(|(_, indent)| indent.len()).sum::<usize>()
            };
            let ranges = selection.ranges().iter().map(|range| SelectionRange {
                anchor: shift(range.anchor),
                head: shift(range.head),
                goal: range.goal,
            });
            let selection = Selection::new(ranges, selection.primary_index())?;
            transaction.select(selection);
        }
        Ok(())
    }
}
