use crate::completion::{Token, Trigger};
use crate::components::{ControlSize, activate, icon_button};
use crate::icon::{Icon, IconName};
use crate::material::{Material, MaterialExt};
use crate::picker::{SearchPicker, SearchPickerEvent, SearchPickerHandle, search_picker};
use crate::popover::{Hint, POPPED};
use crate::tokens::{CONTROL_HEIGHT_LARGE, ICON_SIZE, Pace, ROW_HEIGHT, Radius, Space};
use crate::typography::UiStyles;
use crate::util::{TestId, by_touch, chrome, entry, focus_ring, is_touch, pressable};
use rouge_core::access;
use rouge_core::{
    AnyView, Apply, BuildCx, Color, Cursor, DelegateStyle, Div, Editable, Fill, FocusPolicy,
    IntoProp, Key, Modifiers, Prop, Role, StyleDelta, Styled, View, component, div, focus_handle,
    pct, show, text, view,
};
use rouge_reactive::{Callback, Memo, Signal, batch, effect, memo, signal};
use std::ops::Range;
use std::rc::Rc;

pub struct Composer {
    draft: Signal<String>,
    placeholder: Option<String>,
    busy: Prop<bool>,
    attached: Prop<bool>,
    material: Material,
    toolbar: bool,
    chips: Option<AnyView>,
    leading: Vec<AnyView>,
    trailing: Vec<AnyView>,
    accessory: Option<AnyView>,
    triggers: Vec<Trigger>,
    read_only: Option<String>,
    on_send: Callback<(String,)>,
    on_stop: Callback,
    on_escape: Callback,
    test_id: Option<String>,
    style: StyleDelta,
}

#[component]
pub fn composer(draft: Signal<String>) -> Composer {
    Composer {
        draft,
        placeholder: None,
        busy: Prop::Static(false),
        attached: Prop::Static(false),
        material: Material::Glass,
        toolbar: false,
        chips: None,
        leading: Vec::new(),
        trailing: Vec::new(),
        accessory: None,
        triggers: Vec::new(),
        read_only: None,
        on_send: Callback::default(),
        on_stop: Callback::default(),
        on_escape: Callback::default(),
        test_id: None,
        style: StyleDelta::default(),
    }
}

impl Composer {
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn busy<T>(mut self, busy: impl IntoProp<bool, T>) -> Self {
        self.busy = busy.into_prop();
        self
    }

    pub fn attached<T>(mut self, attached: impl IntoProp<bool, T>) -> Self {
        self.attached = attached.into_prop();
        self
    }

    pub fn material(mut self, material: Material) -> Self {
        self.material = material;
        self
    }

    pub fn toolbar(mut self) -> Self {
        self.toolbar = true;
        self
    }

    pub fn chips(mut self, chips: impl View) -> Self {
        self.chips = Some(chips.into_any());
        self
    }

    pub fn leading(mut self, action: impl View) -> Self {
        self.leading.push(action.into_any());
        self
    }

    pub fn trailing(mut self, action: impl View) -> Self {
        self.trailing.push(action.into_any());
        self
    }

    pub fn accessory(mut self, accessory: impl View) -> Self {
        self.accessory = Some(accessory.into_any());
        self
    }

    pub fn completions(mut self, triggers: impl IntoIterator<Item = Trigger>) -> Self {
        self.triggers = triggers.into_iter().collect();
        self
    }

    pub fn read_only(mut self, reason: impl Into<String>) -> Self {
        self.read_only = Some(reason.into());
        self
    }

    pub fn on_send(mut self, on_send: impl Into<Callback<(String,)>>) -> Self {
        self.on_send = on_send.into();
        self
    }

    pub fn on_stop(mut self, on_stop: impl Into<Callback>) -> Self {
        self.on_stop = on_stop.into();
        self
    }

    pub fn on_escape(mut self, on_escape: impl Into<Callback>) -> Self {
        self.on_escape = on_escape.into();
        self
    }
}

chrome!(Composer);

