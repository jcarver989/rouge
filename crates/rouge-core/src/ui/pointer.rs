use super::Ui;
use super::gesture::{DRAG_SLOP, Drag, Gesture, Movement, ScrollDrag};
use crate::event::{
    DragEvent, DragPhase, FileDropEvent, FileDropPhase, PinchEvent, PointerButton, PointerEvent,
    ScrollEvent, TouchPhase,
};
use crate::file::IncomingFile;
use crate::inspect::Input;
use crate::tree::{ElementId, Event, On, Tree, emit};
use rouge_render::Point;
use std::mem::{replace, take};

const MULTI_CLICK_SECONDS: f64 = 0.4;
const MULTI_CLICK_SLOP: f32 = 4.0;

pub(super) enum Finish {
    Release,
    Cancel,
}

impl Ui {
    pub(super) fn refresh_pointer(&mut self) {
        self.flush();
        let pointer = self.pointer;
        self.invoke_tree(|tree| tree.set_pointer(pointer));
    }

    pub fn pointer_moved(&mut self, position: Point) {
        let _turn = self.turn();
        self.move_to(position, false);
    }

    fn move_to(&mut self, position: Point, pan: bool) {
        let movement = self.gesture.movement(&self.tree, position, pan);
        if let Movement::StartPan(start) = movement {
            self.finish(Finish::Cancel);
            self.gesture = Gesture::Panning(start, ScrollDrag::default());
        }
        let mut gesture = take(&mut self.gesture);
        if pan && let Gesture::Panning(last, scroll) = &mut gesture {
            self.scroll_by(position - replace(last, position), Some(scroll));
            self.gesture = gesture;
            return;
        }
        self.pointer = Some(position);
        self.outside = false;
        self.refresh_pointer();
        let button = gesture.button();
        let held = button.unwrap_or(PointerButton::Primary);
        self.pointer_event(On::PointerMove, position, held);
        if button == Some(PointerButton::Primary) {
            self.with_text(|tree, text| tree.move_selection(position, DRAG_SLOP, text));
        }
        if let Gesture::Pending(drag) | Gesture::Dragging(drag) = &mut gesture {
            drag.samples.push(self.time(), position);
        }
        if matches!(movement, Movement::StartDrag)
            && let Gesture::Pending(drag) = gesture
        {
            if drag.ready.is_some() {
                self.mutate(Tree::release);
            }
            let path = self.tree.hover_path().to_vec();
            self.mutate(|tree| tree.capture(&path, drag.element));
            self.drag_event(&drag, DragPhase::Start, drag.start);
            gesture = Gesture::Dragging(drag);
        }
        if let Gesture::Dragging(drag) = &mut gesture {
            self.drag_event(drag, DragPhase::Move, position);
            drag.last = position;
        }
        self.gesture = gesture;
    }

    pub fn pointer_left(&mut self) {
        let _turn = self.turn();
        self.outside = true;
        if self.gesture.button().is_none() {
            self.pointer = None;
            self.refresh_pointer();
        }
    }

    pub fn pointer_down(&mut self, button: PointerButton) {
        self.press(button, false);
    }

    fn press(&mut self, button: PointerButton, touch: bool) {
        let _turn = self.turn();
        let Some(position) = self.pointer else { return };
        let primary = button == PointerButton::Primary;
        let now = self.time();
        self.flush();
        if primary {
            self.finish(Finish::Cancel);
            let repeat = self.clicks.filter(|(at, last, _)| {
                let travel = position - *last;
                now - at <= MULTI_CLICK_SECONDS && travel.x.hypot(travel.y) <= MULTI_CLICK_SLOP
            });
            self.clicks = Some((now, position, repeat.map_or(1, |(_, _, count)| count + 1)));
        }
        let clicks = self.clicks.map_or(1, |(_, _, count)| count);
        self.lift(Input::Down(button, clicks, touch));
        if primary {
            self.mutate(|tree| {
                tree.press();
                tree.focus_pointer();
            });
        }
        let path = self.tree.hover_path().to_vec();
        self.dispatch(&path, On::PointerDown, position, button);
        if primary {
            let shift = self.modifiers.get_untracked().shift;
            self.with_text(|tree, text| {
                tree.press_selection(&path, position, clicks, shift);
                tree.press_edit(&path, position, clicks, shift, text);
            });
            self.gesture = Gesture::press(&self.tree, &path, position, touch);
        } else if matches!(self.gesture, Gesture::Idle) {
            self.gesture = Gesture::Pressed(button);
        }
    }

    pub fn pointer_up(&mut self, button: PointerButton) {
        let _turn = self.turn();
        if self.gesture.button() == Some(button) {
            self.finish(Finish::Release);
        } else if let Some(position) = self.pointer {
            self.pointer_event(On::PointerUp, position, button);
        }
        if self.outside {
            self.pointer_left();
        }
    }

    pub fn pointer_cancel(&mut self) {
        let _turn = self.turn();
        self.finish(Finish::Cancel);
        self.pointer_left();
    }

