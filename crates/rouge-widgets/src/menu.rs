use crate::components::list_row;
use crate::icon::{Icon, IconName};
use crate::kbd::kbd;
use crate::material::Material;
use crate::popover::{AnchoredOverlay, tooltip};
use crate::roving::RovingFocus;
use crate::tokens::{
    CONTROL_HEIGHT_LARGE, GROUP_HEIGHT, Hold, ICON_SIZE_SMALL, MENU_WIDTH, Radius, Space,
};
use crate::typography::UiStyles;
use crate::util::{Slotted, field_name, focus_ring, is_touch, long_press};
use rouge_core::access::Role as AccessRole;
use rouge_core::{
    Apply, BuildCx, Container, DelegateStyle, Div, Key, Menu, Placement, Point, PointerButton,
    StyleDelta, Styled, View, anchor, component, div, haptic, key_convention, text, view,
};
use rouge_core::{Ground, Ink};
use rouge_reactive::{Signal, signal, stored};
use rouge_theme::SelectionState;
use std::rc::Rc;

pub use rouge_core::MenuItem;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuFocus {
    #[default]
    Take,
    Preserve,
}

impl MenuFocus {
    pub const ALL: [MenuFocus; 2] = [MenuFocus::Take, MenuFocus::Preserve];

    fn apply(self, root: Div) -> Div {
        match self {
            Self::Take => root.focus_scope(),
            Self::Preserve => root.preserve_focus(),
        }
    }
}

pub(crate) fn menu_trigger(menu: Menu, placement: Placement, focus: MenuFocus) -> Div {
    trigger(menu, placement, focus, None).0
}

fn trigger(
    menu: Menu,
    placement: Placement,
    focus: MenuFocus,
    parent_close: Option<Rc<dyn Fn()>>,
) -> (Div, Signal<bool>) {
    let touch_submenu = parent_close.is_some() && is_touch();
    let (open, spot) = (signal(false), anchor());
    let hover = Ground::SurfaceHover;
    let close: Rc<dyn Fn()> = Rc::new(move || {
        open.set(false);
        if let Some(close) = &parent_close {
            close();
        }
    });
    let row = view! {
        <div test_id={format!("menu-{}", menu.title)} role=AccessRole::MenuItem
             access_label={menu.title.clone()} expanded={move || open.get()}
             preserve_focus anchor=spot px=Space::X3
             py=Space::X1 hover={|style| style.bg(hover)}
             on_click={move |event| {
                 event.stop_propagation();
                 open.toggle();
             }}>
            {touch_submenu.then(|| Icon::new(IconName::ChevronRight, Ink::Text))}
            {Apply::when(text(menu.title), touch_submenu, UiStyles::label)}
            {AnchoredOverlay::beside(spot).side(placement).popup(
                open,
                Material::SeaGlass,
                Div::preserve_focus,
                floating_menu,
                move |panel| render_items(panel, &menu.items, open, focus, close.clone()),
            )}
        </div>
    };
    let row = Apply::when(row, touch_submenu, |row| {
        row.flex()
            .items_center()
            .gap(Space::X2)
            .px(Space::X2)
            .min_h(CONTROL_HEIGHT_LARGE)
    });
    (row, open)
}

