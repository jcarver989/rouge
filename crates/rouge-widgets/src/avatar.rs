use crate::tokens::{
    AVATAR_SIZE_LARGE, AVATAR_SIZE_PROFILE, IDENTITY, ROW_HEIGHT, Radius, TINT_ALPHA,
    UNREAD_DOT_SIZE,
};
use crate::typography::UiStyles;
use crate::util::{TestId, chrome};
use rouge_core::access;
use rouge_core::{
    BuildCx, Color, DelegateStyle, Div, Fill, Fit, ImageSource, IntoProp, Prop, Role, StyleDelta,
    Styled, Text, Theme, View, component, div, image, text, view,
};
use rouge_reactive::{Memo, memo};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Presence {
    #[default]
    Offline,
    Active,
    Away,
    DoNotDisturb,
}

impl Presence {
    pub const fn label(self) -> &'static str {
        match self {
            Presence::Offline => "Offline",
            Presence::Active => "Active",
            Presence::Away => "Away",
            Presence::DoNotDisturb => "Do not disturb",
        }
    }
}

pub struct Avatar {
    name: String,
    image: Option<Prop<ImageSource>>,
    identity: Option<String>,
    presence: Option<Prop<Presence>>,
    ring: Role,
    size: f32,
    ringed: bool,
    test_id: Option<String>,
    style: StyleDelta,
}

#[component]
pub fn avatar(#[prop(into)] name: String) -> Avatar {
    Avatar {
        name,
        image: None,
        identity: None,
        presence: None,
        ring: Role::Canvas,
        size: ROW_HEIGHT,
        ringed: false,
        test_id: None,
        style: StyleDelta::default(),
    }
}

impl Avatar {
    pub fn image<T>(mut self, source: impl IntoProp<ImageSource, T>) -> Self {
        self.image = Some(source.into_prop());
        self
    }

    pub fn avatar_size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn identity(mut self, id: impl Into<String>) -> Self {
        self.identity = Some(id.into());
        self
    }

    pub fn presence<T>(mut self, presence: impl IntoProp<Presence, T>) -> Self {
        self.presence = Some(presence.into_prop());
        self
    }

    pub fn ring(mut self, ring: Role) -> Self {
        self.ring = ring;
        self
    }
}

chrome!(Avatar);

impl View for Avatar {
    fn build(self, cx: &mut BuildCx<'_>) {
        let theme = Theme::current();
        let ink = match self.identity {
            Some(id) => identity_color(id),
            None => theme.color(Role::Accent),
        };
        let size = self.size;
        let face = match self.image {
            Some(source) => view! {
                <image source=source fit=Fit::Cover size_full rounded=Radius::Full/>
            }
            .into_any(),
            None => initials_text(&self.name, size).into_any(),
        };
        let presence = self.presence.map(|presence| memo(move || presence.get()));
        let name = self.name.clone();
        let label = move || match presence {
            Some(presence) if presence.get() != Presence::Offline => {
                format!("{name}, {}", presence.get().label())
            }
            _ => name.clone(),
        };
        let dot = presence
            .map(|presence| presence_dot(presence, self.ring, self.test_id.part("presence")));
        let disc = view! {
            <disc size=size ringed=self.ringed ring=self.ring text_color={move || ink.get()}
                 bg={move || ink.get().with_alpha(TINT_ALPHA).over(theme.get().canvas)}>
                {face}
            </disc>
        };
        let root = view! {
            <div relative flex_none size=size role=access::Role::Image access_label=label
                 test_id?=self.test_id>
                {disc}
                {dot}
            </div>
        };
        self.style.apply(root).build(cx);
    }
}

pub fn identity_color(id: impl AsRef<str>) -> Memo<Color> {
    let theme = Theme::current();
    let slot = id.as_ref().bytes().fold(0usize, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(usize::from(byte))
    });
    let swatch = IDENTITY[slot % IDENTITY.len()];
    memo(move || {
        let canvas = theme.get().canvas;
        let dark = canvas.r + canvas.g + canvas.b < 1.5;
        Color::from(if dark { swatch.dark } else { swatch.light })
    })
}

