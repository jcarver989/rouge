use crate::components::{ListRow, list_row, muted_text};
use crate::icon::{Icon, IconName};
use crate::menu::lazy_context_menu;
use crate::picker::{PickerItem, enabled_ids, item_row, keyed_rows};
use crate::tokens::{COLUMN_WIDTH, Pace, Space};
use crate::typography::UiStyles;
use crate::util::{Slotted, TestId};
use rouge_core::access::Role as AccessRole;
use rouge_core::{
    Apply, BuildCx, DelegateStyle, FocusHandle, FocusPolicy, Ink, IntoProp, Key, KeyEvent,
    MenuItem, Pose, Prop, StyleDelta, Styled, View, anchor, component, div, dynamic, each,
    focus_handle, motion, pct, px, scroll, show, text, view,
};
use rouge_reactive::{Callback, effect, memo, selector, signal, spawn, untrack};
use rouge_theme::SelectionState;
use std::rc::Rc;

type Source = Rc<dyn Fn(Option<&str>) -> Vec<PickerItem>>;
type Menu = Rc<dyn Fn(&str) -> Vec<MenuItem>>;
type Level = (usize, Option<String>, String);

pub struct ColumnBrowser {
    path: Prop<Vec<String>>,
    open: Prop<Vec<String>>,
    items: Source,
    on_select: Callback<(Vec<String>,)>,
    on_open: Callback<(Vec<String>,)>,
    menu: Option<Menu>,
    autofocus: bool,
    vim_keys: bool,
    focus: Option<FocusHandle>,
    max_columns: Prop<usize>,
    column_width: f32,
    fill: bool,
    empty: String,
    style: StyleDelta,
}

#[component]
pub fn column_browser<T>(
    path: impl IntoProp<Vec<String>, T>,
    items: impl Fn(Option<&str>) -> Vec<PickerItem> + 'static,
) -> ColumnBrowser {
    ColumnBrowser {
        path: path.into_prop(),
        open: Prop::Static(Vec::new()),
        items: Rc::new(items),
        on_select: Callback::default(),
        on_open: Callback::default(),
        menu: None,
        autofocus: false,
        vim_keys: false,
        focus: None,
        max_columns: Prop::Static(MAX_COLUMNS),
        column_width: COLUMN_WIDTH,
        fill: false,
        empty: "Nothing here yet".to_owned(),
        style: StyleDelta::default(),
    }
}

impl ColumnBrowser {
    pub fn open<T>(mut self, open: impl IntoProp<Vec<String>, T>) -> Self {
        self.open = open.into_prop();
        self
    }

    pub fn on_select(mut self, on_select: impl Into<Callback<(Vec<String>,)>>) -> Self {
        self.on_select = on_select.into();
        self
    }

    pub fn on_open(mut self, on_open: impl Into<Callback<(Vec<String>,)>>) -> Self {
        self.on_open = on_open.into();
        self
    }

    pub fn menu(mut self, menu: impl Fn(&str) -> Vec<MenuItem> + 'static) -> Self {
        self.menu = Some(Rc::new(menu));
        self
    }

    pub fn vim_keys(mut self) -> Self {
        self.vim_keys = true;
        self
    }

    pub fn focus(mut self, focus: FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }

    pub fn autofocus(mut self) -> Self {
        self.autofocus = true;
        self
    }

    pub fn max_columns<T>(mut self, max_columns: impl IntoProp<usize, T>) -> Self {
        self.max_columns = max_columns.into_prop();
        self
    }

    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    pub fn column_width(mut self, width: f32) -> Self {
        self.column_width = width;
        self
    }

    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }
}

