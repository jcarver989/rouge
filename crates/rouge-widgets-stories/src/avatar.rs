use crate::fixtures::{PEOPLE, portrait};
use rouge::core::{Div, Styled, View, div, dynamic, text, view};
use rouge::widgets::tokens::Space;
use rouge::widgets::{Avatar, AvatarSize, Presence, UiStyles, avatar, avatar_group};
use rouge_stories::{Controls, Stories};

const SIZES: [AvatarSize; 5] = [
    AvatarSize::XSmall,
    AvatarSize::Small,
    AvatarSize::Medium,
    AvatarSize::Large,
    AvatarSize::XLarge,
];
const PRESENCES: [Presence; 4] = [
    Presence::Offline,
    Presence::Active,
    Presence::Away,
    Presence::DoNotDisturb,
];
pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Collections/Avatar", playground)
        .states(["size", "presence", "image"])
        .story("Collections/Avatar group", group)
}

fn playground(controls: Controls) -> impl View {
    let name = controls.text("name", "Ines Okafor");
    let size = controls.choice("size", SIZES, AvatarSize::XLarge);
    let presence = controls.choice("presence", PRESENCES, Presence::Active);
    let image = controls.bool("image", false);
    let identity = controls.bool("identity color", true);
    dynamic(move || {
        let name = name.get();
        let face = avatar(name.clone())
            .avatar_size(size.get())
            .presence(move || presence.get())
            .test_id("avatar");
        let face = if identity.get() {
            face.identity(name.to_lowercase())
        } else {
            face
        };
        match portrait(0).filter(|_| image.get()) {
            Some(picture) => face.image(picture),
            None => face,
        }
    })
}

fn group(controls: Controls) -> impl View {
    let count = controls.number("people", 6.0, 1.0..=8.0);
    let max = controls.number("max", 4.0, 1.0..=8.0);
    let size = controls.choice("size", SIZES, AvatarSize::Medium);
    let playground = dynamic(move || {
        let people = PEOPLE
            .iter()
            .take(count.get() as usize)
            .map(|name| avatar((*name).to_owned()).identity(name.to_lowercase()));
        avatar_group(people)
            .max(max.get() as usize)
            .avatar_size(size.get())
            .test_id("group")
    });
    let fixed = SIZES.map(|size| {
        let people = PEOPLE.iter().enumerate().map(|(index, name)| {
            match portrait(index).filter(|_| index % 2 == 1) {
                Some(picture) => face(name, size).image(picture),
                None => face(name, size),
            }
        });
        avatar_group(people).max(4).avatar_size(size)
    });
    let fits = avatar_group(PEOPLE[..3].iter().map(|name| face(name, AvatarSize::Large)));
    div()
        .flex()
        .col()
        .gap(Space::X6)
        .p(Space::X4)
        .child(section("Playground", [playground]))
        .child(
            div()
                .flex()
                .col()
                .gap(Space::X3)
                .child(text("Every size, four shown").label().secondary())
                .children(fixed),
        )
        .child(section("Fewer than the maximum", [fits]))
}

fn face(name: &str, size: AvatarSize) -> Avatar {
    avatar(name.to_owned())
        .identity(name.to_lowercase())
        .avatar_size(size)
}

fn section<T: View>(title: &'static str, items: impl IntoIterator<Item = T>) -> Div {
    view! {
        <div flex col gap=Space::X2>
            <text label secondary>{title}</text>
            <div flex flex_wrap items_center gap=Space::X4>{..items}</div>
        </div>
    }
}