impl View for Composer {
    fn build(self, cx: &mut BuildCx<'_>) {
        let id = self.test_id;
        if let Some(reason) = self.read_only {
            let root = view! {
                <div flex px=Space::X3 py=Space::X2 opacity=READ_ONLY_OPACITY material=self.material
                     test_id?=id>
                    <text body muted>{reason}</text>
                </div>
            };
            self.style.apply(root).build(cx);
            return;
        }
        let (draft, on_send, on_stop, on_escape) =
            (self.draft, self.on_send, self.on_stop, self.on_escape);
        let (focus, selection, touch) = (focus_handle(), signal(0..0), is_touch());
        let busy = memo(move || self.busy.get());
        let attached = memo(move || self.attached.get());
        let empty = memo(move || draft.with(|draft| draft.trim().is_empty()) && !attached.get());
        let can_stop = on_stop.is_set();
        let send = move || {
            if busy.get_untracked() || empty.get_untracked() {
                return;
            }
            let said = draft.get_untracked().trim().to_owned();
            batch(|| {
                draft.set(String::new());
                selection.set(0..0);
            });
            on_send.call(said);
        };
        let menu = Menu::new(draft, selection, Rc::from(self.triggers));
        let field = entry(draft, focus, None, self.placeholder.as_deref())
            .multiline()
            .min_rows(1)
            .max_rows(MAX_ROWS)
            .submit_on_enter(!touch)
            .selection(selection)
            .on_submit(move |_| {
                if !menu.accept() {
                    send();
                }
            })
            .on_key_down(move |event| {
                let handled = match event.key {
                    Key::ArrowDown if event.modifiers == Modifiers::NONE => menu.step(1),
                    Key::ArrowUp if event.modifiers == Modifiers::NONE => menu.step(-1),
                    Key::Tab if event.modifiers == Modifiers::NONE => menu.accept(),
                    Key::Escape => {
                        menu.dismiss() || {
                            on_escape.call();
                            on_escape.is_set()
                        }
                    }
                    _ => false,
                };
                if handled {
                    event.stop_propagation();
                }
            })
            .when_some(self.placeholder, |field, hint| {
                field.placeholder(hint, Role::TextMuted)
            })
            .when_some(id.part("input"), Editable::test_id);
        let action = send_button(busy, empty, id.part("send"), move || {
            if !busy.get_untracked() {
                send();
            } else if can_stop {
                on_stop.call();
            }
        });
        let tools = self
            .toolbar
            .then(|| toolbar(draft, selection, id.part("tool")));
        let chips = self.chips.map(|chips| {
            view! { <div flex flex_wrap items_center gap=Space::X1 px=Space::X2 pt=Space::X2>{chips}</div> }
        });
        let bar = view! {
            <div flex items_center gap=Space::X1 px=Space::X2 pt=Space::X1 pb=Space::X2>
                {..self.leading}
                <div flex_1/>
                {..self.trailing}
                <div preserve_focus>{action}</div>
            </div>
        };
        let body = view! {
            <div relative flex col min_w=0.0 cursor=Cursor::Text
                 on_pointer_down={move |_| focus.focus()}>
                {chips}
                {tools}
                <div px=Space::X3 pt=Space::X2 min_w=0.0>{field}</div>
                {self.accessory}
                {bar}
            </div>
        };
        let body = match self.material {
            Material::Glass => body.focusable_glass(move || focus.is_focused()),
            material => body.material(material),
        };
        let root = view! {
            <div relative flex col test_id?=id.clone()>
                {menu.view(id.part("completions"))}
                {body}
            </div>
        };
        self.style.apply(root).build(cx);
    }
}

