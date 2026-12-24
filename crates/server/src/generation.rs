use crossbeam_channel::{Receiver, Sender, TrySendError, bounded, select, unbounded};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use strata_core::chunk::{BiomeMap, Column};
use strata_core::coords::ColumnPos;
use strata_worldgen::Generator;

#[derive(Debug, Clone, Copy)]
enum Job {
    Column(ColumnPos),
    /// Only the biomes, for a column read from a save.
    Biomes(ColumnPos),
}

/// Short work of another kind, done between the columns (creatures' paths).
pub type Task = Box<dyn FnOnce() + Send>;

pub enum Generated {
    Column(Column, BiomeMap),
    Biomes(ColumnPos, BiomeMap),
}

impl Job {
    fn run(self, generator: &Generator) -> Generated {
        match self {
            Self::Column(pos) => {
                let (column, biomes) = generator.generate_with_biomes(pos);
                Generated::Column(column, biomes)
            }
            Self::Biomes(pos) => Generated::Biomes(pos, generator.biome_map(pos)),
        }
    }
}

/// Tasks waiting at most.
const MAX_TASKS: usize = 16;

/// Background threads generating columns. Bounded queue: the server asks again later
/// rather than piling up requests for places the player has already left.
pub struct GenerationWorkers {
    jobs: Option<Sender<Job>>,
    tasks: Option<Sender<Task>>,
    results: Receiver<Generated>,
    #[cfg(test)]
    generator: Arc<Generator>,
    threads: Vec<JoinHandle<()>>,
    capacity: usize,
}

impl GenerationWorkers {
    pub fn spawn(count: usize, generator: Arc<Generator>) -> std::io::Result<Self> {
        let capacity = count.max(1) * 4;
        let (jobs, job_receiver) = bounded::<Job>(capacity);
        let (tasks, task_receiver) = bounded::<Task>(MAX_TASKS);
        let (result_sender, results) = unbounded();
        let threads = (0..count.max(1))
            .map(|index| {
                let jobs = job_receiver.clone();
                let tasks = task_receiver.clone();
                let results = result_sender.clone();
                let generator = Arc::clone(&generator);
                thread::Builder::new()
                    .name(format!("worldgen-{index}"))
                    .spawn(move || {
                        work(&tasks, &jobs, |job| {
                            results.send(job.run(&generator)).is_ok()
                        });
                    })
            })
            .collect::<std::io::Result<_>>()?;
        Ok(Self {
            #[cfg(test)]
            generator,
            jobs: Some(jobs),
            tasks: Some(tasks),
            results,
            threads,
            capacity,
        })
    }

    #[cfg(test)]
    pub fn generator(&self) -> &Generator {
        &self.generator
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// `false` when the queue is full.
    pub fn request(&self, pos: ColumnPos) -> bool {
        self.send(Job::Column(pos))
    }

    /// `false` when the queue is full.
    pub fn request_biomes(&self, pos: ColumnPos) -> bool {
        self.send(Job::Biomes(pos))
    }

    /// `false` when too many wait.
    pub fn run(&self, task: Task) -> bool {
        (self.tasks.as_ref()).is_some_and(|tasks| tasks.try_send(task).is_ok())
    }

    fn send(&self, job: Job) -> bool {
        self.jobs.as_ref().is_some_and(|jobs| {
            !matches!(
                jobs.try_send(job),
                Err(TrySendError::Full(_) | TrySendError::Disconnected(_))
            )
        })
    }

    /// The next result already there, if any.
    pub fn next_finished(&self) -> Option<Generated> {
        self.results.try_recv().ok()
    }

    /// The next result, waiting for it at most `timeout`.
    #[cfg(test)]
    pub fn wait_finished(&self, timeout: std::time::Duration) -> Option<Generated> {
        self.results.recv_timeout(timeout).ok()
    }
}

enum Work {
    Task(Task),
    Column(Job),
}

/// Runs what comes until the server lets go of the channels or `generate` has nobody to
/// answer to. Tasks pass first, but a column follows each: neither holds up the other.
fn work(tasks: &Receiver<Task>, jobs: &Receiver<Job>, generate: impl Fn(Job) -> bool) {
    let mut column_next = false;
    loop {
        let task = || tasks.try_recv().ok().map(Work::Task);
        let column = || jobs.try_recv().ok().map(Work::Column);
        let ready = match column_next {
            true => column().or_else(task),
            false => task().or_else(column),
        };
        let next = ready.or_else(|| {
            select! {
                recv(tasks) -> task => task.ok().map(Work::Task),
                recv(jobs) -> job => job.ok().map(Work::Column),
            }
        });
        column_next = matches!(next, Some(Work::Task(_)));
        match next {
            Some(Work::Task(task)) => {
                if catch_unwind(AssertUnwindSafe(task)).is_err() {
                    tracing::error!("a task of the generation threads panicked");
                }
            }
            Some(Work::Column(job)) if generate(job) => {}
            _ => return,
        }
    }
}

impl Drop for GenerationWorkers {
    fn drop(&mut self) {
        self.jobs = None;
        self.tasks = None;
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn columns_and_tasks_take_turns_and_a_task_that_panics_stops_nothing() {
        let (tasks, task_receiver) = unbounded::<Task>();
        let (jobs, job_receiver) = unbounded();
        let order = Arc::new(Mutex::new(String::new()));
        for turn in 0..4 {
            let order = Arc::clone(&order);
            let task = move || {
                if let Ok(mut order) = order.lock() {
                    order.push('t');
                }
                assert!(turn != 1, "a search gone wrong");
            };
            tasks.send(Box::new(task)).ok();
            jobs.send(Job::Biomes(ColumnPos { x: turn, z: 0 })).ok();
        }
        drop((tasks, jobs));
        let generated = Arc::clone(&order);
        let running = thread::spawn(move || {
            work(&task_receiver, &job_receiver, |_| {
                generated.lock().map(|mut order| order.push('c')).is_ok()
            });
        });
        assert!(running.join().is_ok());
        let order = order.lock().map(|order| order.clone()).unwrap_or_default();
        assert_eq!(order, "tctctctc");
    }
}
