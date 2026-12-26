use super::edit::EditScope;
use super::events::{Event, Listener, On};
use super::{Element, ElementId, Interaction, Tree, Walk};
use crate::event::FocusEvent;
use crate::focus::FocusHandle;
use crate::style::Dirty;
use crate::window::{Sent, WindowCommand};
use rouge_reactive::batch;
use rouge_render::Point;
use std::rc::Rc;

pub(super) type ReplacedFocus = (u64, Option<(String, Point, Box<EditScope>)>);

#[derive(Clone, Copy, Default)]
pub(crate) struct FocusSpec {
    pub tab_index: i32,
    pub handle: Option<FocusHandle>,
}

impl Element {
    fn focus(&self) -> Option<FocusSpec> {
        self.extras()?.focus
    }
}

impl Tree {
    pub(crate) fn focused(&self) -> Option<ElementId> {
        self.focused
    }

    pub(crate) fn settle_focus(&mut self) {
        let fallback = self.focus_fallback.take();
        self.restore_replaced_focus();
        if self.focused.is_none()
            && let Some(fallback) = fallback.filter(|id| self.elements.contains_key(*id))
        {
            self.set_focus(Some(fallback), self.focus_visible);
        }
    }

    pub(crate) fn focus_path(&self) -> Vec<ElementId> {
        if let Some(focused) = self.focused {
            return self.chain(focused);
        }
        let mut path = vec![self.root];
        let first = self.elements[self.root].children.first().copied();
        let mut view = first.filter(|id| Some(*id) != self.overlay);
        while let Some(id) = view.take() {
            path.push(id);
            let mut children = self.elements[id].children.iter().copied();
            if let Some(host) = children.find(|id| {
                let element = &self.elements[*id];
                element.flags.root_host && !element.unseen()
            }) {
                path.push(host);
                view = self.elements[host].children.first().copied();
            }
        }
        path
    }

    pub(crate) fn set_focus(&mut self, target: Option<ElementId>, visible: bool) {
        let target = target.filter(|id| self.is_focusable(*id));
        let previous = self.focused;
        if previous == target && (self.focus_visible == visible || target.is_none()) {
            return;
        }
        (self.focused, self.focus_visible) = (target, visible);
        let mut calls: Vec<(Vec<Listener>, Option<FocusHandle>, bool)> = Vec::new();
        if previous != target {
            Rc::make_mut(&mut self.clipboard_target);
            for (id, on) in [(previous, false), (target, true)] {
                let Some(element) = id.and_then(|id| self.elements.get(id)) else {
                    continue;
                };
                let handlers = element.listeners(if on { On::Focus } else { On::Blur });
                let handle = element.focus().and_then(|focus| focus.handle);
                calls.push((handlers, handle, on));
                let leaves = id.map_or_default(|id| self.edit_leaves(id));
                for (leaf, _) in leaves {
                    self.mark_element(leaf, Dirty::Paint);
                }
            }
        }
        for id in previous.into_iter().filter(|id| Some(*id) != target) {
            self.set_interaction(id, Interaction::Focus, false);
            self.set_interaction(id, Interaction::FocusVisible, false);
        }
        if let Some(id) = target {
            if let Some(scope) = self.elements[id].edit_scope_mut() {
                scope.activity = self.time;
                scope.caret_hidden = false;
            }
            self.set_interaction(id, Interaction::Focus, true);
            self.set_interaction(id, Interaction::FocusVisible, visible);
        }
        self.publish_bindings();
        let event = FocusEvent { visible };
        batch(|| {
            for (handlers, handle, on) in &calls {
                if let Some(handle) = handle {
                    handle.publish(*on);
                }
                for handler in handlers {
                    handler(&Event::Focus(&event));
                }
            }
        });
    }

    pub(crate) fn focus_pointer(&mut self) {
        if self
            .hover_path
            .iter()
            .any(|id| self.elements[*id].flags.preserve_focus)
        {
            return;
        }
        self.pending_autofocus = None;
        let target = self
            .hover_path
            .iter()
            .rev()
            .find(|id| self.is_focusable(**id))
            .copied();
        self.set_focus(target, false);
    }

    pub(crate) fn focus_handle(&mut self, handle: u64, focus: bool) {
        let Some((element, _)) = self.handles.get(&handle).copied() else {
            return;
        };
        self.pending_autofocus = None;
        if focus {
            self.queue.post(Sent::Window(WindowCommand::ClaimKeyboard));
            self.set_focus(Some(element), self.focus_visible);
        } else if self.focused == Some(element) {
            self.set_focus(None, false);
        }
    }

