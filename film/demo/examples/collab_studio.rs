use std::sync::Arc;
use std::time::Duration;

use rouge::AppError;
use rouge::core::editor::{
    BlockId, Document, EditError, KindId, KindSpec, MarkId, MarkSpec, Node, ReplicaId, Schema,
    SchemaError, TextModel,
};
use rouge::core::testing::{Member, Room};
use rouge::prelude::*;
use rouge::widgets::{ButtonVariant, Icon, IconName};
use thiserror::Error;

#[derive(Debug, Error)]
enum StudioCollabError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error(transparent)]
    Schema(#[from] SchemaError),
    #[error(transparent)]
    Edit(#[from] EditError),
}

#[derive(Clone, Copy)]
struct Kinds {
    heading: KindId,
    bold: MarkId,
    italic: MarkId,
}

fn build_schema() -> Result<(Arc<Schema>, Kinds, KindId), SchemaError> {
    let mut schema = Schema::builder();
    let bold = schema.mark(MarkSpec::new("bold"));
    let italic = schema.mark(MarkSpec::new("italic"));
    let paragraph = schema.kind(KindSpec::new("paragraph", TextModel::Text));
    let heading = schema.kind(KindSpec::new("heading", TextModel::Text).split_into("paragraph"));
    Ok((
        schema.build()?,
        Kinds {
            heading,
            bold,
            italic,
        },
        paragraph,
    ))
}

fn session_view(room: Room, kinds: Kinds) -> impl View {
    Theme::provide(UiPalette::dark());
    let mut panes = div().flex().flex_1().min_h(0.0).gap(16.0);
    for member in room.members() {
        panes = panes.child(replica_pane(room, member, kinds));
    }

    div()
        .size_full()
        .flex()
        .col()
        .material(Material::Shore)
        .child(
            div()
                .h(72.0)
                .px(22.0)
                .flex()
                .items_center()
                .gap(14.0)
                .material(Material::Mist)
                .child(Icon::new(IconName::FileText, Ink::Accent).size(26.0))
                .child(
                    text("Chronicle")
                        .text_size(23.0)
                        .weight(700.0)
                        .color(Ink::Text),
                )
                .child(
                    text("/   Multiplayer CRDT Document   /   3 live replicas")
                        .text_size(16.0)
                        .color(Ink::Muted),
                )
                .child(div().flex_1())
                .child(
                    text("Offline-first · Subpixel Parley Text")
                        .font("Lilex")
                        .text_size(15.0)
                        .weight(600.0)
                        .color(Ink::Accent),
                ),
        )
        .child(div().flex().flex_1().p(20.0).min_h(0.0).child(panes))
}

fn replica_pane(room: Room, member: Member, kinds: Kinds) -> impl View {
    let editor = member.editor();
    let rows = member.clone();
    let replica = member.replica();
    let status = move || {
        room.network(|net| {
            let state = if net.is_online(replica) {
                "online"
            } else {
                "offline"
            };
            format!("{state} · {} ms", net.latency(replica).as_millis())
        })
    };

    let doc = editable_document((editor, member.view()))
        .flex()
        .col()
        .gap(14.0)
        .flex_1()
        .min_h(0.0)
        .caret_color(member.color())
        .selection_color(member.color().with_alpha(0.35))
        .blocks(move |id| block_row(rows.clone(), id, kinds));

    div()
        .flex()
        .col()
        .flex_1()
        .min_w(0.0)
        .gap(14.0)
        .p(18.0)
        .rounded(Corners::all(16.0))
        .bg(Ground::Surface)
        .border(2.0)
        .border_color(member.color().with_alpha(0.65))
        .child(
            div()
                .flex()
                .items_center()
                .gap(10.0)
                .child(
                    div()
                        .size(12.0)
                        .rounded(Corners::all(6.0))
                        .bg(member.color()),
                )
                .child(
                    text(member.name().to_owned())
                        .text_size(18.0)
                        .weight(700.0)
                        .color(Ink::Text),
                )
                .child(div().flex_1())
                .child(
                    text(status)
                        .font("Lilex")
                        .text_size(13.0)
                        .color(Ink::Accent),
                ),
        )
        .child(
            div()
                .flex()
                .gap(8.0)
                .child(button("B").variant(ButtonVariant::Secondary))
                .child(button("I").variant(ButtonVariant::Secondary))
                .child(button("Sync").variant(ButtonVariant::Primary)),
        )
        .child(doc)
}

fn block_row(member: Member, id: BlockId, kinds: Kinds) -> impl View {
    let heading = member.editor().with_untracked(|model| {
        model
            .document()
            .block(id)
            .is_ok_and(|b| b.kind() == kinds.heading)
    });
    let _ = (kinds.bold, kinds.italic);
    editable(id)
        .w_full()
        .text_size(if heading { 24.0 } else { 16.0 })
        .font_weight(if heading { 700.0 } else { 400.0 })
        .color(Ink::Text)
        .line_height(1.55)
}

fn main() -> Result<(), StudioCollabError> {
    let (schema, kinds, paragraph) = build_schema()?;
    let document = Document::new(
        ReplicaId::new(100),
        schema,
        [
            Node::new(kinds.heading).text("ContextBridge · Aim Higher"),
            Node::new(paragraph).text(
                "Every pane owns a live CRDT replica with independent cursors, undo history, and zero DOM overhead.",
            ),
            Node::new(paragraph).text(
                "Disconnect a teammate on a flight, keep typing in parallel at 120 Hz, and merge cleanly on reconnect.",
            ),
            Node::new(paragraph).text(
                "Rich document editing, subpixel shaping, and GPU compositing live in one cohesive Rust crate.",
            ),
        ],
    )?;

    App::new()
        .window(
            WindowOptions::default()
                .title("Chronicle • Multiplayer Document")
                .size(1440.0, 848.0),
            move || match Room::builder(document.clone())
                .member("Ada", 0x93_f2_bc)
                .member("Grace", 0x9c_cc_fb)
                .member("Linus", 0xff_a8_93)
                .latency(1, Duration::from_millis(24))
                .latency(2, Duration::from_millis(120))
                .build()
            {
                Ok(room) => session_view(room, kinds).into_any(),
                Err(err) => text(err.to_string()).into_any(),
            },
        )
        .run()?;
    Ok(())
}
