use crate::support::page;
use rouge::core::{Color, Fill, Rgba, Role, Styled, Theme, UiPalette, View, div, text, view};
use rouge::widgets::tokens::{BAR_HEIGHT, ROW_HEIGHT, Radius, Space};
use rouge::widgets::{
    ButtonVariant, ControlState, FontRole, Icon, IconName, InteractionState, NoticeTone,
    SelectionState, UiStyles,
};
use rouge_stories::{Controls, Stories};

const SWATCH: f32 = BAR_HEIGHT;
const CHIP: f32 = 132.0;
const VARIANTS: [ButtonVariant; 4] = [
    ButtonVariant::Primary,
    ButtonVariant::Secondary,
    ButtonVariant::Ghost,
    ButtonVariant::Destructive,
];
const GROUPS: [Group; 5] = [
    Group::Surfaces,
    Group::Text,
    Group::Lines,
    Group::Accent,
    Group::Status,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Group {
    Surfaces,
    Text,
    Lines,
    Accent,
    Status,
}

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Color/Roles", roles)
        .story("Foundations/Color/Semantic styles", semantic_styles)
}

fn roles(_: Controls) -> impl View {
    let every = every_role();
    let groups = GROUPS.map(|group| {
        let rows: Vec<_> = every
            .iter()
            .copied()
            .filter(|role| group_of(*role) == group)
            .map(role_row)
            .collect();
        view! {
            <div flex col>
                <div pb=Space::X2><text title primary>{format!("{group:?}")}</text></div>
                {..rows}
            </div>
        }
    });
    page(view! {
        <div flex col gap=Space::X8>
            <text small secondary>
                "Every role of the palette, resolved from the current theme. The ratio is the contrast against what the role is drawn on."
            </text>
            {..groups}
        </div>
    })
}

fn role_row(role: Role) -> impl View {
    let theme = Theme::current();
    let name = format!("{role:?}");
    let slug = name.to_lowercase();
    let swatch = match paired(role) {
        Some(behind) => view! {
            <div flex items_center justify_center size=SWATCH flex_none rounded=Radius::Control bg=behind>
                <text label text_color=role>"Aa"</text>
            </div>
        },
        None => view! {
            <div size=SWATCH flex_none rounded=Radius::Control bg=role border=1.0 border_color=Role::BorderSubtle/>
        },
    };
    view! {
        <div flex items_center gap=Space::X3 py=Space::X2 border_t=1.0 border_color=Role::BorderSubtle
             test_id={format!("role-{slug}")}>
            {swatch}
            <div flex col flex_1 min_w=0.0>
                <text small primary font=FontRole::Code truncate test_id={format!("role-{slug}-name")}>{name}</text>
                <text small muted>{usage(role)}</text>
            </div>
            <div flex col items_end flex_none>
                <text small secondary font=FontRole::Code no_wrap>{move || hex(theme.resolve(Fill::Role(role)))}</text>
                <text caption muted no_wrap>{move || contrast(theme, role)}</text>
            </div>
        </div>
    }
}

fn semantic_styles(_: Controls) -> impl View {
    let controls = VARIANTS.map(|variant| {
        let states = [
            ("Rest", ControlState::new(InteractionState::Rest)),
            ("Hovered", ControlState::new(InteractionState::Hovered)),
            ("Disabled", ControlState::new(InteractionState::Disabled)),
            (
                "Selected",
                ControlState::new(InteractionState::Rest).selected(true),
            ),
        ]
        .map(|(name, state)| {
            let style = Theme::control_style(variant, state);
            chip(
                name.to_owned(),
                style.foreground,
                style.background,
                style.emphasized,
            )
        });
        view! {
            <div flex col gap=Space::X2>
                <text label secondary>{format!("{variant:?}")}</text>
                <div flex flex_wrap gap=Space::X2>{..states}</div>
            </div>
        }
    });
    let selections = [
        SelectionState::None,
        SelectionState::Selected,
        SelectionState::Focused,
        SelectionState::Disabled,
    ]
    .map(|state| {
        let style = Theme::selection_style(state);
        chip(
            format!("{state:?}"),
            style.foreground,
            style.background,
            style.emphasized,
        )
    });
    let notices = [
        NoticeTone::Neutral,
        NoticeTone::Info,
        NoticeTone::Positive,
        NoticeTone::Warning,
        NoticeTone::Error,
    ]
    .map(|tone| {
        let style = Theme::notice_style(tone);
        let weight = if style.emphasized { 600.0 } else { 400.0 };
        view! {
            <div flex items_center gap=Space::X2 h=ROW_HEIGHT>
                {Icon::new(notice_icon(tone), style.foreground)}
                <text body weight=weight text_color=style.foreground>{format!("{tone:?}")}</text>
                <text caption muted>{fill_name(style.foreground)}</text>
            </div>
        }
    });
    page(view! {
        <div flex col gap=Space::X8>
            <text small secondary>
                "The roles that a widget picks for each variant and state. A bold label is emphasized. Disabled keeps the roles of rest; the widget fades it to DISABLED_OPACITY."
            </text>
            <div flex col gap=Space::X4>
                <text title primary>"control_style"</text>
                {..controls}
            </div>
            <div flex col gap=Space::X4>
                <text title primary>"selection_style"</text>
                <div flex flex_wrap gap=Space::X2>{..selections}</div>
            </div>
            <div flex col gap=Space::X2>
                <text title primary>"notice_style"</text>
                <div flex col>{..notices}</div>
            </div>
        </div>
    })
}

