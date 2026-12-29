//! The sound thread: makes the buffers the bank asks for.

use super::decode::decode;
use super::samples::Samples;
use crossbeam_channel::{Receiver, Sender};
use strata_core::audio::{self, Sound};
use strata_core::content::SoundId;

/// Which buffer of a sound: a variant of the recipe, or the recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Variant(usize),
    Recording,
}

pub(super) struct Job {
    pub(super) id: SoundId,
    pub(super) part: Part,
    pub(super) sound: Sound,
}

pub(super) type Made = (SoundId, Part, Option<Samples>);

/// The sound thread: buffers asked by a play go before those made in advance.
pub(super) struct Worker {
    pub(super) urgent: Sender<Job>,
    pub(super) background: Sender<Job>,
    pub(super) made: Receiver<Made>,
}

pub(super) fn make(job: Job) -> Made {
    let buffer = match job.part {
        Part::Recording => job.sound.ogg.as_deref().and_then(decode),
        Part::Variant(index) => {
            let seed = audio::variant_seed(&job.sound, index as u8);
            Some(audio::render(&job.sound.def, seed).into())
        }
    };
    (job.id, job.part, buffer)
}

impl Worker {
    pub(super) fn queue(&self, hurried: bool) -> &Sender<Job> {
        if hurried {
            &self.urgent
        } else {
            &self.background
        }
    }
}

/// The next job, an urgent one if there is any; `None` once the bank is gone.
fn next_job(urgent: &Receiver<Job>, background: &Receiver<Job>) -> Option<Job> {
    if let Ok(job) = urgent.try_recv() {
        return Some(job);
    }
    crossbeam_channel::select! {
        recv(urgent) -> job => job.ok(),
        recv(background) -> job => job.ok(),
    }
}

/// The thread that makes the buffers; `None` (and the work done in place) without one.
pub(super) fn spawn_worker() -> Option<Worker> {
    let (urgent, urgent_jobs) = crossbeam_channel::unbounded::<Job>();
    let (background, background_jobs) = crossbeam_channel::unbounded::<Job>();
    let (made_sender, made) = crossbeam_channel::unbounded();
    let spawned = std::thread::Builder::new()
        .name("sound-bank".to_owned())
        .spawn(move || {
            while let Some(job) = next_job(&urgent_jobs, &background_jobs) {
                if made_sender.send(make(job)).is_err() {
                    break;
                }
            }
        });
    match spawned {
        Ok(_) => Some(Worker {
            urgent,
            background,
            made,
        }),
        Err(error) => {
            tracing::warn!(%error, "no sound thread: sounds are made on first play");
            None
        }
    }
}
