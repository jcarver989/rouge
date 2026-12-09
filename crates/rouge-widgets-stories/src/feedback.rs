use crate::fixtures::{INKS, Length, PEOPLE, THREADS};
use crate::support::opener;
use rouge::core::{Apply, Div, Fill, Role, Styled, View, div, dynamic, pct, text, view};
use rouge::widgets::tokens::{CARD_WIDTH, ICON_SIZE, ICON_SIZE_LARGE, Radius, Space};
use rouge::widgets::{
    AvatarSize, ButtonVariant, ControlSize, CountBadge, Icon, IconName, NoticeTone, RowAction,
    Slotted, Toast, Toasts, UiStyles, alert, avatar, badge, button, count_badge, empty_state,
    list_row, muted_text, notification, progress, progress_ring, row_action, skeleton, spinner,
    toast, unread_dot,
};
use rouge_stories::{Controls, Stories};
use std::time::Duration;

const WIDTH: f32 = 320.0;

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Feedback/Alert", alert_playground)
        .story("Feedback/Badge", badge_playground)
        .states(["tone"])
        .story("Feedback/Count badge", count_badge_playground)
        .states(["count", "quiet"])
        .story("Feedback/Unread dot", unread_dot_playground)
        .states(["unread"])
        .story("Feedback/Notification", notification_playground)
        .states(["message", "tone", "titled"])
        .story("Feedback/Empty state", empty_state_playground)
        .states(["action"])
        .story("Feedback/Progress", progress_playground)
        .states(["value"])
        .story("Feedback/Progress ring", progress_ring_playground)
        .states(["value", "color"])
        .story("Feedback/Spinner", spinner_playground)
        .states(["color"])
        .story("Feedback/Skeleton", skeleton_playground)
        .states(["loaded", "avatar"])
        .story("Feedback/Toast", toast_playground)
}

fn alert_playground(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let title = controls.text("title", "Remove 3 albums?");
    let message = controls.text("message", "Downloads are deleted from this device.");
    let destructive = controls.bool("destructive", true);
    let cancel = controls.bool("cancel", true);
    let chose = controls.action("confirm");
    let dialog = dynamic(move || {
        let action = row_action("Remove", chose).when(destructive.get(), RowAction::destructive);
        alert(open, title.get())
            .message(message.get())
            .action(action)
            .test_id("alert")
            .when(cancel.get(), |dialog| dialog.cancel("Cancel"))
    });
    div().child(opener("Remove albums", open)).child(dialog)
}

fn badge_playground(controls: Controls) -> impl View {
    let label = controls.text("label", "Beta");
    let tone = controls.choice("tone", NoticeTone::ALL, NoticeTone::Info);
    dynamic(move || badge(label.get(), tone.get()))
}

fn count_badge_playground(controls: Controls) -> impl View {
    let count = controls.number("count", 3.0, 0.0..=150.0);
    let quiet = controls.bool("quiet", false);
    let shown = move || count.get().round() as usize;
    dynamic(move || {
        let counter = count_badge(shown)
            .test_id("count")
            .when(quiet.get(), CountBadge::quiet);
        view! {
            <div flex items_center gap=Space::X2 w=CARD_WIDTH>
                {Icon::new(IconName::Bell, Role::TextSecondary)}
                <text body primary flex_1>"Notifications"</text>
                {counter}
            </div>
        }
    })
}

fn unread_dot_playground(controls: Controls) -> impl View {
    let unread = controls.bool("unread", true);
    let rows = THREADS[..3]
        .iter()
        .zip([true, true, false])
        .map(|(&(title, detail), fresh)| {
            let dot = move || (fresh && unread.get()).then(unread_dot);
            view! {
                <list_row access_label=title>
                    <div flex items_center justify_center w=Space::X3>
                        <dynamic>{dot()}</dynamic>
                    </div>
                    <div flex col flex_1 min_w=0.0 py=Space::X2>
                        <text label primary>{title}</text>
                        <text small secondary no_wrap>{detail}</text>
                    </div>
                </list_row>
            }
        });
    div().flex().col().w(CARD_WIDTH).children(rows)
}

fn notification_playground(controls: Controls) -> impl View {
    let message = controls.choice("message", Length::ALL, Length::Short);
    let titled = controls.bool("titled", true);
    let action = controls.bool("action", false);
    let tone = controls.choice("tone", NoticeTone::ALL, NoticeTone::Positive);
    let undo = controls.action("undo");
    dynamic(move || {
        let title = titled.get().then(|| "Saved".to_owned());
        let undo = button("Undo")
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .on_click(undo);
        notification(
            message.get().of("Your changes are saved."),
            tone.get(),
            title,
        )
        .w(WIDTH)
        .when_some(action.get().then_some(undo), Div::child)
    })
}

const EMPTY_ICONS: [IconName; 4] = [
    IconName::AudioLines,
    IconName::Folder,
    IconName::Search,
    IconName::MessageCircle,
];