    pub(crate) fn autofocus(&mut self, id: ElementId) {
        if !self.is_focusable(id) {
            self.pending_autofocus = Some(id);
            return;
        }
        self.pending_autofocus = None;
        if self.focused != Some(id) {
            self.queue.post(Sent::Window(WindowCommand::ClaimKeyboard));
            self.restore.retain(|(owner, _)| *owner != id);
            self.restore.push((id, self.focused));
            self.set_focus(Some(id), self.focus_visible);
        }
    }

    pub(super) fn autofocus_target(&self, root: ElementId) -> Option<ElementId> {
        self.reachable(root, |id| {
            self.elements[id].flags.autofocus && self.is_focusable(id)
        })
        .last()
    }

    pub(crate) fn activate_view(&mut self) {
        if crate::input().get_untracked().is_touch() {
            return;
        }
        let scope = self.focus_owner().unwrap_or(self.root);
        if let Some(id) = self.autofocus_target(scope) {
            self.queue.post(Sent::Window(WindowCommand::ClaimKeyboard));
            self.set_focus(Some(id), false);
        }
    }

    pub(crate) fn claim_pending_autofocus(&mut self) -> bool {
        let Some(id) = self.pending_autofocus.filter(|id| self.is_focusable(*id)) else {
            return false;
        };
        if self
            .focus_owner()
            .is_some_and(|scope| !self.chain(id).contains(&scope))
        {
            self.pending_autofocus = None;
            return false;
        }
        self.autofocus(id);
        true
    }

    pub(crate) fn focus_next(&mut self, reverse: bool) -> bool {
        self.pending_autofocus = None;
        let stops = self.tab_stops();
        if stops.is_empty() {
            return false;
        }
        let current = self
            .focused
            .and_then(|focused| stops.iter().position(|stop| *stop == focused));
        let next = match (current, reverse) {
            (Some(index), false) => (index + 1) % stops.len(),
            (Some(index), true) => (index + stops.len() - 1) % stops.len(),
            (None, false) => 0,
            (None, true) => stops.len() - 1,
        };
        self.set_focus(Some(stops[next]), true);
        true
    }

    pub(crate) fn set_state(&mut self, id: ElementId, which: Interaction, on: bool) {
        self.set_interaction(id, which, on);
        if which == Interaction::Disabled
            && self
                .focused
                .is_some_and(|focused| self.is_disabled(focused))
        {
            self.set_focus(None, false);
        }
    }

    pub(super) fn is_disabled(&self, id: ElementId) -> bool {
        self.chain(id)
            .iter()
            .any(|id| self.elements[*id].disabled())
    }

    pub(super) fn replace_focus(&mut self, removed: &[ElementId]) {
        let Some(focused) = self
            .focused
            .filter(|id| self.chain(*id).iter().any(|id| removed.contains(id)))
        else {
            return;
        };
        let element = &mut self.elements[focused];
        if let Some(handle) = element.focus().and_then(|focus| focus.handle) {
            let text = element.kind.text();
            let content = text.map_or_else(String::new, |text| text.content.clone());
            let scroll = text.map_or(Point::ZERO, |text| text.inset - text.offset());
            let scope = element
                .extras
                .as_deref_mut()
                .and_then(|e| e.edit_scope.take());
            self.replaced_focus = Some((handle.id(), scope.map(|scope| (content, scroll, scope))));
        }
    }

    pub(super) fn forget_focus(&mut self) {
        let elements = &self.elements;
        self.handles.retain(|_, (element, handle)| {
            let alive = elements.contains_key(*element);
            if !alive {
                handle.publish(false);
            }
            alive
        });
        let alive = |id: &ElementId| elements.contains_key(*id);
        let mut gone = self.restore.iter().rev().filter(|(owner, _)| !alive(owner));
        let fallback = gone.find_map(|(_, previous)| previous.filter(alive));
        self.restore.retain(|(owner, _)| alive(owner));
        self.pending_autofocus = self.pending_autofocus.filter(alive);
        if self.focused.is_some_and(|focused| !alive(&focused)) {
            self.focused = None;
            Rc::make_mut(&mut self.clipboard_target);
            self.focus_fallback = fallback;
        } else if self.focus_fallback.is_some_and(|pending| !alive(&pending)) {
            self.focus_fallback = fallback;
        }
    }

