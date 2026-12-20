use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

pub struct Tape {
    samples: Box<[AtomicU32]>,
    written: AtomicUsize,
}

impl Tape {
    pub fn new(capacity: usize) -> Tape {
        Tape {
            samples: (0..capacity.max(1)).map(|_| AtomicU32::new(0)).collect(),
            written: AtomicUsize::new(0),
        }
    }

    pub fn written(&self) -> usize {
        self.written.load(Ordering::Acquire)
    }

    pub fn push(&self, block: &[f32]) {
        let start = self.written.load(Ordering::Relaxed);
        for (offset, sample) in block.iter().enumerate() {
            let slot = (start + offset) % self.samples.len();
            self.samples[slot].store(sample.to_bits(), Ordering::Relaxed);
        }
        self.written.store(start + block.len(), Ordering::Release);
    }

    pub fn latest(&self, out: &mut [f32]) {
        let end = self.written();
        let wanted = out.len();
        for (index, sample) in out.iter_mut().enumerate() {
            let back = wanted - index;
            *sample = if back > end || back > self.samples.len() {
                0.0
            } else {
                let slot = (end - back) % self.samples.len();
                f32::from_bits(self.samples[slot].load(Ordering::Relaxed))
            };
        }
    }
}