pub fn format_names<T: AsRef<str>>(names: impl IntoIterator<Item = T>) -> String {
    let names: Vec<T> = names.into_iter().collect();
    let name = |index: usize| names[index].as_ref();
    match names.len() {
        0 => String::new(),
        1 => name(0).to_owned(),
        2 => format!("{} and {}", name(0), name(1)),
        3 => format!("{}, {}, and {}", name(0), name(1), name(2)),
        count => format!("{}, {}, and {} others", name(0), name(1), count - 2),
    }
}

fn initials_text(name: &str, size: f32) -> Text {
    let letters = if size < ROW_HEIGHT { 1 } else { 2 };
    let initials = text(initials(name, letters)).no_wrap().access_hidden(true);
    if size >= AVATAR_SIZE_PROFILE {
        initials.heading()
    } else if size >= AVATAR_SIZE_LARGE {
        initials.body_strong().font_weight(600.0)
    } else {
        initials.caption().font_weight(600.0)
    }
}

fn presence_dot(presence: Memo<Presence>, ring: Role, test_id: Option<String>) -> Div {
    let fill = move || match presence.get() {
        Presence::Active => Fill::Role(Role::Positive),
        Presence::DoNotDisturb => Fill::Role(Role::Destructive),
        Presence::Away | Presence::Offline => Fill::Color(Color::TRANSPARENT),
    };
    view! {
        <div absolute right=-RING bottom=-RING size={UNREAD_DOT_SIZE + 2.0 * RING} rounded=Radius::Full
             flex items_center justify_center bg=ring pass_through test_id?=test_id
             opacity={move || if presence.get() == Presence::Offline { 0.0 } else { 1.0 }}>
            <div flex_none size=UNREAD_DOT_SIZE rounded=Radius::Full bg=fill
                 border={move || if presence.get() == Presence::Away { AWAY_EDGE } else { 0.0 }}
                 border_color=Role::TextMuted/>
        </div>
    }
}

#[component]
fn disc(size: f32, ringed: bool, ring: Role) -> Div {
    view! {
        <div flex flex_none items_center justify_center size=size rounded=Radius::Full overflow_hidden
             when:border=(ringed, RING) border_color=ring/>
    }
}

fn initials(name: &str, letters: usize) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(letters)
        .flat_map(char::to_uppercase)
        .collect()
}

pub struct AvatarGroup {
    avatars: Vec<Avatar>,
    max: usize,
    ring: Role,
    test_id: Option<String>,
    style: StyleDelta,
}

#[component]
pub fn avatar_group(avatars: impl IntoIterator<Item = Avatar>) -> AvatarGroup {
    AvatarGroup {
        avatars: avatars.into_iter().collect(),
        max: 4,
        ring: Role::Canvas,
        test_id: None,
        style: StyleDelta::default(),
    }
}

impl AvatarGroup {
    pub fn max(mut self, max: usize) -> Self {
        self.max = max.max(1);
        self
    }

    pub fn ring(mut self, ring: Role) -> Self {
        self.ring = ring;
        self
    }
}

chrome!(AvatarGroup);

impl View for AvatarGroup {
    fn build(self, cx: &mut BuildCx<'_>) {
        let hidden = self.avatars.len().saturating_sub(self.max);
        let size = self.avatars.first().map_or(ROW_HEIGHT, |first| first.size);
        let overflow_id = self.test_id.part("overflow");
        let ring = self.ring;
        let overflow = (hidden > 0).then(|| {
            view! {
                <disc size=size ringed=true ring=ring ml=OVERLAP bg=Role::Chrome text_color=Role::TextSecondary
                     test_id?=overflow_id>
                    <text caption weight=600.0 no_wrap>{format!("+{hidden}")}</text>
                </disc>
            }
        });
        let shown =
            self.avatars
                .into_iter()
                .take(self.max)
                .enumerate()
                .map(move |(index, mut avatar)| {
                    avatar.ringed = true;
                    avatar.ring = ring;
                    if index > 0 {
                        avatar.ml(OVERLAP)
                    } else {
                        avatar
                    }
                });
        let root = view! {
            <div flex flex_none items_center border_color=Color::TRANSPARENT test_id?=self.test_id>
                {..shown}
                {overflow}
            </div>
        };
        self.style.apply(root).build(cx);
    }
}

const RING: f32 = 2.0;
const AWAY_EDGE: f32 = 1.5;
const OVERLAP: f32 = -4.0;
