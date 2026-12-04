#[cfg(not(target_arch = "wasm32"))]
#[path = "shared/camera.rs"]
mod camera;

use rouge::AppError;
use rouge::core::ImageError;
use rouge::markdown::MarkdownDocument;
use rouge::prelude::*;
use rouge::widgets::tokens::{
    HEADER_HEIGHT, ICON_BUTTON_SIZE, PANEL_GUTTER, Radius, Space, THUMBNAIL_SIZE, TINT_ALPHA,
};
use rouge::widgets::{
    Avatar, Delivery, FadeEdge, IconName, MessageMark, PickerItem, Presence, Trigger, UiStyles,
    avatar, avatar_group, channel_header, channel_row, chip, composer, date_divider, emoji_picker,
    file_card, icon_button, lightbox, markdown, message_actions, message_row, reactions,
    row_action, scroll_edge, search_field, section_header, thread_summary, thumbnail, transcript,
    typing_indicator, unread_divider,
};

#[cfg(not(target_arch = "wasm32"))]
use camera::{Camera, CameraError};
#[cfg(not(target_arch = "wasm32"))]
use rouge::widgets::testing::component_test;
#[cfg(not(target_arch = "wasm32"))]
use std::env::args;
use thiserror::Error;

#[derive(Debug, Error)]
enum ChatError {
    #[error(transparent)]
    App(#[from] AppError),
    #[cfg(not(target_arch = "wasm32"))]
    #[error(transparent)]
    Snapshot(#[from] CameraError),
}

fn main() -> Result<(), ChatError> {
    #[cfg(not(target_arch = "wasm32"))]
    if args().nth(1).as_deref() == Some("--snapshot") {
        return Ok(snapshot(&args().nth(2).unwrap_or_else(|| ".".into()))?);
    }
    let options = WindowOptions::default()
        .title("Rouge • Chat")
        .size(WIDTH, HEIGHT);
    Ok(App::new().window(options, chat).run()?)
}

#[cfg(not(target_arch = "wasm32"))]
fn snapshot(dir: &str) -> Result<(), CameraError> {
    for (name, palette) in [
        ("chat-light", UiPalette::light()),
        ("chat-dark", UiPalette::dark()),
    ] {
        let _entered = Runtime::new().enter();
        let ui = component_test()
            .size(WIDTH, HEIGHT)
            .scale(2.0)
            .palette(palette)
            .build(chat);
        let mut camera = Camera { ui, dir };
        camera.shot(name)?;
    }
    Ok(())
}

const WIDTH: f32 = 1280.0;
const HEIGHT: f32 = 860.0;

#[derive(Clone, Copy, PartialEq)]
struct Person {
    id: &'static str,
    name: &'static str,
    presence: Presence,
}

const MAYA: Person = person("maya", "Maya Okafor", Presence::Active);
const DAN: Person = person("dan", "Dan Reyes", Presence::Away);
const PRIYA: Person = person("priya", "Priya Nair", Presence::Active);
const TOM: Person = person("tom", "Tom Lindqvist", Presence::DoNotDisturb);
const SANA: Person = person("sana", "Sana Haddad", Presence::Active);
const LEO: Person = person("leo", "Leo Park", Presence::Offline);
const YOU: Person = person("you", "You", Presence::Active);
const PEOPLE: [Person; 6] = [MAYA, DAN, PRIYA, TOM, SANA, LEO];

const fn person(id: &'static str, name: &'static str, presence: Presence) -> Person {
    Person { id, name, presence }
}

impl Person {
    fn avatar(self) -> Avatar {
        avatar(self.name.to_owned()).identity(self.id)
    }
}

#[derive(Clone, PartialEq)]
struct Reaction {
    emoji: String,
    count: usize,
    mine: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Extra {
    Nothing,
    Screens,
    Patch,
}

#[derive(Clone)]
struct Post {
    author: Person,
    time: &'static str,
    body: String,
    grouped: bool,
    extra: Extra,
    replies: usize,
    reactions: Signal<Vec<Reaction>>,
    delivery: Signal<Delivery>,
}

#[derive(Clone)]
enum Row {
    Day(&'static str),
    Unread,
    Post(Post),
}

#[derive(Clone, Copy)]
struct Room {
    feed: KeyedList<u64, (u64, Row)>,
    thread_open: Signal<bool>,
    preview: Signal<Option<ImageSource>>,
    screens: Signal<Vec<ImageSource>>,
}

fn chat() -> impl View {
    let room = Room {
        feed: keyed_list(|(id, _): &(u64, Row)| *id),
        thread_open: signal(true),
        preview: signal(None),
        screens: signal(screens()),
    };
    room.feed.extend(
        history()
            .into_iter()
            .enumerate()
            .map(|(id, row)| (id as u64, row)),
    );
    view! {
        <div size_full flex bg=Role::Canvas>
            {sidebar()}
            {feed(room)}
            <show when={move || room.thread_open.get()}>{thread(room)}</show>
            <lightbox shown=room.preview/>
        </div>
    }
}

fn sidebar() -> impl View {
    let (channels_open, people_open) = (signal(true), signal(true));
    let selected = signal("design-system");
    let query = signal(String::new());
    let open = move |id: &'static str| (move || selected.get() == id, move || selected.set(id));
    let channels = move || {
        let rows = [
            ("general", IconName::Hash, 0usize, false, false),
            ("design-system", IconName::Hash, 0, false, false),
            ("eng-render", IconName::Hash, 3, false, false),
            ("releases", IconName::Hash, 0, true, false),
            ("leadership", IconName::Lock, 0, false, false),
            ("random", IconName::Hash, 0, false, true),
        ]
        .map(|(name, icon, mentions, unread, muted)| {
            let (selected, on_click) = open(name);
            view! { <channel_row name icon mentions unread muted=muted selected on_click/> }
        });
        view! { <div flex col gap=2.0>{..rows}</div> }
    };
    let people = move || {
        let rows = [
            (MAYA, false, 0usize),
            (DAN, true, 0),
            (PRIYA, false, 1),
            (TOM, false, 0),
        ]
        .map(|(someone, draft, mentions)| {
            let (selected, on_click) = open(someone.id);
            view! {
                <channel_row name=someone.name avatar={someone.avatar().presence(someone.presence)}
                     draft=draft mentions selected on_click/>
            }
        });
        view! { <div flex col gap=2.0>{..rows}</div> }
    };
    view! {
        <div flex col flex_none w=272.0 bg=Role::Chrome>
            <div flex items_center gap=Space::X2 h=HEADER_HEIGHT pl=PANEL_GUTTER pr=Space::X3>
                <div flex items_center justify_center size=ICON_BUTTON_SIZE rounded=Radius::Inner
                     bg={move || Theme::current().get().accent.with_alpha(TINT_ALPHA)}>
                    <text label accent>"N"</text>
                </div>
                <text title primary flex_1>"Northwind"</text>
                {icon_button(IconName::SquarePen, "New message".to_owned())}
            </div>
            <div px=Space::X2 pb=Space::X2>
                <search_field value=query placeholder="Jump to…"/>
            </div>
            <div flex col flex_1 min_h=0.0 gap=2.0 px=Space::X2>
                <channel_row name="Threads" icon=IconName::MessageSquareText unread=true/>
                <channel_row name="Mentions" icon=IconName::AtSign mentions=2usize/>
                <channel_row name="Saved" icon=IconName::Bookmark/>
                {section_header("Channels".to_owned()).expanded(channels_open).on_toggle(move || channels_open.toggle())
                    .action(icon_button(IconName::Plus, "Add a channel".to_owned()))}
                <show when={move || channels_open.get()} children=channels/>
                {section_header("Direct messages".to_owned()).expanded(people_open).on_toggle(move || people_open.toggle())
                    .action(icon_button(IconName::Plus, "New message".to_owned()))}
                <show when={move || people_open.get()} children=people/>
            </div>
            <div flex items_center gap=Space::X2 px=Space::X3 py=Space::X2 border_t=1.0 border_color=Role::BorderSubtle>
                {YOU.avatar().presence(Presence::Active).ring(Role::Chrome)}
                <div flex col flex_1 min_w=0.0>
                    <text body_strong primary>"You"</text>
                    <text caption muted>"Active"</text>
                </div>
                {icon_button(IconName::Settings, "Settings".to_owned())}
            </div>
        </div>
    }
}

fn feed(room: Room) -> impl View {
    let draft = signal(String::new());
    let picking = signal(false);
    let send = move |said: String| {
        let id = room.feed.len() as u64 + 1000;
        room.feed.push((id, Row::Post(post(YOU, "now", &said))));
    };
    let members = avatar_group(PEOPLE.map(Person::avatar))
        .max(3)
        .ring(Role::Elevated);
    let actions = vec![
        icon_button(IconName::Search, "Search".to_owned()).into_any(),
        icon_button(IconName::Pin, "Pinned".to_owned()).into_any(),
        icon_button(IconName::PanelRight, "Thread".to_owned())
            .selected(move || room.thread_open.get())
            .on_click(move || room.thread_open.toggle())
            .into_any(),
    ];
    let header = view! {
        <channel_header title="design-system" icon=IconName::Hash topic="Tokens, widgets and the gallery"
             members={members.into_any()} actions/>
    };
    let emoji = popover(
        picking,
        icon_button(IconName::Smile, "Emoji".to_owned()),
        move || {
            let pick = move |picked: String| {
                draft.update(|draft| draft.push_str(&picked));
                picking.set(false);
            };
            view! { <emoji_picker on_pick=pick frequent={vec!["thumbsup", "tada", "eyes", "fire"]} w=300.0/> }
        },
    )
    .placement(Placement::Above);
    let compose = composer(draft)
        .placeholder("Message #design-system")
        .toolbar()
        .completions([people_trigger(), channel_trigger(), Trigger::emoji()])
        .leading(icon_button(IconName::Plus, "Attach".to_owned()))
        .leading(emoji)
        .leading(
            icon_button(IconName::AtSign, "Mention someone".to_owned()).on_click(move || {
                draft.update(|draft| draft.push('@'));
            }),
        )
        .on_send(send);
    view! {
        <div relative flex col flex_1 min_w=0.0>
            <transcript messages=room.feed message={move |(_, row): &(u64, Row)| render(room, row)}
                 flex_1 pt=HEADER_HEIGHT px=Space::X4/>
            {header}
            <div relative px=Space::X6 pb=Space::X3>
                {scroll_edge(FadeEdge::Bottom, 0.0, Space::X6.px()).top(-Space::X6.px())}
                {compose}
                <div px=Space::X3 pt=Space::X1>
                    <typing_indicator people={vec!["Priya".to_owned()]}/>
                </div>
            </div>
        </div>
    }
}

fn render(room: Room, row: &Row) -> AnyView {
    match row {
        Row::Day(label) => date_divider((*label).to_owned()).into_any(),
        Row::Unread => unread_divider().into_any(),
        Row::Post(post) => message(room, post.clone(), false).into_any(),
    }
}

fn message(room: Room, post: Post, compact: bool) -> impl View {
    let body = markdown(MarkdownDocument::parse(&post.body))
        .compact()
        .me(YOU.id.to_owned());
    let mark = if post.body.contains("mention:you") {
        MessageMark::Mention
    } else {
        MessageMark::None
    };
    let reacted = post.reactions;
    let react = move |emoji: String| {
        reacted.update(
            |all| match all.iter_mut().find(|reaction| reaction.emoji == emoji) {
                Some(reaction) => {
                    if reaction.mine {
                        reaction.count -= 1;
                    } else {
                        reaction.count += 1;
                    }
                    reaction.mine = !reaction.mine;
                    all.retain(|reaction| reaction.count > 0);
                }
                None => all.push(Reaction {
                    emoji,
                    count: 1,
                    mine: true,
                }),
            },
        );
    };
    let chips = dynamic(move || {
        let all = reacted.get();
        (!all.is_empty()).then(|| {
            let chips = all.into_iter().map(|reaction| {
                let emoji = reaction.emoji.clone();
                chip(reaction.emoji)
                    .count(reaction.count)
                    .selected(reaction.mine)
                    .on_click(move || react(emoji.clone()))
            });
            view! { <reactions chips on_add={move || react("👍".to_owned())}/> }
        })
    });
    let replying = [
        row_action("Reply in thread", move || room.thread_open.set(true))
            .icon(IconName::MessageCircle),
        row_action("Forward", || {}).icon(IconName::Forward),
        row_action("Save", || {}).icon(IconName::Bookmark),
        row_action("More", || {}).icon(IconName::Ellipsis),
    ];
    let actions = view! {
        <message_actions actions=replying quick={["👍", "🎉", "👀"].map(String::from).into()} on_react=react/>
    };
    let extra = match post.extra {
        Extra::Nothing => None,
        Extra::Screens => Some(screens_row(room).into_any()),
        Extra::Patch => Some(
            view! {
                <file_card icon=IconName::FileDiff name="chat-tokens.patch" detail="Patch · 4.1 KB"
                     on_download={|| {}} mt=Space::X1/>
            }
            .into_any(),
        ),
    };
    let thread = (post.replies > 0).then(|| {
        view! {
            <thread_summary people={[MAYA.avatar(), PRIYA.avatar(), YOU.avatar()]} replies=post.replies
                 last="today at 09:41" on_click={move || room.thread_open.set(true)}/>
        }
        .into_any()
    });
    view! {
        <message_row author=post.author.name time=post.time identity=post.author.id grouped=post.grouped
             compact=compact mark delivery=post.delivery reactions={chips.into_any()}
             actions={actions.into_any()} thread?=thread>
            {body}
            {extra}
        </message_row>
    }
}

fn screens_row(room: Room) -> impl View {
    let shots = room.screens.get_untracked();
    let hidden = shots.len().saturating_sub(3);
    let tiles = shots
        .into_iter()
        .take(3)
        .enumerate()
        .map(move |(index, source)| {
            let opened = source.clone();
            view! {
                <thumbnail source more={if index == 2 { hidden } else { 0 }}
                     name={format!("Screen {}", index + 1)}
                     on_click={move || room.preview.set(Some(opened.clone()))}/>
            }
        });
    view! { <div flex gap=Space::X2 pt=Space::X1>{..tiles}</div> }
}

fn thread(room: Room) -> impl View {
    let draft = signal(String::new());
    let also = signal(false);
    let replies = keyed_list(|(id, _): &(u64, Post)| *id);
    replies.extend(
        [
            post(DAN, "09:14", ASKED),
            post(
                MAYA,
                "09:20",
                "Surface. A panel is in the page's flow, so nothing in it floats.",
            )
            .reacted(&[("👍", 2, true)]),
            post(
                PRIYA,
                "09:31",
                "Agreed, and it keeps glass for the one composer over the feed.",
            ),
            post(YOU, "09:38", "Works for me."),
            post(MAYA, "09:41", "Shipping it that way."),
        ]
        .into_iter()
        .enumerate()
        .map(|(id, post)| (id as u64, post)),
    );
    let send = move |said: String| {
        replies.push((replies.len() as u64, post(YOU, "now", &said)));
    };
    let accessory = view! {
        <div flex items_center gap=Space::X2 px=Space::X3 pt=Space::X2>
            <checkbox checked=also/>
            <text small secondary>"Also send to #design-system"</text>
        </div>
    };
    view! {
        <div flex col flex_none w=336.0 bg=Role::Chrome border_l=1.0 border_color=Role::BorderSubtle>
            <div flex items_center gap=Space::X2 h=HEADER_HEIGHT pl=PANEL_GUTTER pr=Space::X3
                 border_b=1.0 border_color=Role::BorderSubtle>
                <text body_strong primary>"Thread"</text>
                <text small muted flex_1>"# design-system"</text>
                {icon_button(IconName::X, "Close thread".to_owned()).on_click(move || room.thread_open.set(false))}
            </div>
            <transcript messages=replies message={move |(_, post): &(u64, Post)| message(room, post.clone(), true)}
                 flex_1 p=Space::X2/>
            <div p=Space::X2>
                <composer draft=draft material=Material::Surface placeholder="Reply…" accessory=accessory
                     on_send=send/>
            </div>
        </div>
    }
}

fn people_trigger() -> Trigger {
    Trigger::new('@', || {
        PEOPLE
            .iter()
            .map(|someone| {
                PickerItem::new(format!("@{}", someone.name), someone.name)
                    .detail(someone.presence.label())
            })
            .chain([PickerItem::new("@here", "@here")
                .icon(IconName::Users)
                .detail("Everyone online")])
            .collect()
    })
    .empty("Nobody by that name")
}

fn channel_trigger() -> Trigger {
    Trigger::new('#', || {
        [
            ("general", 120),
            ("design-system", 12),
            ("releases", 42),
            ("eng-render", 9),
        ]
        .into_iter()
        .map(|(name, members)| {
            PickerItem::new(format!("#{name}"), name)
                .icon(IconName::Hash)
                .detail(format!("{members} members"))
        })
        .collect()
    })
}

fn post(author: Person, time: &'static str, body: &str) -> Post {
    Post {
        author,
        time,
        body: body.to_owned(),
        grouped: false,
        extra: Extra::Nothing,
        replies: 0,
        reactions: signal(Vec::new()),
        delivery: signal(Delivery::Sent),
    }
}

impl Post {
    fn reacted(self, reactions: &[(&str, usize, bool)]) -> Self {
        let reactions = reactions.iter().map(|&(emoji, count, mine)| Reaction {
            emoji: emoji.to_owned(),
            count,
            mine,
        });
        self.reactions.set(reactions.collect());
        self
    }

    fn extra(mut self, extra: Extra) -> Self {
        self.extra = extra;
        self
    }
}

fn history() -> Vec<Row> {
    let mut asked = post(DAN, "09:14", ASKED);
    asked.replies = 4;
    let mut grouped = post(
        MAYA,
        "16:03",
        "Hover a grouped row to see its timestamp in the gutter.",
    );
    grouped.grouped = true;
    let pending = post(YOU, "11:36", "Looking now.");
    pending.delivery.set(Delivery::Sending);
    vec![
        Row::Day("Yesterday"),
        Row::Post(post(MAYA, "16:02", PUSHED).reacted(&[("👀", 2, false), ("🎉", 4, true)])),
        Row::Post(grouped),
        Row::Day("Today"),
        Row::Post(asked),
        Row::Post(
            post(PRIYA, "10:20", "Screens from the compact layout:")
                .extra(Extra::Screens)
                .reacted(&[("🔥", 3, false)]),
        ),
        Row::Unread,
        Row::Post(post(TOM, "11:32", REVIEW)),
        Row::Post(post(SANA, "11:35", "Here it is.").extra(Extra::Patch)),
        Row::Post(post(LEO, "11:35", "Ship it on Thursday.")),
        Row::Post(pending),
    ]
}

const ASKED: &str = "Does the composer keep `Radius::Floating` when it docks in the thread panel, or drop to `Material::Surface`?";
const PUSHED: &str = "Pushed the first pass of the message row. Grouping kicks in when the same person posts within five minutes.";
const REVIEW: &str = "[@You](mention:you) can you review the token additions before [#releases](mention:releases) cuts 0.10? [@Sana Haddad](mention:sana) has the diff.";

fn screens() -> Vec<ImageSource> {
    [
        (0x7fb7a3, 0x2f6f8f),
        (0xe2b07a, 0xb8527a),
        (0x9aa7d8, 0x5a4fa3),
        (0xc9d27c, 0x4d8a57),
        (0x7fb7a3, 0xb8527a),
    ]
    .into_iter()
    .filter_map(|(from, to)| gradient(from, to).ok().map(ImageSource::Data))
    .collect()
}

fn gradient(from: u32, to: u32) -> Result<ImageData, ImageError> {
    let side = THUMBNAIL_SIZE as u32;
    let channel = |hex: u32, shift: u32| ((hex >> shift) & 0xff) as f32;
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..side {
        for x in 0..side {
            let t = (x + y) as f32 / (2 * side) as f32;
            for shift in [16, 8, 0] {
                pixels.push((channel(from, shift) * (1.0 - t) + channel(to, shift) * t) as u8);
            }
            pixels.push(255);
        }
    }
    ImageData::rgba8(side, side, pixels)
}
