use crate::completion::{CompletionKind, Trigger};
use crate::components::{ControlSize, IconButton, activate, icon_button, variant_fill};
use crate::effects::{Aurora, afloat};
use crate::fonts::FontRole;
use crate::icon::{Icon, IconName};
use crate::material::{Material, MaterialExt};
use crate::picker::{SearchPicker, SearchPickerEvent, SearchPickerHandle, search_picker};
use crate::popover::{Hint, POPPED};
use crate::progress::separator;
#[cfg(feature = "syntax")]
use crate::tokens::CONTROL_HEIGHT_LARGE;
use crate::tokens::{
    COMPLETION_WIDTH, COMPOSER_MIN_HEIGHT, HAIRLINE, Hold, ICON_SIZE, MotionScale, Pace,
    ROW_HEIGHT, Radius, Space, TINT_ALPHA,
};
use crate::transient::{Transient, transient};
use crate::typography::{READING, UiStyles, apply_preset, markdown_heading};
use crate::util::{TestId, by_touch, entry, is_touch};
#[cfg(feature = "syntax")]
use crate::{PickerItem, popover, syntax_spans, syntax_theme};
use rouge_core::access::Role as AccessRole;
use rouge_core::editor::{
    ATOM_CHAR, ATOM_STR, Atom, AtomSpec, Attrs, BlockId, Document, EditError, Editor, Fragment,
    HistoryMode, KindId, Mark, MarkId, MarkSpec, ReplicaId, Selection, Transaction, ViewId,
};
use rouge_core::{
    AnyView, Apply, BackgroundShape, BuildCx, ClipboardMedia, Cursor, DelegateStyle, Div, Ease,
    Editable, EditableDocument, Fill, FocusHandle, FocusPolicy, Ink, InlineImage, IntoProp, Key,
    KeyEvent, Keyframes, Modifiers, Motion, Pose, Prop, Role, SpanStyle, StyleDelta, Styled, Theme,
    Tween, Underline, View, component, div, dynamic, editable, editable_document, focus_handle,
    motion, pct, scroll, show, switch, text, view,
};
#[cfg(feature = "syntax")]
use rouge_core::{Placement, px};
use rouge_markdown::RichText;
use rouge_reactive::{Callback, Memo, Signal, Stored, batch, effect, memo, signal, spawn, stored};
#[cfg(feature = "syntax")]
use rouge_syntax::{languages, resolve_language};
use rouge_theme::{ButtonVariant, ControlState, InteractionState};
#[cfg(feature = "syntax")]
use std::iter::once;
use std::ops::Range;

type InlineImageResolver = Box<dyn Fn(&str) -> Option<InlineImage>>;

#[derive(Clone, Copy)]
pub struct ComposerDraft {
    editor: Signal<Editor>,
    view: ViewId,
    rich: Stored<RichText>,
    inline_image: Option<Stored<InlineImageResolver>>,
}

impl ComposerDraft {
    pub fn new(rich: RichText) -> Self {
        let doc = Document::empty(ReplicaId::new(1), rich.schema().clone());
        Self::with_document(rich, doc).expect("an empty draft takes a caret at its start")
    }

    pub fn from_markdown(rich: RichText, markdown: &str) -> Result<Self, EditError> {
        let doc = rich.document(ReplicaId::new(1), markdown)?;
        Self::with_document(rich, doc)
    }

    fn with_document(rich: RichText, doc: Document) -> Result<Self, EditError> {
        let end = doc.text().len_bytes();
        let mut model = Editor::new(doc).with_filter(rich.rules());
        let view = model.attach(Selection::caret(end))?;
        Ok(Self {
            editor: signal(model),
            view,
            rich: stored(rich),
            inline_image: None,
        })
    }

    #[must_use]
    pub fn inline_image(mut self, image: impl Fn(&str) -> Option<InlineImage> + 'static) -> Self {
        self.inline_image = Some(stored(Box::new(image)));
        self
    }

    pub fn insert(self, text: &str) {
        let atom = self.rich.with(|rich| rich.shortcode_atom(text));
        self.edit(|tx| {
            let range = tx.selection()?.primary().range();
            let plain = if atom.is_some() { "" } else { text };
            replace(tx, range, atom, plain)
        });
    }

    pub fn field(self, placeholder: impl Into<String>, focus: FocusHandle) -> EditableDocument {
        let hinted = memo(move || {
            self.editor
                .with(|model| model.document().block_count() == 1)
        });
        let hint = Prop::Static(placeholder.into());
        draft_field(self, Some(hint), hinted, Some(focus))
            .track_focus(focus)
            .on_key_down(move |event| {
                let handled = match event.key {
                    Key::Backspace | Key::Delete if event.modifiers == Modifiers::NONE => {
                        self.delete_final_block()
                    }
                    _ => match self.rich.with(|rich| Tool::shortcut(rich, event)) {
                        Some(Tool::Link(_)) | None => false,
                        Some(tool) => {
                            self.apply(tool);
                            true
                        }
                    },
                };
                if handled {
                    event.stop_propagation();
                }
            })
    }

    pub fn editor(&self) -> Signal<Editor> {
        self.editor
    }

    pub fn view(&self) -> ViewId {
        self.view
    }

    pub fn rich(&self) -> RichText {
        self.rich.get()
    }

    pub fn markdown(&self) -> String {
        let doc = self.editor.with(|model| model.document().clone());
        self.rich.with(|rich| rich.markdown(&doc))
    }

    pub fn is_empty(&self) -> bool {
        self.editor.with(|model| blank(model.document()))
    }

    pub fn set_markdown(&self, markdown: &str) -> Result<(), EditError> {
        let fragment = self.rich.with(|rich| rich.fragment(markdown));
        self.reset(&fragment)
    }

