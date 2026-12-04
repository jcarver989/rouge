use crate::tokens::{COUNT_HEIGHT, Radius, Space, TINT_ALPHA, UNREAD_DOT_SIZE};
use crate::typography::UiStyles;
use rouge_core::access;
use rouge_core::{Div, IntoProp, Role, Styled, Theme, component, div, text, view};
use rouge_theme::NoticeTone;
use std::rc::Rc;

#[component]
pub fn badge(#[prop(into)] children: String, tone: NoticeTone) -> Div {
    let theme = Theme::current();
    let ink = move || Theme::notice_style(tone).foreground;
    view! {
        <div flex flex_none items_center gap=Space::X1 h=20.0 px=Space::X2 rounded=Radius::Full text_color=ink
             bg={move || theme.resolve(ink()).with_alpha(TINT_ALPHA)}>
            <div flex_none size=4.0 rounded=Radius::Full bg=ink/>
            <text caption no_wrap weight=500.0>{children}</text>
        </div>
    }
}

#[component]
pub fn unread_dot() -> Div {
    view! {
        <div flex_none size=UNREAD_DOT_SIZE rounded=Radius::Full bg=Role::Accent
             role=access::Role::Image access_label="Unread"/>
    }
}

#[component]
pub fn count_badge<T>(count: impl IntoProp<usize, T>, #[prop(default)] quiet: bool) -> Div {
    let count = Rc::new(count.into_prop());
    let empty = count.clone();
    let (fill, ink) = if quiet {
        (Role::SurfaceSelected, Role::TextSecondary)
    } else {
        (Role::Accent, Role::AccentForeground)
    };
    view! {
        <div flex flex_none items_center justify_center min_w=COUNT_HEIGHT h=COUNT_HEIGHT px=Space::X1
             rounded=Radius::Full bg=fill text_color=ink
             when=(move || empty.get() == 0, Styled::invisible)>
            <text caption no_wrap weight=600.0>{move || count_label(count.get())}</text>
        </div>
    }
}

fn count_label(count: usize) -> String {
    if count > MAX_COUNT {
        format!("{MAX_COUNT}+")
    } else {
        count.to_string()
    }
}

const MAX_COUNT: usize = 99;
