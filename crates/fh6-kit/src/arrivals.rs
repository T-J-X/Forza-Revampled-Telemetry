//! The threads of a host that has frames to keep: they read and decode the pictures
//! ([`crate::Images`]) and draw the letters ([`crate::Fonts`]) a dash needs for the first time,
//! the one asked for last first: the driver has moved on from the others.
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

/// The jobs no thread has begun, the last one asked for on top.
#[derive(Debug)]
struct Pile<J> {
    jobs: Vec<J>,
    closed: bool,
}

#[derive(Debug)]
struct Shared<J> {
    pile: Mutex<Pile<J>>,
    more: Condvar,
}

impl<J> Shared<J> {
    fn new() -> Self {
        let pile = Pile {
            jobs: Vec::new(),
            closed: false,
        };
        Self {
            pile: Mutex::new(pile),
            more: Condvar::new(),
        }
    }

    fn pile(&self) -> MutexGuard<'_, Pile<J>> {
        self.pile.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn put(&self, job: J) {
        self.pile().jobs.push(job);
        self.more.notify_one();
    }

    /// Puts `job` beneath all the others.
    fn put_last(&self, job: J) {
        self.pile().jobs.insert(0, job);
        self.more.notify_one();
    }

    /// Moves the jobs that are `wanted` again to the top, in the order they have.
    fn raise(&self, wanted: impl Fn(&J) -> bool) {
        self.pile().jobs.sort_by_cached_key(wanted);
    }

    /// The top of the pile, waiting for one while it is empty; `None` once it is closed.
    fn next(&self) -> Option<J> {
        let mut pile = self.pile();
        while !pile.closed {
            if let Some(job) = pile.jobs.pop() {
                return Some(job);
            }
            pile = self.more.wait(pile).unwrap_or_else(PoisonError::into_inner);
        }
        None
    }

    fn close(&self) {
        self.pile().closed = true;
        self.more.notify_all();
    }
}

/// Threads that turn jobs `J` into results `D`. They end when this is dropped, each after the job
/// it is on.
#[derive(Debug)]
pub(crate) struct Workers<J, D> {
    shared: Arc<Shared<J>>,
    done: Receiver<D>,
}

impl<J: Send + 'static, D: Send + 'static> Workers<J, D> {
    /// Starts up to `threads` threads called `name`, which run `work` on every job; `None` where
    /// no thread can start (`wasm32`). `work` answers every job, also one it cannot do: whoever
    /// asked is waiting.
    pub(crate) fn start(name: &str, threads: usize, work: fn(J) -> D) -> Option<Self> {
        let shared = Arc::new(Shared::new());
        let (outbox, done) = mpsc::channel();
        let mut started = 0;
        for _ in 0..threads {
            let (shared, outbox) = (Arc::clone(&shared), outbox.clone());
            let spawned = std::thread::Builder::new().name(name.to_owned()).spawn(move || {
                while let Some(job) = shared.next() {
                    if outbox.send(work(job)).is_err() {
                        break;
                    }
                }
            });
            started += usize::from(spawned.is_ok());
        }
        (started > 0).then_some(Self { shared, done })
    }
}

impl<J, D> Workers<J, D> {
    pub(crate) fn ask(&self, job: J) {
        self.shared.put(job);
    }

    /// Asks for `job` once everything else is done.
    pub(crate) fn ask_last(&self, job: J) {
        self.shared.put_last(job);
    }

    /// Does the jobs that are `wanted` before the others that no thread has begun.
    pub(crate) fn raise(&self, wanted: impl Fn(&J) -> bool) {
        self.shared.raise(wanted);
    }

    /// The next result that is done, without waiting for one.
    pub(crate) fn try_next(&self) -> Option<D> {
        self.done.try_recv().ok()
    }
}

impl<J, D> Drop for Workers<J, D> {
    fn drop(&mut self) {
        self.shared.close();
    }
}

#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn what_was_asked_for_last_is_done_first() {
        let shared = Shared::new();
        for job in 1..=3 {
            shared.put(job);
        }
        let order: Vec<_> = (0..3).filter_map(|_| shared.next()).collect();
        assert_eq!(order, [3, 2, 1]);
        shared.close();
        assert!(shared.next().is_none(), "closed: nobody waits any more");
    }

    #[test]
    fn what_can_wait_is_done_last_and_what_is_asked_for_again_first() {
        let shared = Shared::new();
        for job in 1..=5 {
            shared.put(job);
        }
        shared.put_last(6);
        shared.raise(|job| [2, 4, 9].contains(job));
        let order: Vec<_> = (0..6).filter_map(|_| shared.next()).collect();
        assert_eq!(order, [4, 2, 5, 3, 1, 6], "both in the order they had");
    }

    #[test]
    fn every_job_is_answered_and_the_threads_end_with_their_owner() {
        let workers = Workers::start("fh6-test", 3, |n: u32| n * 2).expect("threads");
        for n in 0..20 {
            workers.ask(n);
        }
        let started = Instant::now();
        let mut answers = Vec::new();
        while answers.len() < 20 {
            answers.extend(workers.try_next());
            assert!(started.elapsed() < Duration::from_secs(20), "{} answers", answers.len());
        }
        answers.sort_unstable();
        assert_eq!(answers, (0..20).map(|n| n * 2).collect::<Vec<_>>());

        let shared = Arc::downgrade(&workers.shared);
        assert_eq!(shared.strong_count(), 4, "three threads and their owner");
        drop(workers);
        while shared.strong_count() > 0 {
            assert!(
                started.elapsed() < Duration::from_secs(40),
                "a thread still waits for work"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}
