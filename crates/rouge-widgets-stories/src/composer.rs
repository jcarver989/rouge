use rouge::core::{Styled, View, div, dynamic, view};
use rouge::widgets::tokens::{MODAL_WIDTH, Space};
use rouge::widgets::{ComposerDraft, ComposerMessage, Material, RichText, composer};
use rouge_stories::{Controls, Stories};

const MATERIALS: [Material; 3] = [Material::Glass, Material::Surface, Material::GlassControl];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Content/Composer", playground)
        .states(["busy", "attached", "read only"])
}

fn playground(controls: Controls) -> impl View {
    let placeholder = controls.text("placeholder", "Message #design-system");
    let busy = controls.bool("busy", false);
    let attached = controls.bool("attached", false);
    let toolbar = controls.bool("toolbar", true);
    let material = controls.choice("material", MATERIALS, Material::Glass);
    let locked = controls.bool("read only", false);
    let reason = controls.text("reason", "Only admins can post in #releases");
    let (sent, stopped, escaped) = (
        controls.action("send"),
        controls.action("stop"),
        controls.action("escape"),
    );
    let draft = ComposerDraft::new(RichText::new());
    let field = dynamic(move || {
        let field = composer(draft)
            .placeholder(placeholder.get())
            .busy(busy)
            .attached(attached)
            .material(material.get())
            .on_send(move |_: ComposerMessage| sent.call())
            .on_stop(stopped)
            .on_escape(escaped)
            .test_id("composer");
        let field = if toolbar.get() {
            field.toolbar()
        } else {
            field
        };
        if locked.get() {
            field.read_only(reason.get())
        } else {
            field
        }
    });
    page(field)
}

fn page(content: impl View) -> impl View {
    view! {
        <div w_full max_w=MODAL_WIDTH p=Space::X4>{content}</div>
    }
}
