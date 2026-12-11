use super::{Clicked, Notification, Notifier};
use crate::app::Identity;
use crate::platform::warn;
use notify_rust::{Hint, Notification as Native, error::Error};
use rouge_reactive::{spawn_blocking, use_context};

const OPEN: &str = "default";

pub(super) struct System {
    identity: Option<Identity>,
}

impl System {
    pub(super) fn new() -> Self {
        System {
            identity: use_context(),
        }
    }
}

impl Notifier for System {
    fn show(&self, notification: &Notification) -> Clicked {
        let mut native = Native::new();
        native
            .summary(notification.title())
            .body(notification.body());
        let clickable = notification.clickable();
        if let Some(identity) = &self.identity {
            native
                .appname(&identity.name)
                .hint(Hint::DesktopEntry(identity.id.clone()));
        }
        if clickable {
            native.action(OPEN, "Open");
        }
        let shown = spawn_blocking(move || show(&native, clickable));
        Box::pin(async move {
            match shown.await {
                Ok(Ok(clicked)) => clicked,
                Ok(Err(error)) => {
                    warn(&format!("failed to show a notification: {error}"));
                    false
                }
                Err(_) => false,
            }
        })
    }
}

fn show(native: &Native, clickable: bool) -> Result<bool, Error> {
    let shown = native.show()?;
    let mut clicked = false;
    if clickable {
        shown.wait_for_action(|action| clicked = action == OPEN);
    }
    Ok(clicked)
}
