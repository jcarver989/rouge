use crate::compositing::Compositing;
use crate::driver::Driver;
use rouge_core::CompositorEvent;
use rouge_core::access::TreeUpdate;
use web_time::Instant;

pub(crate) struct Solo {
    pub(crate) driver: Driver,
    pub(crate) compositor: Compositing,
}

impl Solo {
    pub(crate) fn turn(
        &mut self,
        now: Instant,
        target: Instant,
    ) -> (Option<TreeUpdate>, Option<Instant>) {
        self.pump();
        let visible = self.driver.visible();
        let due = visible.then(|| self.driver.frame_due(now)).flatten();
        let accessibility = due
            .filter(|due| *due <= target)
            .and_then(|_| self.driver.step());
        let composite = self.compositor.turn(target);
        self.pump();
        let ui = visible
            .then(|| self.driver.frame_due(Instant::now()))
            .flatten();
        (accessibility, [composite, ui].into_iter().flatten().min())
    }

    pub(crate) fn pump(&mut self) {
        for (_, event) in self.compositor.events.try_iter() {
            if event != CompositorEvent::Closed {
                self.driver.handle(event);
            }
        }
    }
}
