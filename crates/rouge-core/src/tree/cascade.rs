use super::layers::{Bindings, Slot};
use super::{
    Element, ElementId, Extras, Interaction, Kind, PendingStyle, Rule, Tree, Trigger, Walk,
};
use crate::motion::MotionProp;
use crate::style::{Declaration, Dirty, Style, TextProperties};
use crate::theme::{Fill, Ink};
use std::iter::successors;
use std::mem::{replace, take};

impl Tree {
    fn touch(&mut self, id: ElementId) -> Option<&mut Element> {
        let element = self.elements.get_mut(id)?;
        if element.pending.is_none() {
            element.pending = Some(Box::new(PendingStyle {
                old: element.effective_style().clone(),
                relayout: false,
            }));
            self.dirty_styles.push(id);
        }
        Some(element)
    }

    pub(crate) fn update_style(
        &mut self,
        id: ElementId,
        index: Option<usize>,
        declaration: Declaration,
    ) {
        let Some(element) = self.touch(id) else {
            return;
        };
        if let Some(index) = index
            && let Some(rule) = element
                .extras
                .as_deref_mut()
                .and_then(|extras| extras.rules.last_mut())
            && matches!(rule.trigger, Trigger::Base)
        {
            rule.declarations[index] = declaration;
            return;
        }
        if let Declaration::Pose(prop, value) = declaration {
            let binds = !matches!(value, MotionProp::Value(_));
            if binds || (element.extras()).is_some_and(|extras| !extras.motions.is_empty()) {
                let motions = &mut element.extras.get_or_insert_default().motions;
                motions.retain(|(held, _)| *held != prop);
                motions.extend(binds.then_some((prop, value)));
            }
        }
        let element = &mut self.elements[id];
        let base = element
            .extras
            .as_deref_mut()
            .and_then(|extras| extras.layout.as_deref_mut());
        let direct = base.is_none();
        if element
            .style
            .apply(&declaration, || base.unwrap_or(&mut self.layouts[id].style))
            && direct
            && let Some(pending) = element.pending.as_deref_mut()
        {
            pending.relayout = true;
        }
    }

    pub(crate) fn update_variant(
        &mut self,
        id: ElementId,
        rule: usize,
        index: usize,
        declaration: Declaration,
    ) {
        let Some(extras) = self
            .elements
            .get_mut(id)
            .and_then(|e| e.extras.as_deref_mut())
        else {
            return;
        };
        let values = &mut extras.rules[rule].declarations;
        if index == values.len() {
            values.push(declaration);
            return;
        }
        values[index] = declaration;
        if self.elements[id]
            .extras()
            .is_some_and(|extras| self.matches_rule(id, &extras.rules[rule].trigger))
        {
            self.touch(id);
        }
    }

    pub(crate) fn resolve_styles(&mut self) {
        self.sync_inputs();
        if !self.dirty_styles.is_empty() {
            self.relaid_out();
        }
        while !self.dirty_styles.is_empty() {
            let mut dirty = take(&mut self.dirty_styles);
            dirty.retain(|id| self.elements.get(*id).is_some_and(|e| e.pending.is_some()));
            dirty.sort_by_cached_key(|id| self.depth(*id));
            for id in &dirty {
                self.resolve(*id, false);
            }
            dirty.clear();
            if self.dirty_styles.is_empty() {
                self.dirty_styles = dirty;
            }
        }
    }

    pub(crate) fn resolve_new(&mut self, id: ElementId, ordered: Vec<Declaration>) {
        let overlaps = ordered
            .iter()
            .enumerate()
            .any(|(i, value)| ordered[..i].iter().any(|earlier| value.overlaps(earlier)));
        if overlaps {
            self.touch(id);
            self.elements[id]
                .extras
                .get_or_insert_default()
                .rules
                .push(Rule {
                    trigger: Trigger::Base,
                    declarations: ordered,
                });
        } else {
            for declaration in ordered {
                self.update_style(id, None, declaration);
            }
        }
        if self.elements[id]
            .extras()
            .is_some_and(Extras::follows_input)
        {
            self.touch(id);
        }
        self.resolve(id, true);
    }

