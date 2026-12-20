use crate::dsp::{Amp, Controls};
use crate::guitar::{Take, riff};
use crate::tape::Tape;
use std::sync::Arc;

pub const BLOCK: usize = 256;

pub struct Player {
    amp: Amp,
    controls: Arc<Controls>,
    tape: Arc<Tape>,
    guitar: Take,
    lead: usize,
    at: usize,
    dry: [f32; BLOCK],
    wet: [f32; BLOCK],
}

impl Player {
    pub fn new(sample_rate: f32, controls: Arc<Controls>, tape: Arc<Tape>) -> Player {
        Self::from_take(sample_rate, controls, tape, riff(sample_rate))
    }

    pub fn from_take(
        sample_rate: f32,
        controls: Arc<Controls>,
        tape: Arc<Tape>,
        guitar: Take,
    ) -> Player {
        Player {
            amp: Amp::new(sample_rate),
            controls,
            tape,
            guitar,
            lead: 0,
            at: 0,
            dry: [0.0; BLOCK],
            wet: [0.0; BLOCK],
        }
    }

    pub fn after(mut self, samples: usize) -> Player {
        self.lead = samples;
        self
    }

    pub fn sample_rate(&self) -> f32 {
        self.amp.sample_rate()
    }

    pub fn render(&mut self, out: &mut [f32]) {
        for block in out.chunks_mut(BLOCK) {
            let wet = self.next(block.len());
            block.copy_from_slice(wet);
        }
    }

    pub fn fill(&mut self, out: &mut [f32], channels: usize) {
        for block in out.chunks_mut(BLOCK * channels.max(1)) {
            let frames = block.len() / channels.max(1);
            let wet = self.next(frames);
            for (frame, sample) in block.chunks_mut(channels.max(1)).zip(wet) {
                frame.fill(*sample);
            }
        }
    }

    fn next(&mut self, frames: usize) -> &[f32] {
        for sample in &mut self.dry[..frames] {
            *sample = if self.at < self.lead {
                0.0
            } else {
                self.guitar.at(self.at - self.lead)
            };
            self.at += 1;
        }
        self.amp
            .process(&self.controls, &self.dry[..frames], &mut self.wet[..frames]);
        self.tape.push(&self.wet[..frames]);
        &self.wet[..frames]
    }
}
