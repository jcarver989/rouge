use crate::support::{noted, page, section};
use rouge::core::{Color, Fill, Ink, Rgba, Role, Styled, Theme, UiPalette, View, div, text, view};
use rouge::widgets::tokens::{BAR_HEIGHT, ROW_HEIGHT, Radius, Space};
use rouge::widgets::{
    ButtonVariant, ControlState, FontRole, InteractionState, NoticeTone, SelectionState, UiStyles,
};
use rouge_stories::{Controls, Stories};

const SWATCH: f32 = BAR_HEIGHT;
const CHIP: f32 = 132.0;
const SURFACES: &str = "Surfaces";
const TEXT: &str = "Text";
const LINES: &str = "Lines";
const ACCENT: &str = "Accent";
const STATUS: &str = "Status";
const GROUPS: [&str; 5] = [SURFACES, TEXT, LINES, ACCENT, STATUS];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Color/Roles", roles)
        .story("Foundations/Color/Semantic styles", semantic_styles)
}

fn roles(_: Controls) -> impl View {
    let groups = GROUPS.map(|group| {
        let mut rows = Vec::new();
        UiPalette::ROLES.map(|role| {
            if described(role).0 == group {
                rows.push(role_row(role));
            }
        });
        section(Space::X2, group).child(div().flex().col().children(rows))
    });
    let note = "Every role of the palette, resolved from the current theme. The ratio is the contrast against what the role is drawn on.";
    page(noted(Space::X8, note).children(groups))
}

fn role_row(role: Role) -> impl View {
    let theme = Theme::current();
    let (group, usage, paired) = described(role);
    let against = (group != SURFACES).then(|| paired.unwrap_or(Role::Canvas));
    let name = format!("{role:?}");
    let slug = name.to_lowercase();
    let color = move |role: Role| move || *theme.get().get(role);
    let swatch = match paired {
        Some(behind) => view! {
            <div flex items_center justify_center size=SWATCH flex_none rounded=Radius::Control bg={color(behind)}>
                <text label text_color={color(role)}>"Aa"</text>
            </div>
        },
        None => view! {
            <div size=SWATCH flex_none rounded=Radius::Control bg={color(role)} border=1.0
                 border_color=Ink::BorderSubtle/>
        },
    };
    view! {
        <div flex items_center gap=Space::X3 py=Space::X2 border_t=1.0 border_color=Ink::BorderSubtle
             test_id={format!("role-{slug}")}>
            {swatch}
            <div flex col flex_1 min_w=0.0>
                <text small primary font=FontRole::Code truncate test_id={format!("role-{slug}-name")}>{name}</text>
                <text small muted>{usage}</text>
            </div>
            <div flex col items_end flex_none>
                <text small secondary font=FontRole::Code no_wrap>{move || hex(*theme.get().get(role))}</text>
                <text caption muted no_wrap>
                    {move || against.map_or_default(|against| contrast(theme, role, against))}
                </text>
            </div>
        </div>
    }
}