    pub fn set_document(&self, document: &Document) -> Result<(), EditError> {
        let fragment = document.slice(0..document.text().len_bytes())?;
        self.reset(&fragment)
    }

    pub fn clear(&self) {
        let _ = self.reset(&Fragment::default());
    }

    fn reset(self, fragment: &Fragment) -> Result<(), EditError> {
        let paragraph = self.rich.with(|rich| rich.paragraph);
        let head = fragment.nodes().first();
        let (kind, attrs, depth) = head.map_or((paragraph, Attrs::new(), 0), |node| {
            (node.kind(), node.attrs().clone(), node.depth())
        });
        let reset = |model: &mut Editor| {
            let result = model.edit(self.view, |tx| {
                tx.history(HistoryMode::Skip);
                tx.replace(0..tx.doc().text().len_bytes(), "")?;
                let first = tx
                    .doc()
                    .block_at(0)
                    .ok_or(EditError::InvalidStructure)?
                    .id();
                tx.retype(first, kind, attrs)?;
                tx.set_depth(first, depth)?;
                let end = tx.paste(0..0, fragment)?;
                tx.select(Selection::caret(end));
                Ok(())
            });
            model.clear_history();
            result.map(|_| ())
        };
        self.editor
            .try_update(reset)
            .unwrap_or(Err(EditError::UnknownView))
    }

    fn edit(self, f: impl FnOnce(&mut Transaction) -> Result<(), EditError>) {
        self.editor.update(|model| {
            let _ = model.edit(self.view, f);
        });
    }

    fn open_fence(self) -> bool {
        let at = self.editor.with_untracked(|model| {
            let caret = model.selection(self.view).ok()?.primary();
            let block = model.document().block_containing(caret.head).ok()?;
            if !caret.is_caret() || caret.head != block.range().end {
                return None;
            }
            self.rich.with(|rich| rich.fence_opener(&block))?;
            Some(caret.head)
        });
        let Some(at) = at else { return false };
        self.edit(|tx| {
            tx.replace(at..at, "\n")?;
            tx.select(Selection::caret(at + 1));
            Ok(())
        });
        true
    }

    fn delete_final_block(self) -> bool {
        let paragraph = self.rich.with(|rich| rich.paragraph);
        let target = self.editor.with_untracked(|model| {
            let selection = model.selection(self.view).ok()?;
            let [selected] = selection.ranges() else {
                return None;
            };
            let range = selected.range();
            let doc = model.document();
            if range.end != doc.text().len_bytes() {
                return None;
            }
            let block = doc.block_containing(range.start).ok()?;
            (block.kind() != paragraph && range.start == block.range().start)
                .then_some((block.id(), range))
        });
        let Some((id, range)) = target else {
            return false;
        };
        self.edit(|tx| {
            tx.select(Selection::caret(range.start));
            tx.replace(range, "")?;
            tx.retype(id, paragraph, Attrs::new())?;
            tx.set_depth(id, 0)
        });
        true
    }

    fn apply(self, tool: Tool) {
        self.edit(|tx| match tool {
            Tool::Mark(mark) | Tool::Link(mark) => tx.toggle_mark(Mark::new(mark)),
            Tool::Kind(kind) => tx.toggle_kind(kind),
            Tool::Code(mark, block) => {
                let range = tx.selection()?.primary().range();
                let doc = tx.doc();
                let first = doc.block_containing(range.start)?;
                let last = doc.block_containing(range.end)?;
                if first.id() != last.id() || first.kind() == block {
                    tx.toggle_kind(block)
                } else {
                    tx.toggle_mark(Mark::new(mark))
                }
            }
        });
    }

    fn link(self, href: &str) {
        let mark = self.rich.with(|rich| rich.link_mark(href));
        self.edit(|tx| {
            let selected = tx.selection()?.primary().range();
            if !selected.is_empty() {
                return tx.add_mark(selected, mark);
            }
            let at = selected.start;
            tx.replace(at..at, href)?;
            tx.add_mark(at..at + href.len(), mark)?;
            tx.select(Selection::caret(at + href.len()));
            Ok(())
        });
    }

    fn active_marks(self) -> Vec<MarkId> {
        self.editor.with(|model| {
            let marks = model.active_marks(self.view).unwrap_or_default();
            marks.into_iter().map(|mark| mark.kind).collect()
        })
    }

    fn active_kind(self) -> Option<KindId> {
        self.editor.with(|model| {
            let range = model.selection(self.view).ok()?.primary().range();
            model.document().common_kind(range)
        })
    }
}

#[derive(Clone, Debug)]
pub struct ComposerMessage {
    document: Document,
    rich: RichText,
}

impl ComposerMessage {
    pub fn document(&self) -> &Document {
        &self.document
    }

    pub fn markdown(&self) -> String {
        self.rich.markdown(&self.document)
    }
}

pub struct Composer {
    draft: ComposerDraft,
    placeholder: Option<Prop<String>>,
    busy: Prop<bool>,
    attached: Prop<bool>,
    blocked: Prop<bool>,
    material: Material,
    toolbar: bool,
    autofocus: bool,
    shortcut_filter: Box<dyn Fn(&KeyEvent) -> bool>,
    focus: Option<FocusHandle>,
    chips: Option<AnyView>,
    chips_shown: Prop<bool>,
    leading: Vec<AnyView>,
    trailing: Vec<AnyView>,
    action: Option<AnyView>,
    triggers: Vec<Trigger>,
    read_only: Option<String>,
    on_send: Callback<(ComposerMessage,)>,
    on_stop: Callback,
    on_escape: Callback,
    on_edit_last: Callback,
    on_paste: Callback<(ClipboardMedia,)>,
    style: StyleDelta,
}