fn render_items(
    panel: Div,
    items: &[MenuItem],
    open: Signal<bool>,
    focus: MenuFocus,
    close: Rc<dyn Fn()>,
) -> Div {
    let actionable = items
        .iter()
        .filter(|item| matches!(item, MenuItem::Item { .. } | MenuItem::Submenu(_)));
    let handles = RovingFocus::new(actionable.count());
    let keyed = signal(false);
    let mut index = 0;
    let rows = items.iter().cloned().map(|item| {
        match item {
            MenuItem::Separator => {
                return view! {
                    <div mx=Space::X2 my=Space::X1 border_t=1.0 border_color=Ink::BorderSubtle/>
                };
            }
            MenuItem::Disabled { title, reason, icon } => {
                let icon = icon.map(|icon| Icon::new(icon, Ink::Muted));
                let row = view! {
                    <list_row test_id={format!("menu-item-{title}")} role=AccessRole::MenuItem
                              selection=SelectionState::Disabled access_label={format!("{title}: {reason}")}>
                        {icon}
                        <text label muted no_wrap flex_1>{title}</text>
                    </list_row>
                };
                return div().preserve_focus().child(tooltip(row, reason).w_full());
            }
            MenuItem::Label(title) => {
                return view! { <div px=Space::X2 pt=Space::X2 pb=Space::X1><text caption muted no_wrap>{title}</text></div> };
            }
            MenuItem::Item { .. } | MenuItem::Submenu(_) => {}
        }
        let current = index;
        index += 1;
        let (mut row, activate, submenu): (Div, Rc<dyn Fn()>, bool) = match item {
            MenuItem::Submenu(menu) => {
                let (row, child_open) = trigger(menu, Placement::Right, focus, Some(close.clone()));
                (row, Rc::new(move || child_open.set(true)), true)
            }
            MenuItem::Item {
                ref title,
                ref shortcut,
                ref id,
                ref icon,
                destructive,
                ..
            } => {
                let close = close.clone();
                let chosen = item.clone();
                let activate: Rc<dyn Fn()> = Rc::new(move || {
                    chosen.activate();
                    close();
                });
                let clicked = activate.clone();
                let fg = if destructive {
                    Ink::Destructive
                } else {
                    Ink::Text
                };
                let id = id.clone().unwrap_or_else(|| format!("menu-item-{title}"));
                let icon = icon.clone().map(|icon| Icon::new(icon, fg));
                let shortcut = shortcut
                    .as_ref()
                    .map(|chord| view! { <kbd>{chord.display(key_convention())}</kbd> });
                let row = view! {
                    <list_row test_id=id role=AccessRole::MenuItem on_click={move || clicked()}>
                        {icon}
                        <text label no_wrap color=fg flex_1>{title.clone()}</text>
                        {shortcut}
                    </list_row>
                };
                (div().rounded(Radius::Control).child(row), activate, false)
            }
            MenuItem::Disabled { .. } | MenuItem::Separator | MenuItem::Label(_) => unreachable!(),
        };
        if matches!(focus, MenuFocus::Take) {
            let handles = handles.clone();
            let handle = handles.handle(current);
            row = row
                .track_focus(handle)
                .focus_visible(|style| style.bg(Ground::SurfaceHover))
                .when(
                    move || keyed.get() && handle.is_focused(),
                    |style| style.bg(Ground::SurfaceHover),
                )
                .on_key_down(move |event| {
                    match event.key {
                        Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End => {
                            keyed.set(true);
                            handles.step(current, &event.key);
                        }
                        Key::ArrowLeft => open.set(false),
                        Key::ArrowRight if submenu => activate(),
                        Key::Enter | Key::Space => activate(),
                        _ => return,
                    }
                    event.stop_propagation();
                });
            if current == 0 {
                row = row.autofocus();
            }
        }
        row
    });
    focus
        .apply(panel.role(AccessRole::Menu))
        .flex()
        .col()
        .p(Space::X1)
        .children(rows)
}

fn floating_menu(panel: Div) -> Div {
    panel.w(MENU_WIDTH)
}

pub struct ContextMenu {
    root: Div,
    items: Vec<MenuItem>,
    load: Option<Rc<dyn Fn() -> Vec<MenuItem>>>,
    focus: MenuFocus,
    dropdown: bool,
    hold: Hold,
    open: Option<Signal<bool>>,
    role: AccessRole,
    style: StyleDelta,
}

#[component]
pub fn context_menu(children: impl View, items: impl IntoIterator<Item = MenuItem>) -> ContextMenu {
    ContextMenu {
        root: div().child(children),
        items: items.into_iter().collect(),
        load: None,
        focus: MenuFocus::Take,
        dropdown: false,
        hold: Hold::seconds(0.5),
        open: None,
        role: AccessRole::Button,
        style: StyleDelta::default(),
    }
}

pub fn lazy_context_menu(
    children: impl View,
    load: impl Fn() -> Vec<MenuItem> + 'static,
) -> ContextMenu {
    ContextMenu {
        load: Some(Rc::new(load)),
        ..context_menu(children, [])
    }
}

impl ContextMenu {
    pub fn long_press_after(mut self, delay: Hold) -> Self {
        self.hold = delay;
        self
    }

    pub fn open(mut self, open: Signal<bool>) -> Self {
        self.open = Some(open);
        self
    }