    fn restore_replaced_focus(&mut self) {
        let Some((handle, edit)) = self.replaced_focus.take() else {
            return;
        };
        let Some((new, _)) = self
            .handles
            .get(&handle)
            .copied()
            .filter(|(id, _)| self.is_focusable(*id))
        else {
            return;
        };
        if let Some((content, scroll, old)) = edit {
            let element = &mut self.elements[new];
            let text = element.kind.text_mut();
            let same = text.as_ref().is_none_or(|text| text.content == content);
            if let Some(leaf) = text.and_then(|text| text.edit.as_mut()) {
                leaf.scroll = scroll;
            }
            self.restore_edit(new, *old, same);
        }
        self.set_focus(Some(new), self.focus_visible);
    }

    fn is_focusable(&self, id: ElementId) -> bool {
        let chain = self.chain(id);
        let attached = chain.first() == Some(&self.root);
        let usable = chain.iter().all(|id| {
            let element = &self.elements[*id];
            !element.unseen() && !element.disabled()
        });
        attached && usable && self.elements[id].focus().is_some()
    }

    pub(crate) fn binding_path(&self) -> Vec<ElementId> {
        self.limit_to_modal(self.focus_path())
    }

    pub(crate) fn key_path(&self) -> Vec<ElementId> {
        self.limit_to_modal(self.focus_path_with_owner())
    }

    fn focus_path_with_owner(&self) -> Vec<ElementId> {
        let path = self.focus_path();
        let Some(owner) = self.focused.and_then(|_| self.focus_owner()) else {
            return path;
        };
        let owner = self.chain(owner);
        let shared = path.iter().zip(&owner).take_while(|(a, b)| a == b).count();
        [&path[..shared], &owner[shared..], &path[shared..]].concat()
    }

    fn limit_to_modal(&self, mut path: Vec<ElementId>) -> Vec<ElementId> {
        if let Some(start) = path
            .iter()
            .rposition(|id| self.elements[*id].flags.modal_focus_scope)
        {
            path.drain(..start);
        }
        path
    }

    pub(crate) fn in_modal(&self, path: &[ElementId]) -> bool {
        path.first()
            .is_some_and(|id| self.elements[*id].flags.modal_focus_scope)
    }

    fn focus_owner(&self) -> Option<ElementId> {
        let scoped = |id: &ElementId| self.elements[*id].flags.focus_scope;
        if let Some(focused) = self.focused {
            let path = self.chain(focused);
            let mut owner = path.iter().rev().find(|id| scoped(id)).copied();
            for &id in path.iter().rev() {
                if Some(id) == owner {
                    break;
                }
                if let Some(extras) = self.elements[id].extras()
                    && !extras.anchors.is_empty()
                {
                    let found = self.reachable(self.root, |scope| {
                        let extension = self.elements[scope]
                            .extras()
                            .and_then(|e| e.focus_extension);
                        extension.is_some_and(|target| extras.anchors.contains(&target))
                    });
                    if let Some(scope) = found.last() {
                        owner = Some(scope);
                        break;
                    }
                }
            }
            owner
        } else {
            self.reachable(self.root, |id| scoped(&id)).last()
        }
    }

    fn tab_stops(&self) -> Vec<ElementId> {
        let extension = |id: ElementId| {
            self.elements[id]
                .extras()
                .and_then(|extras| extras.focus_extension)
        };
        let has_anchor = |id: ElementId, target| {
            self.elements[id]
                .extras()
                .is_some_and(|extras| extras.anchors.contains(&target))
        };
        let scope = self.focus_owner();
        let stop = |id: ElementId| {
            self.elements[id]
                .focus()
                .is_some_and(|focus| focus.tab_index >= 0)
        };
        let mut stops: Vec<_> = self.reachable(scope.unwrap_or(self.root), stop).collect();
        if let Some(target) = scope.and_then(extension) {
            for id in self.reachable(self.root, |id| {
                has_anchor(id, target) && !self.shown_bounds(id).is_empty()
            }) {
                stops.extend(self.reachable(id, stop));
            }
        }
        stops.sort_by_key(
            |id| match self.elements[*id].focus().map_or(0, |f| f.tab_index) {
                0 => i32::MAX,
                index => index,
            },
        );
        stops
    }

    fn reachable(
        &self,
        from: ElementId,
        wanted: impl Fn(ElementId) -> bool,
    ) -> impl Iterator<Item = ElementId> {
        self.walk([from], move |id, element| {
            if element.hidden() || element.disabled() {
                Walk::Prune
            } else if wanted(id) {
                Walk::Both
            } else {
                Walk::Descend
            }
        })
    }
}
