use rouge::core::{Styled, View, div, text, view};
use rouge::markdown::MarkdownStream;
use rouge::reactive::{KeyedList, effect, keyed_list, signal};
use rouge::widgets::tokens::{MODAL_WIDTH, Space};
use rouge::widgets::{Earlier, Message, UiStyles, transcript};
use rouge_stories::{Controls, Stories};

type Thread = KeyedList<usize, (usize, Message)>;

const CONVERSATION: [(bool, &str); 8] = [
    (true, "Can you find something quiet to work to?"),
    (
        false,
        "Try **Soft Machinery** by Ines Okafor. It runs *43 minutes*.",
    ),
    (true, "Anything with less piano?"),
    (
        false,
        "Then *Harmattan* is the one:\n\n- Mostly strings\n- No vocals",
    ),
    (true, "Queue it after this track."),
    (false, "Done. It starts in `2:14`."),
    (true, "And turn the volume down a little."),
    (false, "Lowered it to **40%**."),
];

const EARLIER_CHOICES: [Earlier; 3] = [Earlier::None, Earlier::More, Earlier::Loading];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Content/Transcript", playground)
        .states(["earlier"])
}

fn playground(controls: Controls) -> impl View {
    let empty = controls.bool("empty", false);
    let following = controls.bool("following", true);
    let earlier = controls.choice("earlier", EARLIER_CHOICES, Earlier::None);
    let unread = controls.number("unread", 0.0, 0.0..=9.0);
    let load = controls.action("load earlier");
    let read = controls.action("read");
    let thread = thread(&[]);
    effect(move || {
        thread.retain(|_| false);
        if !empty.get() {
            thread.extend(messages(&CONVERSATION, 0));
        }
    });
    let feed = view! {
        <transcript messages=thread message={|(_, message): &(usize, Message)| message.clone()}
             following=following earlier=earlier unread={move || unread.get().round() as usize}
             on_load_earlier=load on_read=read empty=quiet test_id="thread" flex_1/>
    };
    column(feed)
}

fn column(content: impl View) -> impl View {
    view! {
        <div flex col w_full max_w=MODAL_WIDTH h_full p=Space::X4>{content}</div>
    }
}

fn quiet() -> impl View {
    view! {
        <div flex col items_center gap=Space::X1 p=Space::X4>
            <text body primary>"No messages yet"</text>
            <text small muted>"Ask for something to play."</text>
        </div>
    }
}

fn thread(script: &[(bool, &str)]) -> Thread {
    let thread = keyed_list(|(id, _): &(usize, Message)| *id);
    thread.extend(messages(script, 0));
    thread
}

fn messages(script: &[(bool, &str)], first: usize) -> Vec<(usize, Message)> {
    let said_by = |(user, words): &(bool, &str)| {
        if *user {
            Message::user(*words)
        } else {
            said(words)
        }
    };
    (first..).zip(script.iter().map(said_by)).collect()
}

fn said(words: &str) -> Message {
    let stream = signal(MarkdownStream::new());
    stream.update(|stream| {
        stream.push(words);
        stream.finish();
    });
    Message::assistant(stream)
}