impl DelegateStyle for ColumnBrowser {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

fn levels(items: &Source, path: &[String]) -> Vec<Level> {
    let mut out = vec![(0, None, String::new())];
    for (depth, id) in path.iter().enumerate() {
        let Some(b) = items(out[depth].1.as_deref())
            .into_iter()
            .find(|item| item.id() == id && item.is_branch())
        else {
            break;
        };
        out.push((depth + 1, Some(id.clone()), b.label().to_owned()));
    }
    out
}

fn step(
    items: &Source,
    levels: &[Level],
    path: &[String],
    key: &Key,
    event: &KeyEvent,
) -> Option<Vec<String>> {
    let depth = path.len().saturating_sub(1).min(levels.len() - 1);
    let within = |d: usize| enabled_ids(items(levels[d].1.as_deref()));
    let move_to = match key {
        Key::ArrowLeft => path.len().checked_sub(1).map(|k| (k, None)),
        Key::ArrowRight => levels
            .get(path.len())
            .and_then(|l| within(l.0).into_iter().next())
            .map(|id| (path.len(), Some(id))),
        Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End => {
            let options = within(depth);
            let at = path
                .get(depth)
                .and_then(|id| options.iter().position(|o| o == id));
            options.len().checked_sub(1).map(|last| {
                let to = match (key, at) {
                    (Key::Home, _) | (Key::ArrowDown, None) => 0,
                    (Key::End, _) | (Key::ArrowUp, None) => last,
                    (Key::ArrowDown, Some(at)) => (at + 1).min(last),
                    (_, at) => at.unwrap_or_default().saturating_sub(1),
                };
                (depth, options.into_iter().nth(to))
            })
        }
        _ => return None,
    };
    event.stop_propagation();
    let (keep, picked) = move_to?;
    let mut next = path[..keep.min(path.len())].to_vec();
    next.extend(picked);
    (next != path).then_some(next)
}

impl View for ColumnBrowser {
    fn build(self, cx: &mut BuildCx<'_>) {
        let ColumnBrowser {
            path,
            open,
            items,
            on_select,
            on_open,
            menu,
            autofocus,
            vim_keys,
            focus,
            max_columns,
            column_width,
            fill,
            empty,
            style,
        } = self;
        let path = memo(move || path.get());
        let open = memo(move || open.get());
        let levels = memo({
            let items = items.clone();
            move || path.with(|p| levels(&items, p))
        });
        let limit = memo(move || max_columns.get().max(1));
        let compact = memo(move || limit.get() == 1);
        let filled = memo(move || fill || compact.get());
        let first_shown = memo(move || levels.with(Vec::len).saturating_sub(limit.get()));
        let visible = memo(move || levels.with(Vec::len).min(limit.get()));
        let (focus, size, id, empty) = (
            focus.unwrap_or_else(focus_handle),
            anchor(),
            style.test_id.clone(),
            Rc::<str>::from(empty),
        );
        let width = memo(move || {
            if filled.get() {
                size.size().width / visible.get() as f32
            } else {
                column_width
            }
        });
        let (shift, shown) = (motion(0.0), signal(levels.get_untracked()));
        effect(move || {
            let next = levels.get();
            let to = -(next.len().saturating_sub(limit.get()) as f32) * width.get();
            untrack(|| {
                if shown.with(|s| *s == next) {
                    shift.set(to);
                } else if next.len() < shown.with(Vec::len) && shift.get() != to {
                    spawn(async move {
                        if shift.animate_to(to, Pace::Slide).await {
                            shown.set(levels.get_untracked());
                        }
                    });
                } else {
                    shown.set(next);
                    shift.animate_to(to, Pace::Slide);
                }
            });
        });
        let go = move |depth: usize, picked: Option<String>| {
            let mut next = path.with_untracked(|p| p[..depth.min(p.len())].to_vec());
            next.extend(picked);
            focus.focus();
            on_select.call(next.clone());
            next
        };
        let span = move || {
            if filled.get() {
                pct(100.0)
            } else {
                px(visible.get() as f32 * column_width)
            }
        };
        let keys_items = items.clone();
        let columns = view! {
            <each items={move || shown.get()} key={|l: &Level| (l.0, l.1.clone())} let:level enter=(POURED, Pace::Enter)>
                {
                    let (depth, parent) = level.with_untracked(|l| (l.0, l.1.clone()));
                    let (items, empty, menu, back_id) =
                        (items.clone(), empty.clone(), menu.clone(), id.part(format_args!("back-{depth}")));
                    let back = show(move || depth > 0 && depth == first_shown.get(), move || {
                        let title = move || level.with(|l| l.2.clone());
                        let row = list_row()
                            .role(AccessRole::Button)
                            .focus_policy(FocusPolicy::None)
                            .access_label(move || format!("Back from {}", title()))
                            .on_click(move || {
                                go(levels.with_untracked(Vec::len) - 2, None);
                            })
                            .leading(Icon::new(IconName::ChevronLeft, Ink::Muted))
                            .when_some(back_id.clone(), ListRow::test_id)
                            .child(view! { <text body_strong no_wrap>{title}</text> });
                        view! { <div px=Space::X2 pt=Space::X2>{row}</div> }
                    });
                    let inside = memo(move || items(parent.as_deref()));
                    let picked = selector(move || path.with(|p| p.get(depth).cloned()));
                    let leads_to_open = selector(move || {
                        open.with(|o| path.with(|p| o.get(depth).filter(|_| o.get(..depth) == p.get(..depth)).cloned()))
                    });
                    let last = memo(move || path.with(Vec::len) == depth + 1);
                    let rows = keyed_rows(inside, move |entry| {
                        let id = entry.with_untracked(|(item, _)| item.id().to_owned());
                        let on = picked.is(Some(id.clone()));
                        let leads = leads_to_open.is(Some(id.clone()));
                        let picked_id = id.clone();
                        let choose = Callback::from(move || on_open.call(go(depth, Some(picked_id.clone()))));
                        let row = dynamic(move || entry.with(|(item, columns)| {
                            let disabled = item.is_disabled();
                            let state = move || match (disabled, on.get()) {
                                (true, _) => SelectionState::Disabled,
                                (false, false) if leads.get() => SelectionState::Ancestor,
                                (false, false) => SelectionState::None,
                                (false, true) if !last.get() => SelectionState::Ancestor,
                                (false, true) if focus.is_focused() => SelectionState::Focused,
                                (false, true) => SelectionState::Selected,
                            };
                            item_row(item, columns, state, None, choose)
                                .role(AccessRole::TreeItem)
                                .focus_policy(FocusPolicy::None)
                        }));
                        match menu.clone() {
                            Some(menu) => lazy_context_menu(row, move || menu(&id)).w_full().into_any(),
                            None => row.into_any(),
                        }
                    });
                    let rows = view! {
                        <div flex col p=Space::X2>
                            <show when={move || inside.with(Vec::is_empty)}>
                                <div p=Space::X2><muted_text>{empty.to_string()}</muted_text></div>
                            </show>
                            {rows}
                        </div>
                    };
                    view! {
                        <div test_id?=id.part(format_args!("column-{depth}")) flex col flex_none h_full w=width
                             border_r=1.0 border_color=Ink::BorderSubtle role=AccessRole::Group>
                            {back}
                            <scroll flex_1 min_h=0.0>{rows}</scroll>
                        </div>
                    }
                }
            </each>
        };
        let root = view! {
            <div relative flex flex_none min_h=0.0 overflow_hidden w=span anchor=size role=AccessRole::Tree
                 access_label="Columns" tab_index=0 track_focus=focus when:autofocus=autofocus>
                <div flex h_full w=0.0 translate_x=shift>{columns}</div>
            </div>
        }
        .on_key_down(move |event| {
            let key = vim_keys
                .then(|| vim(event))
                .flatten()
                .unwrap_or_else(|| event.key.clone());
            if key == Key::Enter {
                let open = path.with_untracked(Clone::clone);
                if !open.is_empty() {
                    event.stop_propagation();
                    on_open.call(open);
                }
                return;
            }
            let next = levels
                .with_untracked(|l| path.with_untracked(|p| step(&keys_items, l, p, &key, event)));
            if let Some(next) = next {
                on_select.call(next);
            }
        });
        style.apply(root).build(cx);
    }
}

fn vim(event: &KeyEvent) -> Option<Key> {
    let held = event.modifiers;
    if held.ctrl || held.alt || held.meta || held.command {
        return None;
    }
    let Key::Character(typed) = &event.key else {
        return None;
    };
    Some(match typed.as_str() {
        "h" => Key::ArrowLeft,
        "j" => Key::ArrowDown,
        "k" => Key::ArrowUp,
        "l" => Key::ArrowRight,
        "g" if held.shift => Key::End,
        "g" => Key::Home,
        "G" => Key::End,
        "o" => Key::Enter,
        _ => return None,
    })
}

const MAX_COLUMNS: usize = 3;
const POURED: Pose = Pose::new().opacity(0.0).translate_x(-12.0);