    pub(super) fn finish(&mut self, finish: Finish) {
        let gesture = take(&mut self.gesture);
        let Some(button) = gesture.button() else {
            if let Gesture::Panning(_, scroll) = gesture {
                self.release_scroll(scroll);
            }
            return;
        };
        let up = matches!(finish, Finish::Release);
        let release = self.pointer.filter(|_| up);
        self.lift(if up { Input::Up } else { Input::Cancel });
        let click = match gesture {
            Gesture::Dragging(drag) => {
                let phase = if up && !self.outside {
                    DragPhase::End
                } else {
                    DragPhase::Cancel
                };
                self.drag_event(&drag, phase, self.pointer.unwrap_or(drag.last));
                false
            }
            Gesture::Pending(drag) => !drag.armed(),
            _ => true,
        };
        if let Some(position) = release {
            self.flush();
            self.pointer_event(On::PointerUp, position, button);
        }
        let primary = button == PointerButton::Primary;
        let selected = self.mutate(|tree| {
            tree.release_capture();
            primary && tree.release_selection()
        });
        if release.is_some() {
            if selected {
                self.clicks = None;
            }
            self.refresh_pointer();
        }
        if primary {
            let path = self.mutate(Tree::release);
            if let Some(position) = release.filter(|_| click && !selected) {
                self.dispatch(&path, On::Click, position, button);
            }
        }
    }

    pub fn touch(&mut self, phase: TouchPhase, position: Point) {
        let _turn = self.turn();
        match phase {
            TouchPhase::Start => {
                if !matches!(self.gesture, Gesture::Idle) {
                    self.pointer_cancel();
                }
                self.pointer_moved(position);
                self.press(PointerButton::Primary, true);
            }
            _ if !self.gesture.touch() => {}
            TouchPhase::Move => self.move_to(position, true),
            TouchPhase::End => {
                if !matches!(self.gesture, Gesture::Panning(..)) && self.pointer != Some(position) {
                    self.pointer_moved(position);
                }
                self.finish(Finish::Release);
                self.pointer_left();
            }
            TouchPhase::Cancel => self.pointer_cancel(),
        }
    }

    pub fn file_drop(&mut self, phase: FileDropPhase, files: Vec<IncomingFile>) -> bool {
        let _turn = self.turn();
        let event = FileDropEvent::new(phase, self.pointer, files);
        self.bubble(On::FileDrop, Event::FileDrop(&event));
        event.stopped.get()
    }

    pub fn pinch(&mut self, scale: f32) -> bool {
        let _turn = self.turn();
        let Some(position) = self.pointer.filter(|_| scale.is_finite() && scale > 0.0) else {
            return false;
        };
        let event = PinchEvent::new(position, scale);
        self.bubble(On::Pinch, Event::Pinch(&event));
        self.refresh_pointer();
        event.stopped.get()
    }

    pub fn scroll(&mut self, delta: Point) -> bool {
        let _turn = self.turn();
        self.scroll_by(delta, None)
    }

    pub fn scroll_drag(&mut self, delta: Point) {
        let _turn = self.turn();
        let mut scroll = take(&mut self.trackpad);
        self.scroll_by(delta, Some(&mut scroll));
        self.trackpad = scroll;
    }

    fn scroll_by(&mut self, delta: Point, drag: Option<&mut ScrollDrag>) -> bool {
        let Some(position) = self.pointer else {
            return false;
        };
        self.lift(Input::Scroll(delta));
        let event = ScrollEvent::new(position, delta);
        self.bubble(On::Scroll, Event::Scroll(&event));
        let by = Point::ZERO - delta;
        let handled = event.stopped.get()
            || self
                .mutate(|tree| match drag {
                    Some(drag) => drag.push(tree, by).map(|id| tree.scroll_drag(id, by)),
                    None => tree
                        .scroll_target(by, false)
                        .map(|id| tree.scroll_by(id, by)),
                })
                .is_some();
        self.refresh_pointer();
        handled
    }

    pub fn scroll_release(&mut self) {
        let _turn = self.turn();
        let scroll = take(&mut self.trackpad);
        self.release_scroll(scroll);
    }

    fn release_scroll(&mut self, scroll: ScrollDrag) {
        if let Some((layer, velocity)) = scroll.release(self.time()) {
            self.catch_up();
            self.mutate(|tree| tree.scroll_release(layer, velocity));
        }
    }

    fn drag_event(&mut self, drag: &Drag, phase: DragPhase, position: Point) {
        self.flush();
        let event = DragEvent {
            phase,
            position,
            start: drag.start,
            local_start: drag.local_start,
            size: self.tree.size_of(drag.element),
            delta: if phase == DragPhase::Move {
                position - drag.last
            } else {
                Point::ZERO
            },
            translation: position - drag.start,
            velocity: drag.samples.velocity(self.time()),
        };
        let listeners = self.tree.listeners(&[drag.element], On::Drag);
        self.emit(&listeners, Event::Drag(&event));
    }

    fn pointer_event(&mut self, on: On, position: Point, button: PointerButton) {
        let path = self.tree.pointer_path().to_vec();
        self.dispatch(&path, on, position, button);
    }

    pub(super) fn dispatch(
        &mut self,
        path: &[ElementId],
        on: On,
        position: Point,
        button: PointerButton,
    ) {
        self.flush();
        if on == On::Click {
            self.scope.run(|| self.tree.text_click(path, position));
            self.flush();
        }
        let listeners = self.tree.listeners(path, on);
        let mut event = PointerEvent::new(position, button);
        event.modifiers = self.modifiers.get_untracked();
        event.click_count = self.clicks.map_or(1, |(_, _, count)| count);
        let mut target = None;
        self.scope.run(|| {
            emit(&listeners, Event::Pointer(&event), |element| {
                if !event.captured.get() {
                    target = Some(element);
                }
                event.local.set(self.tree.to_local(element, position));
                event.size.set(self.tree.size_of(element));
            });
        });
        if on == On::PointerDown
            && event.captured.get()
            && let Some(element) = target
        {
            self.mutate(|tree| tree.capture(path, element));
        }
        self.flush();
    }
}