    fn depth(&self, id: ElementId) -> usize {
        let mut depth = 0;
        let mut parent = self.elements[id].parent;
        while let Some(id) = parent {
            depth += 1;
            parent = self.elements[id].parent;
        }
        depth
    }

    pub(crate) fn refresh_text_subtree(&mut self, id: ElementId) {
        let mut inherited = TextProperties::default();
        let mut parent = self.elements.get(id).and_then(|element| element.parent);
        while let Some(id) = parent {
            let element = &self.elements[id];
            inherited.inherit(&element.effective_style().text);
            parent = element.parent;
        }
        self.refresh_text(id, &inherited);
    }

    pub(crate) fn set_condition(&mut self, id: ElementId, index: usize, on: bool) {
        let trigger = self
            .elements
            .get_mut(id)
            .and_then(|element| element.extras.as_deref_mut())
            .map(|extras| &mut extras.rules[index].trigger);
        if let Some(Trigger::When(current)) = trigger
            && *current != on
        {
            *current = on;
            self.refresh_variant(id);
        }
    }

    pub(super) fn set_interaction(&mut self, id: ElementId, which: Interaction, on: bool) {
        let Some(element) = self.elements.get_mut(id) else {
            return;
        };
        let unchanged = replace(&mut element.states[which as usize], on) == on;
        if unchanged {
            return;
        }
        let grouped = element
            .extras()
            .is_some_and(|extras| extras.group.is_some());
        match which {
            Interaction::Selected | Interaction::Checked => self.mark_access(id),
            Interaction::Disabled => self.mark_access_subtree(id),
            _ => {}
        }
        if grouped || matches!(which, Interaction::Disabled) {
            self.refresh_variant_subtree(id);
        } else {
            self.refresh_variant(id);
        }
    }

    pub(super) fn refresh_variant_subtree(&mut self, id: ElementId) {
        for id in self.subtree(id) {
            self.refresh_variant(id);
        }
    }

    pub(super) fn refresh_variant(&mut self, id: ElementId) {
        let varies = self
            .elements
            .get(id)
            .and_then(Element::extras)
            .is_some_and(|extras| {
                extras
                    .rules
                    .iter()
                    .any(|r| !matches!(r.trigger, Trigger::Base))
            });
        if varies {
            self.touch(id);
        }
    }

    fn resolve(&mut self, id: ElementId, fresh: bool) {
        let Some(pending) = self.elements.get_mut(id).and_then(|e| e.pending.take()) else {
            if fresh {
                self.sync_backing(id);
            }
            return;
        };
        let PendingStyle { old, relayout } = *pending;
        self.stats.style_resolutions += 1;
        let (bound, changed) = self.resolve_rules(id);
        let relayout = relayout || changed;
        if relayout {
            self.invalidate_layout(id);
        }
        self.sync_pose(id, &old, fresh, bound);
        if fresh {
            self.sync_backing(id);
            return;
        }
        self.invalidate_style(id, &old, relayout);
    }

    fn resolve_rules(&mut self, id: ElementId) -> (Bindings, bool) {
        let mut bound = Bindings::default();
        let element = &self.elements[id];
        let Some(extras) = element.extras() else {
            return (bound, false);
        };
        let mut active: Vec<_> = extras
            .rules
            .iter()
            .filter(|rule| self.matches_rule(id, &rule.trigger))
            .collect();
        active.sort_by_key(|rule| match rule.trigger {
            Trigger::Base => 0,
            Trigger::Interaction(which) => 1 + which as usize,
            _ => usize::MAX,
        });
        for &(prop, value) in &extras.motions {
            bound[prop as usize] = value.binding();
        }
        let current = &self.layouts[id].style;
        let mut layout = extras.layout.as_deref().cloned();
        let mut resolved = None;
        for rule in active {
            let style = resolved.get_or_insert_with(|| Box::new(element.style.clone()));
            for declaration in &rule.declarations {
                style.apply(declaration, || {
                    layout.get_or_insert_with(|| current.clone())
                });
                if let Declaration::Pose(prop, value) = declaration {
                    let slot = &mut bound[*prop as usize];
                    *slot = if matches!(rule.trigger, Trigger::Base) {
                        value.binding()
                    } else {
                        value.binding().or(*slot)
                    };
                }
            }
        }
        let element = &mut self.elements[id];
        element.resolved = resolved;
        let changed = layout.is_some_and(|next| {
            let current = &mut self.layouts[id].style;
            let previous = replace(current, next);
            let changed = previous != *current;
            element
                .extras
                .get_or_insert_default()
                .layout
                .get_or_insert_with(|| Box::new(previous));
            changed
        });
        (bound, changed)
    }