fn send_button(
    busy: Memo<bool>,
    empty: Memo<bool>,
    test_id: Option<String>,
    on_click: impl Fn() + 'static,
) -> impl View {
    let fill = move |rest: Role, filled: Role, working: Role| {
        move || match (busy.get(), empty.get()) {
            (true, _) => working,
            (false, true) => rest,
            (false, false) => filled,
        }
    };
    let ink = move || match (busy.get(), empty.get()) {
        (true, _) => Fill::Color(Color::TRANSPARENT),
        (false, true) => Fill::Role(Role::TextMuted),
        (false, false) => Fill::Role(Role::Canvas),
    };
    let (side, glyph) = (
        by_touch(CONTROL_HEIGHT_LARGE, ROW_HEIGHT),
        by_touch(Space::X3, Space::X2),
    );
    let stop_id = test_id.part("stop");
    let root = view! {
        <div relative flex flex_none items_center justify_center size=side rounded=Radius::Full
             border=1.0 border_color=Color::TRANSPARENT transition=Pace::Press
             bg={fill(Role::SurfaceHover, Role::Text, Role::SurfaceSelected)}
             role=access::Role::Button access_label="Send" test_id?=test_id>
            {Icon::new(IconName::ArrowUp, ink).size(by_touch(ICON_SIZE * 1.25, ICON_SIZE))}
            <show when={move || busy.get()}>
                <div absolute inset=0.0 flex items_center justify_center pass_through>
                    <div flex_none size=glyph bg=Role::Text test_id?={stop_id.clone()}/>
                </div>
            </show>
        </div>
    }
    .hover(move |style| {
        style.bg(fill(
            Role::SurfaceSelected,
            Role::TextSecondary,
            Role::SurfaceHover,
        ))
    });
    activate(
        pressable(focus_ring(root)),
        Callback::from(on_click),
        FocusPolicy::None,
    )
    .tooltip("Send")
}

#[derive(Clone, Copy)]
struct Menu {
    token: Memo<Option<Token>>,
    picker: SearchPickerHandle,
    empty: Memo<String>,
    dismissed: Signal<Option<usize>>,
}

impl Menu {
    fn new(
        draft: Signal<String>,
        selection: Signal<Range<usize>>,
        triggers: Rc<[Trigger]>,
    ) -> Self {
        let dismissed = signal(None::<usize>);
        let typed = {
            let triggers = triggers.clone();
            memo(move || {
                let cursor = selection.get().end;
                draft.with(|text| Token::at(text, cursor, &triggers))
            })
        };
        effect(move || {
            let start = typed.with(|token| token.as_ref().map(|token| token.range.start));
            if start != dismissed.get_untracked() {
                dismissed.set_if_changed(None);
            }
        });
        let token = memo(move || {
            typed
                .get()
                .filter(|token| dismissed.get() != Some(token.range.start))
        });
        let inserts = signal(Vec::<String>::new());
        let picker = SearchPickerHandle::new(Vec::new(), move |event| {
            let (SearchPickerEvent::Chose(index), Some(token)) = (event, token.get_untracked())
            else {
                return;
            };
            let inserted = inserts.with_untracked(|inserts| format!("{} ", inserts[index]));
            let caret = token.range.start + inserted.len();
            batch(|| {
                draft.update(|draft| draft.replace_range(token.range, &inserted));
                selection.set(caret..caret);
            });
        })
        .max_matches(MAX_MATCHES);
        let source = memo(move || token.with(|token| token.as_ref().map(|token| token.trigger)));
        let offered = triggers.clone();
        effect(move || {
            let Some(trigger) = source.get() else { return };
            let items = (offered[trigger].items)();
            inserts.set(items.iter().map(|item| item.id().to_owned()).collect());
            picker.set_items(items);
        });
        effect(move || {
            if let Some(token) = token.get() {
                let query = draft.with_untracked(|text| token.query(text).to_owned());
                picker.query().set(query);
            }
        });
        let empty = memo(move || {
            source
                .get()
                .map_or_else(String::new, |trigger| triggers[trigger].empty.clone())
        });
        Menu {
            token,
            picker,
            empty,
            dismissed,
        }
    }

    fn open(self) -> bool {
        self.token.with_untracked(Option::is_some) && self.picker.current().is_some()
    }

    fn step(self, by: isize) -> bool {
        let open = self.open();
        if open {
            self.picker.move_highlight(by);
        }
        open
    }

    fn accept(self) -> bool {
        let open = self.open();
        self.picker.choose();
        open
    }

    fn dismiss(self) -> bool {
        let Some(token) = self.token.get_untracked() else {
            return false;
        };
        self.dismissed.set(Some(token.range.start));
        true
    }