#[component]
pub fn composer(draft: ComposerDraft) -> Composer {
    Composer {
        draft,
        placeholder: None,
        busy: Prop::Static(false),
        attached: Prop::Static(false),
        blocked: Prop::Static(false),
        material: Material::SeaGlass,
        toolbar: false,
        autofocus: false,
        shortcut_filter: Box::new(|_| true),
        focus: None,
        chips: None,
        chips_shown: Prop::Static(true),
        leading: Vec::new(),
        trailing: Vec::new(),
        action: None,
        triggers: Vec::new(),
        read_only: None,
        on_send: Callback::default(),
        on_stop: Callback::default(),
        on_escape: Callback::default(),
        on_edit_last: Callback::default(),
        on_paste: Callback::default(),
        style: StyleDelta::default(),
    }
}

impl Composer {
    pub fn placeholder<T>(mut self, placeholder: impl IntoProp<String, T>) -> Self {
        self.placeholder = Some(placeholder.into_prop());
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

    pub fn blocked<T>(mut self, blocked: impl IntoProp<bool, T>) -> Self {
        self.blocked = blocked.into_prop();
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

    pub fn focus(mut self, focus: FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }

    pub fn autofocus(mut self) -> Self {
        self.autofocus = true;
        self
    }

    pub fn filter_shortcuts(mut self, filter: impl Fn(&KeyEvent) -> bool + 'static) -> Self {
        self.shortcut_filter = Box::new(filter);
        self
    }

    pub fn chips(mut self, chips: impl View) -> Self {
        self.chips = Some(chips.into_any());
        self
    }

    pub fn chips_shown<T>(mut self, shown: impl IntoProp<bool, T>) -> Self {
        self.chips_shown = shown.into_prop();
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

    pub fn action(mut self, action: impl View) -> Self {
        self.action = Some(action.into_any());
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

    pub fn on_send(mut self, on_send: impl Into<Callback<(ComposerMessage,)>>) -> Self {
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

    pub fn on_paste(mut self, on_paste: impl Into<Callback<(ClipboardMedia,)>>) -> Self {
        self.on_paste = on_paste.into();
        self
    }

    /// Up in an empty draft calls it, the chat convention for editing your last message.
    pub fn on_edit_last(mut self, on_edit_last: impl Into<Callback>) -> Self {
        self.on_edit_last = on_edit_last.into();
        self
    }
}

impl DelegateStyle for Composer {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Mark(MarkId),
    Kind(KindId),
    Code(MarkId, KindId),
    Link(MarkId),
}

type Shortcut = Option<(&'static str, bool)>;

impl Tool {
    fn all(rich: &RichText) -> [(IconName, &'static str, Tool, Shortcut); 9] {
        [
            (
                IconName::Bold,
                "Bold",
                Tool::Mark(rich.bold),
                Some(("b", false)),
            ),
            (
                IconName::Italic,
                "Italic",
                Tool::Mark(rich.italic),
                Some(("i", false)),
            ),
            (
                IconName::Strikethrough,
                "Strikethrough",
                Tool::Mark(rich.strike),
                Some(("x", true)),
            ),
            (
                IconName::Link,
                "Link",
                Tool::Link(rich.link),
                Some(("k", false)),
            ),
            (IconName::List, "List", Tool::Kind(rich.bullet), None),
            (
                IconName::ListOrdered,
                "Numbered",
                Tool::Kind(rich.ordered),
                Some(("7", true)),
            ),
            (
                IconName::Hash,
                "Heading",
                Tool::Kind(rich.headings[1]),
                None,
            ),
            (IconName::TextQuote, "Quote", Tool::Kind(rich.quote), None),
            (
                IconName::Code,
                "Code",
                Tool::Code(rich.code, rich.code_block),
                Some(("e", false)),
            ),
        ]
    }

    fn shortcut(rich: &RichText, event: &KeyEvent) -> Option<Tool> {
        let Key::Character(key) = &event.key else {
            return None;
        };
        if !event.command() || event.modifiers.alt {
            return None;
        }
        let pressed = (key.to_ascii_lowercase(), event.modifiers.shift);
        let tools = Self::all(rich).into_iter();
        tools
            .filter_map(|(_, _, tool, keys)| Some((tool, keys?)))
            .find(|(_, (key, shift))| (*key, *shift) == (pressed.0.as_str(), pressed.1))
            .map(|(tool, _)| tool)
    }

    fn active(self, marks: &[MarkId], kind: Option<KindId>) -> bool {
        match self {
            Tool::Mark(mark) | Tool::Link(mark) => marks.contains(&mark),
            Tool::Kind(block) => kind == Some(block),
            Tool::Code(mark, block) => kind == Some(block) || marks.contains(&mark),
        }
    }
}

#[derive(Clone, Copy)]
struct LinkPrompt {
    open: Signal<bool>,
    url: Signal<String>,
    focus: FocusHandle,
}

impl View for Composer {
    fn build(self, cx: &mut BuildCx<'_>) {
        let id = self.style.test_id.clone();
        if let Some(reason) = self.read_only {
            let root = view! {
                <div flex items_center gap=Space::X2 min_h=COMPOSER_MIN_HEIGHT px=Space::X4
                     material=self.material>
                    {Icon::new(IconName::Lock, Ink::Muted)}
                    <text reading muted>{reason}</text>
                </div>
            };
            self.style.apply(root).build(cx);
            return;
        }
        let draft = self.draft;
        let (on_send, on_stop, on_escape, on_edit_last, on_paste) = (
            self.on_send,
            self.on_stop,
            self.on_escape,
            self.on_edit_last,
            self.on_paste,
        );
        let (focus, touch) = (self.focus.unwrap_or_else(focus_handle), is_touch());
        let busy = memo(move || self.busy.get());
        let attached = memo(move || self.attached.get());
        let blank = memo(move || draft.editor.with(|model| blank(model.document())));
        let blocked = memo(move || self.blocked.get());
        let empty = memo(move || blocked.get() || (blank.get() && !attached.get()));
        let launch = Launch::new(draft.rich());
        let send = move || {
            if busy.get_untracked() || empty.get_untracked() {
                return;
            }
            let doc = draft
                .editor
                .with_untracked(|model| model.document().clone());
            let rich = draft.rich();
            let document = trimmed(doc, rich.code_block);
            launch.fire(&document);
            draft.clear();
            on_send.call(ComposerMessage { document, rich });
        };
        let prompt = LinkPrompt {
            open: signal(false),
            url: signal(String::new()),
            focus: focus_handle(),
        };
        let use_tool = move |tool: Tool| match tool {
            Tool::Link(link) if !draft.active_marks().contains(&link) => {
                prompt.open.set(true);
                prompt.focus.focus();
            }
            tool => draft.apply(tool),
        };
        let menu = Menu::new(draft, focus, stored(self.triggers));
        let hinted = memo(move || {
            !launch.lifting.is_shown()
                && draft
                    .editor
                    .with(|model| model.document().block_count() == 1)
        });
        let field = draft_field(draft, self.placeholder.clone(), hinted, Some(focus))
            .track_focus(focus)
            .submit_on_enter(!touch)
            .on_submit(move |_| {
                if !menu.accept() && !draft.open_fence() {
                    send();
                }
            })
            .on_key_down(move |event| {
                let handled = match event.key {
                    Key::ArrowDown if event.modifiers == Modifiers::NONE => menu.step(1),
                    Key::ArrowUp if event.modifiers == Modifiers::NONE => {
                        menu.step(-1) || {
                            let edit = on_edit_last.is_set() && blank.get_untracked();
                            if edit {
                                on_edit_last.call();
                            }
                            edit
                        }
                    }
                    Key::Backspace | Key::Delete if event.modifiers == Modifiers::NONE => {
                        draft.delete_final_block()
                    }
                    Key::Tab if event.modifiers == Modifiers::NONE => menu.accept(),
                    Key::Escape => {
                        menu.dismiss() || {
                            on_escape.call();
                            on_escape.is_set()
                        }
                    }
                    _ => {
                        let tool = draft.rich.with(|rich| Tool::shortcut(rich, event));
                        tool.filter(|_| (self.shortcut_filter)(event))
                            .map(use_tool)
                            .is_some()
                    }
                };
                if handled {
                    event.stop_propagation();
                }
            })
            .when(on_paste.is_set(), |field| {
                field.on_paste(move |media| on_paste.call(media))
            })
            .when_some(self.placeholder, EditableDocument::access_label)
            .when_some(id.part("input"), EditableDocument::test_id)
            .when(self.autofocus, EditableDocument::autofocus);
        let field = scroll().w_full().max_h(FIELD_MAX_HEIGHT).child(field);
        let action = self.action.unwrap_or_else(|| {
            send_button(busy, empty, on_stop, launch, id.clone(), send).into_any()
        });
        let formatting = signal(false);
        let tools = self.toolbar.then(|| {
            let id = id.part("tool");
            show(
                move || formatting.get(),
                move || toolbar(draft, use_tool, id.clone()),
            )
        });
        let format = self.toolbar.then(|| {
            icon_button(IconName::ALargeSmall, "Formatting".to_owned())
                .selected(move || formatting.get())
                .focus_policy(FocusPolicy::None)
                .on_click(move || formatting.toggle())
                .when_some(id.part("format"), IconButton::test_id)
        });
        let link_row = {
            let id = id.part("link");
            show(
                move || prompt.open.get(),
                move || link_field(draft, prompt, focus, id.clone()),
            )
        };
        let chips_shown = self.chips_shown;
        let chips = self.chips.map(|chips| {
            view! { <div flex flex_wrap items_center gap=Space::X1>{chips}</div> }
                .when(move || !chips_shown.get(), Styled::hidden)
        });
        let bar = view! {
            <div flex items_center gap=Space::X1 min_h=ROW_HEIGHT preserve_focus>
                {..self.leading}
                {format}
                <div flex_1/>
                {..self.trailing}
                {action}
            </div>
        };
        let body = view! {
            <div relative flex col gap=Space::X1 p=Space::X2 min_w=0.0 cursor=Cursor::Text
                 on_pointer_down={move |_| focus.focus()}>
                {chips}
                {tools}
                {link_row}
                <div relative px=Space::X1 pt=Space::X1 min_w=0.0>
                    {field}
                    {launch.ghost()}
                </div>
                {bar}
            </div>
        };
        let body = match self.material {
            Material::SeaGlass => body.focusable_glass(move || focus.is_focused()),
            material => body.material(material),
        };
        let body = afloat(body, Radius::Panel, Aurora::new, move || {
            draft.editor.with(|_| ());
            focus.is_focused()
        });
        let root = view! {
            <div relative flex col>
                {menu.view(id.part("completions"))}
                {body}
            </div>
        };
        self.style.apply(root).build(cx);
    }
}

#[derive(Clone, PartialEq)]
enum Shape {
    Plain,
    Heading(usize),
    Table,
    Marker(String, usize),
    Quote,
    Code,
}

fn shape_of(rich: &RichText, doc: &Document, id: BlockId) -> Shape {
    let Ok(block) = doc.block(id) else {
        return Shape::Plain;
    };
    match block.kind() {
        kind if kind == rich.bullet => Shape::Marker("•".to_owned(), block.depth()),
        kind if kind == rich.ordered => {
            Shape::Marker(format!("{}.", rich.ordinal(doc, &block)), block.depth())
        }
        kind if kind == rich.table => Shape::Table,
        kind if kind == rich.quote => Shape::Quote,
        kind if kind == rich.code_block => Shape::Code,
        kind => rich
            .heading_level(kind)
            .map_or(Shape::Plain, Shape::Heading),
    }
}

fn draft_field(
    draft: ComposerDraft,
    hint: Option<Prop<String>>,
    hinted: Memo<bool>,
    focus: Option<FocusHandle>,
) -> EditableDocument {
    let code = code_renderer(draft, focus);
    let rich = draft.rich();
    editable_document((draft.editor, draft.view))
        .parse_paste(move |doc, at, text| {
            if doc.block_containing(at).ok()?.kind() == rich.code_block
                || doc.marks_at(at).iter().any(|m| m.kind == rich.code)
            {
                return None;
            }
            let fragment = rich.fragment(text);
            fragment
                .nodes()
                .iter()
                .any(|node| node.kind() != rich.paragraph || !node.is_plain())
                .then_some(fragment)
        })
        .mark_style(mark_style())
        .atom_style(atom_style(draft))
        .flex()
        .col()
        .w_full()
        .min_w(0.0)
        .blocks(move |block| line(draft, block, hint.clone(), hinted, code))
}

fn line(
    draft: ComposerDraft,
    id: BlockId,
    hint: Option<Prop<String>>,
    hinted: Memo<bool>,
    code: impl Fn(BlockId, Editable) -> AnyView + Copy + 'static,
) -> impl View {
    let shape = memo(move || {
        let doc = draft.editor.with(|model| model.document().clone());
        draft.rich.with(|rich| shape_of(rich, &doc, id))
    });
    dynamic(move || {
        let field = view! { <editable value=id w_full reading color=Ink::Text/> }.when_some(
            hint.clone(),
            |field, hint| {
                let shown = move || {
                    if hinted.get() {
                        hint.get()
                    } else {
                        String::new()
                    }
                };
                field.placeholder(shown, Ink::Muted)
            },
        );
        match shape.get() {
            Shape::Plain => field.into_any(),
            Shape::Heading(level) => {
                apply_preset(field, markdown_heading(level), FontRole::Ui).into_any()
            }
            Shape::Table => field.code().into_any(),
            Shape::Marker(label, depth) => view! {
                <div flex items_start gap=Space::X2 w_full pl={Space::X6.px() * depth as f32}>
                    <text reading muted min_w=Space::X4>{label}</text>
                    <div flex_1 min_w=0.0>{field}</div>
                </div>
            }
            .into_any(),
            Shape::Quote => view! {
                <div w_full border_l=2.0 border_color=Ink::Border pl=Space::X2>{field}</div>
            }
            .into_any(),
            Shape::Code => code(id, field.font(FontRole::Code.name())),
        }
    })
}

fn code_renderer(
    draft: ComposerDraft,
    focus: Option<FocusHandle>,
) -> impl Fn(BlockId, Editable) -> AnyView + Copy {
    let theme = Theme::current();
    let ink = theme.color(Role::Text);
    #[cfg(feature = "syntax")]
    let syntax = memo(move || theme.with(syntax_theme));
    #[cfg(feature = "syntax")]
    let fences = {
        let version = draft.editor.select(|editor| editor.version().clone());
        memo(move || {
            version.with(|_| ());
            draft.editor.with_untracked(|editor| {
                draft.rich.with(|rich| rich.code_blocks(editor.document()))
            })
        })
    };
    move |id, field| {
        #[cfg(feature = "syntax")]
        let (header, field) = {
            let index = memo(move || {
                draft
                    .editor
                    .with(|model| model.document().block(id).ok().map(|line| line.index()))
            });
            let header = switch(
                move || {
                    fences.with(|blocks| {
                        let code = blocks.get(&index.get()?)?;
                        Some(code.language().unwrap_or_default().to_owned())
                    })
                },
                move |label| label.map(|language| language_picker(draft, id, language, focus)),
            );
            let spans = move || {
                fences
                    .with(|blocks| {
                        let index = index.get()?;
                        let (start, code) = blocks.range(..=index).next_back()?;
                        resolve_language(code.language()?, "")?;
                        let line = code.syntax().highlights.line(index - start)?;
                        Some(syntax.with(|theme| syntax_spans(line, theme)))
                    })
                    .unwrap_or_default()
            };
            (header, field.spans(spans))
        };
        #[cfg(not(feature = "syntax"))]
        let header = {
            let _ = (draft, focus, id);
            None::<Div>
        };
        let tint = move || ink.get().with_alpha(CODE_TINT);
        view! { <div w_full bg=tint px=Space::X2>{header}{field}</div> }.into_any()
    }
}

#[cfg(feature = "syntax")]
fn language_picker(
    draft: ComposerDraft,
    first: BlockId,
    language: String,
    focus: Option<FocusHandle>,
) -> impl View {
    let open = signal(false);
    let label = if language.is_empty() {
        "Plain text".to_owned()
    } else {
        language.clone()
    };
    let trigger = view! {
        <div flex items_center gap=Space::X1 min_h={by_touch(CONTROL_HEIGHT_LARGE, ICON_SIZE + Space::X2.px())} cursor=Cursor::Pointer>
            <text label secondary no_wrap>{label}</text>
            {Icon::new(IconName::ChevronDown, Ink::Muted).size(ICON_SIZE)}
        </div>
    };
    let picker = popover(open, trigger, move || {
        let choices: Vec<_> = once("").chain(languages()).collect();
        let current = resolve_language(&language, "").unwrap_or_default();
        let selected = choices
            .iter()
            .position(|name| *name == current)
            .unwrap_or_default();
        let items = choices
            .iter()
            .map(|&name| {
                let label = if name.is_empty() { "Plain text" } else { name };
                PickerItem::new(format!("code-language-{name}"), label)
            })
            .collect();
        let handle = SearchPickerHandle::new(items, move |event| {
            match event {
                SearchPickerEvent::Chose(index) => {
                    let rich = draft.rich();
                    draft.edit(|tx| rich.set_code_language(tx, first, choices[index]));
                }
                SearchPickerEvent::Dismissed => (),
                _ => return,
            }
            open.set(false);
            if let Some(focus) = focus {
                focus.focus();
            }
        })
        .highlighted(selected);
        search_picker(handle)
            .searchable("Search languages")
            .material(Material::Bare)
            .max_list_height(px(ROW_HEIGHT * 6.0))
            .w(COMPLETION_WIDTH)
            .touch(Styled::w_full)
            .test_id("code-language-picker")
    })
    .placement(Placement::Above)
    .access_label("Code language")
    .test_id("code-language");
    view! { <div flex items_center>{picker}</div> }
}

fn mark_style() -> impl Fn(&MarkSpec, &Attrs) -> Option<SpanStyle> + 'static {
    let theme = Theme::current();
    let (accent, ink) = (
        theme.get_untracked().accent_ink,
        theme.color(Role::Text).get_untracked(),
    );
    let code_font = FontRole::Code.name();
    move |spec, _| {
        let mut style = SpanStyle::default();
        match spec.name() {
            "bold" => style.weight = Some(600.0),
            "italic" => style.italic = Some(true),
            "strike" => style.strikethrough = Some(true),
            "code" => {
                style.background = Some(ink.with_alpha(INLINE_CODE_TINT));
                style.background_shape = Some(PILL);
                style.family = Some(code_font.clone());
            }
            "link" => {
                style.color = Some(accent);
                style.underline = Some(Underline {
                    color: accent,
                    thickness: 1.0,
                });
            }
            _ => return None,
        }
        Some(style)
    }
}

fn replace(
    tx: &mut Transaction,
    range: Range<usize>,
    atom: Option<Atom>,
    text: &str,
) -> Result<(), EditError> {
    let start = range.start;
    tx.replace(range, text)?;
    let mut end = start + text.len();
    if let Some(atom) = atom {
        tx.insert_atom(start, atom)?;
        end += ATOM_STR.len();
    }
    tx.select(Selection::caret(end));
    Ok(())
}

fn atom_style(draft: ComposerDraft) -> impl Fn(&AtomSpec, &Attrs) -> Option<SpanStyle> + 'static {
    let accent = Theme::current().get_untracked().accent_ink;
    move |spec, attrs| {
        let label = draft.rich.with(|rich| rich.label(attrs).to_owned());
        match spec.name() {
            "mention" => Some(SpanStyle {
                color: Some(accent),
                background: Some(accent.with_alpha(TINT_ALPHA)),
                background_shape: Some(PILL),
                weight: Some(500.0),
                replacement: Some(label.into()),
                ..SpanStyle::default()
            }),
            "shortcode" => {
                let name = label.strip_prefix(':')?.strip_suffix(':')?;
                Some(SpanStyle {
                    image: draft
                        .inline_image
                        .and_then(|resolve| resolve.with(|image| image(name))),
                    replacement: Some(label.into()),
                    ..SpanStyle::default()
                })
            }
            _ => None,
        }
    }
}

fn send_button(
    busy: Memo<bool>,
    empty: Memo<bool>,
    on_stop: Callback,
    launch: Launch,
    id: Option<Prop<String>>,
    send: impl Fn() + Copy + 'static,
) -> impl View {
    let action = memo(move || {
        if busy.get() {
            Action::STOP
        } else {
            Action::SEND
        }
    });
    let enabled = memo(move || {
        if busy.get() {
            on_stop.is_set()
        } else {
            !empty.get()
        }
    });
    let filled = memo(move || busy.get() || enabled.get() || launch.settling.is_shown());
    let act = move || {
        if busy.get_untracked() {
            on_stop.call();
        } else {
            send();
        }
    };
    let control = by_touch(ControlSize::Large, ControlSize::Medium);
    let (side, _) = control.metrics();
    let ghost = move || if filled.get() { 1.0 } else { GHOST_SCALE };
    let root = view! {
        <div relative flex_none size=side scale=ghost transition=Pace::Pop group=SEND_GROUP>
            <div absolute inset=0.0 pass_through scale=launch.pop>
                {disc(action, filled, side, control.glyph())}
            </div>
        </div>
    };
    let root = root
        .hover(|style| style.scale(HOVER_SCALE))
        .active(|style| style.scale(PRESSED_SCALE))
        .enabled(move || enabled.get())
        .role(AccessRole::Button)
        .access_label(move || action.get().label.to_owned())
        .when_some(id, |root, id| {
            root.test_id(move || format!("{}-{}", id.get(), action.get().part))
        });
    activate(root, act.into(), FocusPolicy::None).tooltip(move || action.get().label.to_owned())
}

#[derive(Clone, Copy, PartialEq)]
struct Action {
    label: &'static str,
    part: &'static str,
    icon: IconName,
}

impl Action {
    const SEND: Self = Self {
        label: "Send",
        part: "send",
        icon: IconName::ArrowUp,
    };
    const STOP: Self = Self {
        label: "Stop",
        part: "stop",
        icon: IconName::SquareStop,
    };
}

fn disc(action: Memo<Action>, filled: Memo<bool>, side: f32, glyph_size: f32) -> impl View {
    let rest = variant_fill(ButtonVariant::Primary, InteractionState::Rest, false);
    let hover = variant_fill(ButtonVariant::Primary, InteractionState::Hovered, false);
    let fill = move || if filled.get() { rest } else { Fill::default() };
    let glyphs = switch(
        move || action.get(),
        move |action| glyph(action, filled, glyph_size),
    )
    .enter(
        Pose::new().translate_y(side * GLYPH_RISE).opacity(0.0),
        Pace::Enter,
    )
    .exit(
        Pose::new().translate_y(-side * GLYPH_LEAVE).opacity(0.0),
        Pace::Exit,
    );
    view! {
        <div absolute inset=0.0 rounded=Radius::Full overflow_hidden pass_through bg=fill
             transition=Pace::Press>
            {glyphs}
        </div>
    }
    .group_hover(SEND_GROUP, |style| style.bg(hover))
}

fn glyph(action: Action, filled: Memo<bool>, size: f32) -> impl View {
    let ink = Theme::control_style(ButtonVariant::Primary, ControlState::default()).foreground;
    view! {
        <div absolute inset=0.0 flex items_center justify_center pass_through>
            {Icon::new(action.icon, Ink::Muted).size(size)}
            <div absolute inset=0.0 flex items_center justify_center pass_through
                 opacity={move || if filled.get() { 1.0 } else { 0.0 }} transition=Pace::Press>
                {Icon::new(action.icon, ink).size(size)}
            </div>
        </div>
    }
}

#[derive(Clone, Copy)]
struct Launch {
    ghost: ComposerDraft,
    lifting: Transient<()>,
    settling: Transient<()>,
    pop: Motion,
    animated: bool,
}

impl Launch {
    fn new(rich: RichText) -> Self {
        Launch {
            ghost: ComposerDraft::new(rich),
            lifting: transient(Hold::seconds(LIFT_SECONDS)),
            settling: transient(Hold::seconds(SETTLE_SECONDS)),
            pop: motion(1.0),
            animated: MotionScale::current() == MotionScale::Full,
        }
    }

    fn fire(self, document: &Document) {
        if !self.animated {
            return;
        }
        if self.ghost.set_document(document).is_ok() {
            self.lifting.flash(());
        }
        self.settling.flash(());
        let (pop, dip) = (
            self.pop,
            self.pop.animate_to(POP_DIP, Tween::ms(POP_DIP_MS)),
        );
        spawn(async move {
            if dip.await {
                pop.animate_to(1.0, Pace::Pop);
            }
        });
    }

    fn ghost(self) -> impl View {
        let ghost = self.ghost;
        self.lifting.each(move |()| {
            let text = draft_field(ghost, None, memo(|| false), None);
            let rise = Keyframes::new()
                .at(0.0, |pose| pose.translate_y(0.0).opacity(1.0))
                .at(1.0, |pose| pose.translate_y(-LIFT_RISE).opacity(0.0))
                .duration(LIFT_SECONDS)
                .ease(LIFT_EASE);
            view! {
                <div absolute top=Space::X1 left=Space::X1 right=Space::X1 pass_through>{text}</div>
            }
            .animate(rise)
        })
    }
}

const SEND_GROUP: &str = "composer-send";
const GHOST_SCALE: f32 = 0.86;
const HOVER_SCALE: f32 = 1.06;
const PRESSED_SCALE: f32 = 0.9;
const GLYPH_RISE: f32 = 0.6;
const GLYPH_LEAVE: f32 = 0.9;
const SETTLE_SECONDS: f32 = 0.35;
const POP_DIP: f32 = 0.93;
const POP_DIP_MS: f32 = 70.0;
const LIFT_SECONDS: f32 = 0.26;
const LIFT_EASE: Ease = Ease::cubic_bezier(0.3, 0.2, 0.5, 1.0);
const LIFT_RISE: f32 = 14.0;

#[derive(Clone, Copy)]
struct Menu {
    token: Memo<Option<Token>>,
    picker: SearchPickerHandle,
    empty: Memo<String>,
    dismissed: Signal<Option<usize>>,
}

impl Menu {
    fn new(draft: ComposerDraft, focus: FocusHandle, triggers: Stored<Vec<Trigger>>) -> Self {
        let dismissed = signal(None::<usize>);
        let typed = memo(move || {
            draft
                .editor
                .with(|model| triggers.with(|items| caret_token(model, draft, items)))
        });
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
        let source = memo(move || token.with(|token| token.as_ref().map(|token| token.trigger)));
        let query = memo(move || token.get().map_or_else(String::new, |token| token.query));
        let trigger = move |i: usize| triggers.with(|all| all[i].clone());
        let items = memo(move || {
            source
                .get()
                .map_or_else(Vec::new, |i| (trigger(i).items)(query))
        });
        let token = memo(move || {
            token.get().filter(|token| {
                trigger(token.trigger).character.is_some() || items.with(|items| !items.is_empty())
            })
        });
        let picker = SearchPickerHandle::new(Vec::new(), move |event| {
            let (SearchPickerEvent::Chose(index), Some(token)) = (event, token.get_untracked())
            else {
                return;
            };
            let Some(item) = items.with_untracked(|items| items.get(index).cloned()) else {
                return;
            };
            let (id, label) = (item.id(), item.label());
            let trigger = trigger(token.trigger);
            let atom = draft.rich.with(|rich| match trigger.kind {
                CompletionKind::Mention => Some(match trigger.character {
                    Some(c) => rich.mention_atom(id, &format!("{c}{label}")),
                    None => rich.mention_atom(id, label),
                }),
                CompletionKind::Shortcode => rich.shortcode_atom(id),
                CompletionKind::Text => None,
            });
            let text = if atom.is_some() {
                " ".to_owned()
            } else {
                format!("{id} ")
            };
            draft.edit(|tx| replace(tx, token.range, atom, &text));
            trigger.on_pick.call(id.to_owned());
            focus.focus();
        })
        .max_matches(MAX_MATCHES);
        effect(move || {
            let Some(i) = source.get() else { return };
            picker.set_items_with_filter(items.get(), !trigger(i).ranked);
        });
        effect(move || picker.query().set(query.get()));
        let empty = memo(move || source.get().map_or_else(String::new, |i| trigger(i).empty));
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

    fn view(self, test_id: Option<Prop<String>>) -> impl View {
        let menu = move || {
            search_picker(self.picker)
                .passive()
                .empty(self.empty.get_untracked())
                .material(Material::SeaGlass)
                .when_some(test_id.clone(), SearchPicker::test_id)
                .absolute()
                .bottom(pct(100.0))
                .left(0.0)
                .mb(Space::X2)
                .w(COMPLETION_WIDTH)
                .rounded(Radius::Panel)
        };
        show(move || self.token.with(Option::is_some), menu)
            .enter(POPPED, Pace::Enter)
            .exit(POPPED, Pace::Exit)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    trigger: usize,
    range: Range<usize>,
    query: String,
}

fn caret_token(model: &Editor, draft: ComposerDraft, triggers: &[Trigger]) -> Option<Token> {
    let caret = model.selection(draft.view).ok()?.primary();
    if !caret.is_caret() {
        return None;
    }
    let doc = model.document();
    let block = doc.block_containing(caret.head).ok()?;
    if draft.rich.with(|rich| rich.code_block == block.kind()) {
        return None;
    }
    let text: String = doc
        .text_for_range(block.range().start..caret.head)
        .collect();
    let word = text
        .rsplit(|c: char| c.is_whitespace() || c == ATOM_CHAR)
        .next()?;
    let first = word.chars().next()?;
    let before = &text[..text.len() - word.len()];
    let trigger = triggers.iter().position(|t| {
        t.character.is_none_or(|c| c == first) && (!t.at_start || before.is_empty())
    })?;
    let whole = triggers[trigger].character.is_none();
    let query = if whole {
        word
    } else {
        &word[first.len_utf8()..]
    };
    let range = caret.head - word.len()..caret.head;
    if (whole || triggers[trigger].kind == CompletionKind::Shortcode)
        && (query.contains(':')
            || !draft
                .rich
                .with(|rich| rich.allows_shortcode(doc, range.clone(), before)))
    {
        return None;
    }
    Some(Token {
        trigger,
        range,
        query: query.to_owned(),
    })
}

fn toolbar(
    draft: ComposerDraft,
    use_tool: impl Fn(Tool) + Copy + 'static,
    id: Option<Prop<String>>,
) -> Div {
    let marks = memo(move || draft.active_marks());
    let kind = memo(move || draft.active_kind());
    let all = draft.rich.with(Tool::all);
    let tools = all
        .into_iter()
        .enumerate()
        .flat_map(|(index, (icon, label, tool, _))| {
            let button = icon_button(icon, label.to_owned())
                .control_size(ControlSize::Small)
                .focus_policy(FocusPolicy::None)
                .selected(move || marks.with(|marks| tool.active(marks, kind.get())))
                .on_click(move || use_tool(tool))
                .when_some(id.part(label.to_lowercase()), IconButton::test_id);
            let rule = (index == INLINE_TOOLS).then(|| {
                separator()
                    .vertical()
                    .h(ICON_SIZE)
                    .self_center()
                    .mx(Space::X1)
                    .border_color(Ink::BorderSubtle)
                    .into_any()
            });
            rule.into_iter().chain([button.into_any()])
        });
    view! {
        <div flex flex_wrap items_center preserve_focus>
            {..tools}
        </div>
    }
}

fn link_field(
    draft: ComposerDraft,
    prompt: LinkPrompt,
    field: FocusHandle,
    id: Option<Prop<String>>,
) -> impl View {
    let close = move || {
        batch(|| {
            prompt.open.set(false);
            prompt.url.set(String::new());
        });
        field.focus();
    };
    let input = entry(prompt.url, prompt.focus, None, Some("Link"))
        .autofocus()
        .placeholder("Paste a link and press Enter", Ink::Muted)
        .on_submit(move |typed| {
            let href = typed.trim();
            if !href.is_empty() {
                draft.link(href);
            }
            close();
        })
        .on_key_down(move |event| {
            if event.key == Key::Escape {
                close();
                event.stop_propagation();
            }
        })
        .when_some(id, Editable::test_id);
    view! {
        <div flex items_center gap=Space::X2 px=Space::X1>
            {Icon::new(IconName::Link, Ink::Muted)}
            <div flex_1 min_w=0.0>{input}</div>
        </div>
    }
}

fn blank(doc: &Document) -> bool {
    doc.text()
        .chunks_in(0..doc.text().len_bytes())
        .all(|chunk| chunk.trim().is_empty())
}

fn trimmed(doc: Document, code_block: KindId) -> Document {
    let mut model = Editor::new(doc);
    let Ok(view) = model.attach(Selection::caret(0)) else {
        return model.document().clone();
    };
    let _ = model.edit(view, |tx| {
        let doc = tx.doc();
        let (text, len) = (doc.text().to_string(), doc.text().len_bytes());
        let end = text.trim_end().len();
        let start = (len - text.trim_start().len()).min(end);
        let (first, last) = (doc.block_containing(start)?, doc.block_containing(end)?);
        let start = if first.kind() == code_block {
            first.range().start
        } else {
            start
        };
        let end = if last.kind() == code_block {
            last.range().end
        } else {
            end
        };
        let (kind, attrs, depth) = (first.kind(), first.attrs(), first.depth());
        tx.replace(end..len, "")?;
        tx.replace(0..start, "")?;
        let head = tx
            .doc()
            .block_at(0)
            .ok_or(EditError::InvalidStructure)?
            .id();
        tx.retype(head, kind, attrs)?;
        tx.set_depth(head, depth)
    });
    model.document().clone()
}

const FIELD_MAX_HEIGHT: f32 = 6.0 * READING.size * READING.line_height;
const MAX_MATCHES: usize = 50;
const INLINE_TOOLS: usize = 3;
const CODE_TINT: f32 = 0.04;
const INLINE_CODE_TINT: f32 = 0.07;
const PILL: BackgroundShape = BackgroundShape {
    radius: Radius::Inner.px(),
    outset: 2.0 * HAIRLINE,
};