fn semantic_styles(_: Controls) -> impl View {
    let controls = ButtonVariant::ALL.map(|variant| {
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
    let selections = SelectionState::ALL.map(|state| {
        let style = Theme::selection_style(state);
        chip(
            format!("{state:?}"),
            style.foreground,
            style.background,
            style.emphasized,
        )
    });
    let notices = NoticeTone::ALL.map(|tone| {
        let style = Theme::notice_style(tone);
        let weight = if style.emphasized { 600.0 } else { 400.0 };
        view! {
            <div flex items_center gap=Space::X2 h=ROW_HEIGHT>
                <text body weight=weight text_color=style.foreground>{format!("{tone:?}")}</text>
                <text caption muted>{ink_name(style.foreground)}</text>
            </div>
        }
    });
    let note = "The roles that a widget picks for each variant and state. A bold label is emphasized. Disabled keeps the roles of rest; the widget fades it to DISABLED_OPACITY.";
    let selections = div().flex().flex_wrap().gap(Space::X2).children(selections);
    page(
        noted(Space::X8, note)
            .child(section(Space::X4, "control_style").children(controls))
            .child(section(Space::X4, "selection_style").child(selections))
            .child(section(Space::X2, "notice_style").child(div().flex().col().children(notices))),
    )
}

fn chip(name: String, foreground: Ink, background: Option<Fill>, emphasized: bool) -> impl View {
    let weight = if emphasized { 600.0 } else { 500.0 };
    let behind = background.map_or_else(
        || "no fill".to_owned(),
        |fill| format!("on {}", fill_name(fill)),
    );
    view! {
        <div flex col gap=Space::X1 w=CHIP>
            <div flex items_center h=ROW_HEIGHT px=Space::X3 rounded=Radius::Control border=1.0
                 border_color=Ink::BorderSubtle bg=background.unwrap_or_default()>
                <text label weight=weight text_color=foreground no_wrap>{name}</text>
            </div>
            <div flex col>
                <text caption muted truncate>{ink_name(foreground)}</text>
                <text caption muted truncate>{behind}</text>
            </div>
        </div>
    }
}

fn described(role: Role) -> (&'static str, &'static str, Option<Role>) {
    match role {
        Role::Canvas => (SURFACES, "Shore: the page behind everything", None),
        Role::Surface => (SURFACES, "Cards and sheets", None),
        Role::SurfaceHover => (SURFACES, "A row under the pointer", None),
        Role::SurfaceSelected => (SURFACES, "A selected row, skeletons", None),
        Role::Chrome => (SURFACES, "Sidebars, wells and code", None),
        Role::Elevated => (SURFACES, "Foam: cards, dialogs and secondary buttons", None),
        Role::Input => (SURFACES, "The well of a text field", None),
        Role::Sunken => (SURFACES, "Wells and tracks", None),
        Role::Scrim => (SURFACES, "Deep water over the page behind a modal", None),
        Role::Glass => (
            SURFACES,
            "What sea glass, mist and dew are mixed from",
            None,
        ),
        Role::Deep => (SURFACES, "The darkest water, mixed into every shadow", None),
        Role::Text => (TEXT, "Primary text and icons", None),
        Role::TextSecondary => (TEXT, "Body copy and notes", None),
        Role::TextMuted => (TEXT, "Hints and placeholders", None),
        Role::Border => (LINES, "The edges of controls", None),
        Role::BorderSubtle => (LINES, "Dividers between rows", None),
        Role::Accent => (ACCENT, "Pigment, focus and selection", None),
        Role::AccentHover => (ACCENT, "The accent under the pointer", None),
        Role::AccentTint => (ACCENT, "Selection and highlighted rows", None),
        Role::AccentForeground => (ACCENT, "Text on the accent", Some(Role::Accent)),
        Role::AccentInk => (ACCENT, "Accent text, icons, rings and thin marks", None),
        Role::Info => (STATUS, "Neutral notices", None),
        Role::Positive => (STATUS, "Success", None),
        Role::Warning => (STATUS, "Caution", None),
        Role::Destructive => (STATUS, "Danger and errors", None),
        Role::DestructiveForeground => (
            STATUS,
            "Text on the destructive color",
            Some(Role::Destructive),
        ),
    }
}

fn contrast(theme: Theme, role: Role, against: Role) -> String {
    let palette = theme.get();
    let behind = palette.get(against).over(palette.canvas);
    let ink = palette.get(role).over(behind);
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
        Fill::Ground(ground) => format!("{ground:?}"),
        Fill::Ink(ink) => ink_name(ink),
        Fill::Inherit => "Inherit".to_owned(),
        Fill::Over(top, under) => format!("{top:?} over {under:?}"),
    }
}

fn ink_name(ink: Ink) -> String {
    match ink {
        Ink::Color(color) => hex(color),
        Ink::Hue(color) => format!("Hue {}", hex(color)),
        named => format!("{named:?}"),
    }
}
