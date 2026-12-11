use super::{Clicked, Notification, Notifier};
use crate::platform::warn;
use mac_usernotifications::{Notification as Native, request_auth};

pub(super) struct System;

impl System {
    pub(super) fn new() -> Self {
        System
    }
}

impl Notifier for System {
    fn show(&self, notification: &Notification) -> Clicked {
        let mut native = Native::new()
            .title(notification.title())
            .message(notification.body());
        if let Some(tag) = notification.tag_name() {
            native = native.id(tag);
        }
        let clickable = notification.clickable();
        Box::pin(async move {
            show(native, clickable).await.unwrap_or_else(|error| {
                warn(&format!("failed to show a notification: {error}"));
                false
            })
        })
    }
}

async fn show(native: Native, clickable: bool) -> Result<bool, String> {
    if !request_auth().await.map_err(|error| error.to_string())? {
        return Err("notifications are not allowed for this app".into());
    }
    let shown = native.send().await.map_err(|error| error.to_string())?;
    Ok(clickable
        && shown
            .response()
            .await
            .is_ok_and(|response| response.is_default_action()))
}