    pub fn focus_policy(mut self, focus: MenuFocus) -> Self {
        self.focus = focus;
        self
    }

    pub fn dropdown(mut self) -> Self {
        self.dropdown = true;
        self.root = self.root.flex_none();
        self
    }
}

impl DelegateStyle for ContextMenu {
    fn style_target(&mut self) -> &mut (impl Styled + Default) {
        &mut self.style
    }
}

impl View for ContextMenu {
    fn build(mut self, cx: &mut BuildCx<'_>) {
        let (items, focus, dropdown) = (stored(self.items), self.focus, self.dropdown);
        let open = self.open.unwrap_or_else(|| signal(false));
        let close = Rc::new(move || open.set(false));
        let body =
            move |panel| items.with(|items| render_items(panel, items, open, focus, close.clone()));
        let name = self.style.access_label.take();
        let name = if dropdown {
            field_name(name, None)
        } else {
            name
        };
        let root = self.root.when_some(name, Div::access_label);
        let (root, popup) = if dropdown {
            let spot = anchor();
            let root = root
                .anchor(spot)
                .role(self.role)
                .expanded(move || open.get())
                .focusable()
                .on_click(move |event| {
                    event.stop_propagation();
                    open.set(true);
                })
                .on_key_down(move |event| {
                    if matches!(event.key, Key::Enter | Key::Space | Key::ArrowDown) {
                        event.stop_propagation();
                        open.set(true);
                    }
                });
            let frame = move |menu: Div| {
                let window = Container::overlay_host().size();
                let width = move || spot.size().width.min(window.get().width.floor());
                floating_menu(menu).min_w(width)
            };
            let popup = AnchoredOverlay::beside(spot)
                .popup(open, Material::SeaGlass, |layer| layer, frame, body)
                .into_any();
            (root, popup)
        } else {
            let at = signal(Point::ZERO);
            let show = move || {
                if let Some(load) = &self.load {
                    let actions = load();
                    if actions.is_empty() {
                        return false;
                    }
                    items.set(actions);
                }
                open.set(true);
                true
            };
            let press = show.clone();
            let root = root.on_pointer_down(move |event| {
                at.set(event.position);
                if event.button == PointerButton::Secondary && press() {
                    event.stop_propagation();
                }
            });
            let root = if is_touch() {
                long_press(root, self.hold, move || {
                    if !open.get_untracked() && show() {
                        haptic::long_press();
                    }
                })
            } else {
                root
            };
            let popup = AnchoredOverlay::at(at)
                .popup(open, Material::SeaGlass, |layer| layer, floating_menu, body)
                .into_any();
            (root, popup)
        };
        self.style.apply(root).child(popup).build(cx);
    }
}

#[component]
pub fn select<T: Clone + PartialEq + 'static>(
    value: Signal<T>,
    options: impl IntoIterator<Item = (T, String)>,
) -> ContextMenu {
    let options: Rc<[(T, String)]> = options.into_iter().collect();
    let labels = options.clone();
    let current = move || {
        let chosen = value.get();
        labels
            .iter()
            .find(|(option, _)| *option == chosen)
            .map_or_default(|(_, label)| label.clone())
    };
    let items = options.iter().cloned().map(move |(option, label)| {
        MenuItem::callback(label, move || {
            value.set_if_changed(option.clone());
        })
    });
    let spoken = current.clone();
    let label = view! {
        <div flex flex_1 items_center justify_between gap=Space::X2>
            <text body primary no_wrap>{current}</text>
            {Icon::new(IconName::ChevronDown, Ink::Muted).size(ICON_SIZE_SMALL)}
        </div>
    };
    let mut menu = context_menu(label, items).dropdown();
    menu.role = AccessRole::ComboBox;
    menu.root = focus_ring(menu.root)
        .access_value(spoken)
        .flex()
        .items_center()
        .px(Space::X3)
        .h(GROUP_HEIGHT)
        .touch(|style| style.h(CONTROL_HEIGHT_LARGE))
        .min_w(120.0)
        .border(1.0)
        .border_color(Ink::Border)
        .rounded(Radius::Control)
        .bg(Ground::Elevated)
        .hover(|style| style.bg(Ground::SurfaceHover));
    menu
}
