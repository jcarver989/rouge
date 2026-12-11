use super::{Clicked, Notification, Notifier};
use crate::platform::warn;
use std::future::ready;

pub(super) struct System;

impl System {
    pub(super) fn new() -> Self {
        System
    }
}

impl Notifier for System {
    fn show(&self, _notification: &Notification) -> Clicked {
        warn("notifications are not supported on this platform");
        Box::pin(ready(false))
    }
}
