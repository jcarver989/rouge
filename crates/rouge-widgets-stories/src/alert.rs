use rouge::core::{Styled, View, div, dynamic};
use rouge::widgets::{ButtonVariant, alert, button, row_action};
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Feedback/Alert", playground)
}

fn playground(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let title = controls.text("title", "Remove 3 albums?");
    let message = controls.text("message", "Downloads are deleted from this device.");
    let destructive = controls.bool("destructive", true);
    let cancel = controls.bool("cancel", true);
    let chose = controls.action("confirm");
    let dialog = dynamic(move || {
        let action = row_action("Remove", chose);
        let action = if destructive.get() {
            action.destructive()
        } else {
            action
        };
        let dialog = alert(open, title.get())
            .message(message.get())
            .action(action)
            .test_id("alert");
        if cancel.get() {
            dialog.cancel("Cancel")
        } else {
            dialog
        }
    });
    div()
        .child(
            button("Remove albums")
                .variant(ButtonVariant::Secondary)
                .test_id("open")
                .on_click(move || open.set(true)),
        )
        .child(dialog)
}