fn chip(name: String, foreground: Fill, background: Option<Fill>, emphasized: bool) -> impl View {
    let weight = if emphasized { 600.0 } else { 500.0 };
    let behind = background.map_or_else(
        || "no fill".to_owned(),
        |fill| format!("on {}", fill_name(fill)),
    );
    view! {
        <div flex col gap=Space::X1 w=CHIP>
            <div flex items_center h=ROW_HEIGHT px=Space::X3 rounded=Radius::Control border=1.0
                 border_color=Role::BorderSubtle bg=background.unwrap_or_default()>
                <text label weight=weight text_color=foreground no_wrap>{name}</text>
            </div>
            <div flex col>
                <text caption muted truncate>{fill_name(foreground)}</text>
                <text caption muted truncate>{behind}</text>
            </div>
        </div>
    }
}

fn every_role() -> Vec<Role> {
    let mut roles = Vec::new();
    UiPalette::ROLES.map(|role| roles.push(role));
    roles
}

fn group_of(role: Role) -> Group {
    match role {
        Role::Canvas
        | Role::Surface
        | Role::SurfaceHover
        | Role::SurfaceSelected
        | Role::Chrome
        | Role::Elevated
        | Role::Input
        | Role::Sunken
        | Role::Scrim
        | Role::Glass
        | Role::Deep => Group::Surfaces,
        Role::Text | Role::TextSecondary | Role::TextMuted => Group::Text,
        Role::Border | Role::BorderSubtle => Group::Lines,
        Role::Accent | Role::AccentHover | Role::AccentTint | Role::AccentForeground => {
            Group::Accent
        }
        Role::Info
        | Role::Positive
        | Role::Warning
        | Role::Destructive
        | Role::DestructiveForeground => Group::Status,
    }
}

fn usage(role: Role) -> &'static str {
    match role {
        Role::Canvas => "Shore: the page behind everything",
        Role::Surface => "Cards and sheets",
        Role::SurfaceHover => "A row under the pointer",
        Role::SurfaceSelected => "A selected row, skeletons",
        Role::Chrome => "Sidebars, wells and code",
        Role::Elevated => "Foam: cards, dialogs and secondary buttons",
        Role::Input => "The well of a text field",
        Role::Sunken => "Wells and tracks",
        Role::Scrim => "Deep water over the page behind a modal",
        Role::Glass => "What sea glass, mist and dew are mixed from",
        Role::Deep => "The darkest water, mixed into every shadow",
        Role::Text => "Primary text and icons",
        Role::TextSecondary => "Body copy and notes",
        Role::TextMuted => "Hints and placeholders",
        Role::Border => "The edges of controls",
        Role::BorderSubtle => "Dividers between rows",
        Role::Accent => "Pigment, focus and selection",
        Role::AccentHover => "The accent under the pointer",
        Role::AccentTint => "Selection and highlighted rows",
        Role::AccentForeground => "Text on the accent",
        Role::Info => "Neutral notices",
        Role::Positive => "Success",
        Role::Warning => "Caution",
        Role::Destructive => "Danger and errors",
        Role::DestructiveForeground => "Text on the destructive color",
    }
}

fn paired(role: Role) -> Option<Role> {
    match role {
        Role::AccentForeground => Some(Role::Accent),
        Role::DestructiveForeground => Some(Role::Destructive),
        _ => None,
    }
}

fn measured_against(role: Role) -> Option<Role> {
    match group_of(role) {
        Group::Surfaces => None,
        Group::Text | Group::Lines | Group::Accent | Group::Status => {
            Some(paired(role).unwrap_or(Role::Canvas))
        }
    }
}

fn contrast(theme: Theme, role: Role) -> String {
    let Some(against) = measured_against(role) else {
        return String::new();
    };
    let canvas = theme.resolve(Fill::Role(Role::Canvas));
    let behind = theme.resolve(Fill::Role(against)).over(canvas);
    let ink = theme.resolve(Fill::Role(role)).over(behind);
    let ratio = Rgba::from(ink).contrast(behind.into());
    format!("{ratio:.1}:1")
}

fn hex(color: Color) -> String {
    let Rgba { r, g, b, a } = color.into();
    if a == u8::MAX {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    }
}

fn fill_name(fill: Fill) -> String {
    match fill {
        Fill::Role(role) => format!("{role:?}"),
        Fill::Color(color) => hex(color),
        Fill::Over(top, under) => format!("{top:?} over {under:?}"),
    }
}

fn notice_icon(tone: NoticeTone) -> IconName {
    match tone {
        NoticeTone::Neutral => IconName::Bell,
        NoticeTone::Info => IconName::Info,
        NoticeTone::Positive => IconName::CircleCheck,
        NoticeTone::Warning => IconName::TriangleAlert,
        NoticeTone::Error => IconName::CircleX,
    }
}