    fn view(self, test_id: Option<String>) -> impl View {
        let menu = move || {
            search_picker(self.picker)
                .passive()
                .empty(self.empty.get_untracked())
                .material(Material::Glass)
                .when_some(test_id.clone(), SearchPicker::test_id)
                .absolute()
                .bottom(pct(100.0))
                .left(0.0)
                .mb(Space::X2)
                .w(MENU_WIDTH)
                .rounded(Radius::Floating)
        };
        show(move || self.token.with(Option::is_some), menu)
            .enter(POPPED, Pace::Enter)
            .exit(POPPED, Pace::Exit)
    }
}

type Edit = fn(&str, Range<usize>) -> (String, Range<usize>);

const TOOLS: [(IconName, &str, Edit); 7] = [
    (IconName::Bold, "Bold", |text, range| {
        wrap(text, range, "**", "**")
    }),
    (IconName::Italic, "Italic", |text, range| {
        wrap(text, range, "_", "_")
    }),
    (IconName::Strikethrough, "Strikethrough", |text, range| {
        wrap(text, range, "~~", "~~")
    }),
    (IconName::Link, "Link", link),
    (IconName::List, "List", |text, range| {
        prefix_lines(text, range, "- ")
    }),
    (IconName::TextQuote, "Quote", |text, range| {
        prefix_lines(text, range, "> ")
    }),
    (IconName::Code, "Code", |text, range| {
        wrap(text, range, "`", "`")
    }),
];

fn toolbar(draft: Signal<String>, selection: Signal<Range<usize>>, id: Option<String>) -> Div {
    let tools = TOOLS
        .into_iter()
        .enumerate()
        .flat_map(|(index, (icon, label, change))| {
            let button = icon_button(icon, label.to_owned())
                .control_size(ControlSize::Small)
                .focus_policy(FocusPolicy::None)
                .on_click(move || {
                    let (text, range) = draft.with_untracked(|text| {
                        change(text, clamp(text, selection.get_untracked()))
                    });
                    batch(|| {
                        draft.set(text);
                        selection.set(range);
                    });
                })
                .when_some(id.part(label.to_lowercase()), |button, id| {
                    button.test_id(id)
                });
            let rule = (index == INLINE_TOOLS).then(|| {
                view! { <div flex_none w=1.0 h=16.0 mx=Space::X1 bg=Role::BorderSubtle/> }
                    .into_any()
            });
            rule.into_iter().chain([button.into_any()])
        });
    view! {
        <div flex items_center gap=2.0 px=Space::X2 pt=Space::X1 preserve_focus>
            {..tools}
        </div>
    }
}

fn clamp(text: &str, range: Range<usize>) -> Range<usize> {
    let bound = |at: usize| text.floor_char_boundary(at.min(text.len()));
    let (start, end) = (
        bound(range.start.min(range.end)),
        bound(range.start.max(range.end)),
    );
    start..end
}

fn wrap(text: &str, range: Range<usize>, open: &str, close: &str) -> (String, Range<usize>) {
    let mut marked = String::with_capacity(text.len() + open.len() + close.len());
    marked.push_str(&text[..range.start]);
    marked.push_str(open);
    marked.push_str(&text[range.clone()]);
    marked.push_str(close);
    marked.push_str(&text[range.end..]);
    (marked, range.start + open.len()..range.end + open.len())
}

fn link(text: &str, range: Range<usize>) -> (String, Range<usize>) {
    let (marked, label) = wrap(text, range, "[", "]()");
    let caret = label.end + 2;
    (marked, caret..caret)
}

fn prefix_lines(text: &str, range: Range<usize>, prefix: &str) -> (String, Range<usize>) {
    let first = text[..range.start]
        .rfind('\n')
        .map_or(0, |newline| newline + 1);
    let mut marked = String::with_capacity(text.len() + prefix.len());
    marked.push_str(&text[..first]);
    let mut added = 0;
    for (index, line) in text[first..range.end].split('\n').enumerate() {
        if index > 0 {
            marked.push('\n');
        }
        marked.push_str(prefix);
        marked.push_str(line);
        added += prefix.len();
    }
    marked.push_str(&text[range.end..]);
    (marked, range.start + prefix.len()..range.end + added)
}

const MAX_ROWS: usize = 6;
const MAX_MATCHES: usize = 50;
const INLINE_TOOLS: usize = 3;
const MENU_WIDTH: f32 = 300.0;
const READ_ONLY_OPACITY: f32 = 0.6;