    fn invalidate_style(&mut self, id: ElementId, old: &Style, relayout: bool) {
        let element = &self.elements[id];
        let new = element.effective_style();
        let text = new.text != old.text;
        let reinked = new.grounding() != old.grounding() && {
            let outer = self.backdrop_at(id);
            let within = |fill: Option<Fill>| fill.map_or(outer, |fill| outer.on(fill));
            within(new.grounding()) != within(old.grounding())
        };
        let reshown = new.hidden != old.hidden || new.invisible != old.invisible;
        let flat = element.layer(Slot::Own).is_none();
        let dirty = if relayout {
            Dirty::Layout
        } else {
            new.changes(old, flat)
        };
        if dirty != Dirty::None {
            self.mark_element(id, dirty);
            self.sync_backing(id);
        }
        if reinked {
            self.repaint_within(id);
        }
        if text {
            self.refresh_text_subtree(id);
        }
        if reshown {
            if !self.elements[id].unseen()
                && let Some(target) = self.autofocus_target(id)
            {
                self.pending_autofocus = Some(target);
            }
            self.mark_access_subtree(id);
            if let Some(parent) = self.elements[id].parent {
                self.mark_layer(parent, true);
            }
        }
    }

    fn repaint_within(&mut self, id: ElementId) {
        let Some(element) = self.elements.get(id) else {
            return;
        };
        let inside: Vec<ElementId> = self
            .walk(element.children.iter().copied(), |_, _| Walk::Both)
            .collect();
        for child in inside {
            if self.elements[child].follows_ground() {
                self.mark_element(child, Dirty::Paint);
                self.sync_backing(child);
            }
        }
    }

    fn matches_rule(&self, id: ElementId, trigger: &Trigger) -> bool {
        let element = &self.elements[id];
        match trigger {
            Trigger::Base => true,
            Trigger::Interaction(which) => {
                element.states[*which as usize] && !(element.disabled() && which.pointer())
            }
            Trigger::When(on) => *on,
            Trigger::Input(input, kind) => self
                .inputs
                .iter()
                .any(|(source, current)| source == input && current == kind),
            Trigger::GroupHover(name) => {
                !self.is_disabled(id)
                    && successors(element.parent, |&id| self.elements[id].parent).any(|id| {
                        let ancestor = &self.elements[id];
                        ancestor.states[Interaction::Hover as usize]
                            && ancestor.extras().and_then(|extras| extras.group.as_ref())
                                == Some(name)
                    })
            }
        }
    }

    fn refresh_text(&mut self, id: ElementId, inherited: &TextProperties) {
        let Some(element) = self.elements.get(id) else {
            return;
        };
        let mut properties = element.effective_style().text.clone();
        properties.inherit(inherited);
        let children = element.children.clone();
        if let Some(text) = element.kind.text() {
            let mut style = text.style.clone();
            properties.apply(&mut style);
            let color = properties.color.unwrap_or(Ink::Text);
            let dirty = if style != text.style {
                Dirty::Layout
            } else if color != text.color {
                Dirty::Paint
            } else {
                Dirty::None
            };
            if dirty != Dirty::None {
                self.update_text(id, dirty, |text| {
                    text.style = style;
                    text.color = color;
                });
            }
        } else if let Kind::Canvas(canvas) = &element.kind
            && canvas.text_color != properties.color
        {
            if let Some(Kind::Canvas(canvas)) = self.elements.get_mut(id).map(|e| &mut e.kind) {
                canvas.text_color = properties.color;
            }
            self.mark_element(id, Dirty::Paint);
        }
        for child in children {
            self.refresh_text(child, &properties);
        }
    }
}