fn empty_state_playground(controls: Controls) -> impl View {
    let icon = controls.choice("icon", EMPTY_ICONS, IconName::AudioLines);
    let title = controls.text("title", "No albums yet");
    let detail = controls.text("detail", "Albums you add show up here.");
    let action = controls.bool("action", true);
    let browse = controls.action("browse");
    dynamic(move || {
        let browse = button("Browse library")
            .variant(ButtonVariant::Secondary)
            .on_click(browse);
        empty_state(icon.get(), title.get(), detail.get())
            .max_w(WIDTH)
            .when_some(
                action.get().then(|| div().pt(Space::X2).child(browse)),
                Div::child,
            )
    })
}

fn progress_playground(controls: Controls) -> impl View {
    let value = controls.number("value", 0.6, 0.0..=1.0);
    view! {
        <div flex col gap=Space::X2 w=CARD_WIDTH>
            <div flex justify_between>
                <text label primary>"Syncing library"</text>
                <text small secondary>{move || percent(value.get())}</text>
            </div>
            {progress(value).access_label("Syncing library")}
        </div>
    }
}

fn progress_ring_playground(controls: Controls) -> impl View {
    let value = controls.number("value", 0.65, 0.0..=1.0);
    let ink = controls.choice("color", INKS, Role::AccentInk);
    let size = controls.number("size", ICON_SIZE, ICON_SIZE..=64.0);
    view! {
        <div flex items_center gap=Space::X3>
            {progress_ring(value, move || Fill::Role(ink.get())).size(size)}
            <text small secondary>{move || percent(value.get())}</text>
        </div>
    }
}

fn percent(share: f32) -> String {
    format!("{:.0}%", share * 100.0)
}

fn spinner_playground(controls: Controls) -> impl View {
    let color = controls.choice("color", INKS, Role::AccentInk);
    let size = controls.number("size", ICON_SIZE_LARGE, ICON_SIZE..=64.0);
    spinner()
        .color(move || Fill::Role(color.get()))
        .size(size)
        .test_id("spinner")
}

const LINE_WIDTHS: [f32; 4] = [100.0, 92.0, 84.0, 60.0];

fn skeleton_playground(controls: Controls) -> impl View {
    let loaded = controls.bool("loaded", false);
    let count = controls.number("lines", 3.0, 1.0..=6.0);
    let with_avatar = controls.bool("avatar", true);
    dynamic(move || {
        let face = with_avatar.get().then(|| {
            if loaded.get() {
                avatar(PEOPLE[0].to_owned())
                    .avatar_size(AvatarSize::Large)
                    .into_any()
            } else {
                skeleton()
                    .size(AvatarSize::Large.px())
                    .flex_none()
                    .rounded(Radius::Full)
                    .into_any()
            }
        });
        let body = if loaded.get() {
            view! {
                <div flex col gap=Space::X1 flex_1 min_w=0.0>
                    <text label primary>{PEOPLE[0]}</text>
                    <muted_text>"Producer in Lagos. Makes slow records about fast cities, mostly at night."</muted_text>
                </div>
            }
        } else {
            view! {
                <div flex col gap=Space::X1 flex_1 min_w=0.0>
                    {lines(count.get().round() as usize)}
                </div>
            }
        };
        view! {
            <div flex items_start gap=Space::X3 w=CARD_WIDTH>
                {face}
                {body}
            </div>
        }
    })
}

fn lines(count: usize) -> impl View {
    let lines = (0..count).map(|line| {
        let width = if line + 1 == count && count > 1 {
            LINE_WIDTHS[3]
        } else {
            LINE_WIDTHS[line % 3]
        };
        skeleton().w(pct(width))
    });
    div().flex().col().gap(Space::X2).w_full().children(lines)
}

fn toast_playground(controls: Controls) -> impl View {
    let message = controls.text("message", "Added to Late night");
    let detail = controls.text("detail", "12 tracks, 48 minutes");
    let tone = controls.choice("tone", NoticeTone::ALL, NoticeTone::Positive);
    let action = controls.bool("action", true);
    let as_banner = controls.bool("banner", false);
    let seconds = controls.number("duration", 4.0, 1.0..=10.0);
    let undo = controls.action("undo");
    let toasts = Toasts::install();
    let show = move || {
        let detail = detail.get_untracked();
        let shown = toast(message.get_untracked())
            .tone(tone.get_untracked())
            .duration(Duration::from_secs_f32(seconds.get_untracked()))
            .when(!detail.is_empty(), |toast| toast.detail(detail))
            .when(action.get_untracked(), |toast| toast.action("Undo", undo))
            .when(as_banner.get_untracked(), Toast::banner);
        toasts.show(shown);
    };
    show();
    view! {
        <div>
            <button label="Show toast" test_id="show" variant=ButtonVariant::Secondary on_click=show/>
            {toasts}
        </div>
    }
}
