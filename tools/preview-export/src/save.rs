//! Saves the pictures beside the render loop. The card draws a 4K frame in milliseconds, but the
//! processor then lays it over its background, shrinks it and encodes the PNGs, up to 0.3 s for one
//! picture over a photo. A few worker threads do that while the next frame renders.
use fh6_kit::testing::RgbaImage;
use std::path::Path;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

/// Most worker threads. As many jobs may wait, so at 33 MB for a 4K frame a run holds about 13
/// finished frames at most, plus what the workers make from theirs.
const MAX_WORKERS: usize = 6;

/// What a run reports when a worker died instead of returning an error.
const WORKER_DIED: &str = "a picture-saving thread panicked";

/// One rendered frame to post-process and write; an error names its file.
type Job = Box<dyn FnOnce() -> Result<(), String> + Send>;

/// Writes `img` as a PNG; an error names the file.
pub fn png(img: &RgbaImage, path: &Path) -> Result<(), String> {
    img.save_png(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The workers and their queue. Dropping it, as an early return does, still completes every file
/// handed over before the first error.
pub struct Saver {
    queue: Option<SyncSender<Job>>,
    workers: Vec<JoinHandle<()>>,
    /// The first error. Once it is set, waiting jobs are dropped.
    failure: Arc<Mutex<Option<String>>>,
}

impl Saver {
    /// Half of the processor's threads, 1 to [`MAX_WORKERS`].
    pub fn new() -> std::io::Result<Self> {
        Self::with_workers(thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, MAX_WORKERS)))
    }

    fn with_workers(count: usize) -> std::io::Result<Self> {
        let (queue, jobs) = sync_channel(count);
        let jobs = Arc::new(Mutex::new(jobs));
        let mut saver = Self {
            queue: Some(queue),
            workers: Vec::with_capacity(count),
            failure: Arc::default(),
        };
        for _ in 0..count {
            let (jobs, failure) = (Arc::clone(&jobs), Arc::clone(&saver.failure));
            let worker = thread::Builder::new().name("save-png".into());
            saver.workers.push(worker.spawn(move || work(&jobs, &failure))?);
        }
        Ok(saver)
    }

    /// Hands `job` to the workers, waiting while the queue is full.
    ///
    /// # Errors
    /// The first error of any job so far.
    pub fn save(&self, job: impl FnOnce() -> Result<(), String> + Send + 'static) -> Result<(), String> {
        if let Some(e) = lock(&self.failure).clone() {
            return Err(e);
        }
        match self.queue.as_ref().map(|q| q.send(Box::new(job))) {
            Some(Ok(())) => Ok(()),
            _ => Err(WORKER_DIED.to_string()),
        }
    }

    /// Waits until every file is complete.
    ///
    /// # Errors
    /// The first error of any job.
    pub fn finish(mut self) -> Result<(), String> {
        self.join();
        let failure = lock(&self.failure).take();
        failure.map_or(Ok(()), Err)
    }

    fn join(&mut self) {
        self.queue = None;
        for worker in self.workers.drain(..) {
            if worker.join().is_err() {
                lock(&self.failure).get_or_insert_with(|| WORKER_DIED.to_string());
            }
        }
    }
}

impl Drop for Saver {
    fn drop(&mut self) {
        self.join();
    }
}

fn work(jobs: &Mutex<Receiver<Job>>, failure: &Mutex<Option<String>>) {
    loop {
        // A statement of its own, so the queue is unlocked again while the job runs.
        let next = lock(jobs).recv();
        let Ok(job) = next else { return };
        if lock(failure).is_some() {
            continue;
        }
        if let Err(e) = job() {
            lock(failure).get_or_insert(e);
        }
    }
}

/// No job runs under a lock, so a poisoned one still holds good data.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::Duration;

    /// An empty folder of its own for the test `name`.
    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fh6-save-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp folder");
        dir
    }

    /// A picture that differs for every `seed`, in size and in content.
    fn picture(seed: u32) -> RgbaImage {
        let (width, height) = (64 + seed, 48);
        let pixels = (0..width * height * 4)
            .map(|i| (i.wrapping_mul(seed + 7) >> 3) as u8)
            .collect();
        RgbaImage { width, height, pixels }
    }

    #[test]
    fn the_files_are_the_bytes_save_png_writes() {
        let dir = folder("bytes");
        let saver = Saver::with_workers(4).expect("workers");
        for i in 0..40 {
            let path = dir.join(format!("saver/{i}.png"));
            saver.save(move || png(&picture(i), &path)).expect("handed over");
        }
        saver.finish().expect("all saved");
        for i in 0..40 {
            let direct = dir.join(format!("direct/{i}.png"));
            picture(i).save_png(&direct).expect("direct save");
            let saved = fs::read(dir.join(format!("saver/{i}.png"))).expect("saved file");
            assert!(saved == fs::read(&direct).expect("direct file"), "picture {i} differs");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_first_error_names_its_file_and_stops_the_run() {
        let dir = folder("error");
        // A file where the picture's folder should be.
        fs::write(dir.join("blocked"), b"").expect("blocking file");
        let bad = dir.join("blocked").join("a.png");
        let expected = format!("{}: ", bad.display());
        let saver = Saver::with_workers(1).expect("worker");
        saver.save(move || png(&picture(1), &bad)).expect("handed over");
        // One worker, so the error is known before it takes the next job; a queue of one, so by
        // the fourth hand-over the render loop has it too.
        let late = dir.join("late.png");
        let stopped = (0..4).find_map(|_| {
            let late = late.clone();
            saver.save(move || png(&picture(2), &late)).err()
        });
        assert!(stopped.expect("the run stops").starts_with(&expected));
        assert!(saver.finish().expect_err("the run fails").starts_with(&expected));
        assert!(!late.exists(), "a job after the error still ran");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_early_return_still_completes_every_file() {
        let dir = folder("drop");
        let saver = Saver::with_workers(2).expect("workers");
        for i in 0..8 {
            let path = dir.join(format!("{i}.png"));
            saver
                .save(move || {
                    thread::sleep(Duration::from_millis(20));
                    png(&picture(i), &path)
                })
                .expect("handed over");
        }
        drop(saver);
        for i in 0..8 {
            let saved = RgbaImage::load_png(&dir.join(format!("{i}.png"))).expect("a complete file");
            assert!(saved == picture(i), "picture {i} differs");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_panic_in_a_job_is_an_error() {
        let saver = Saver::with_workers(1).expect("worker");
        saver.save(|| panic!("a job that panics")).expect("handed over");
        assert_eq!(saver.finish().expect_err("the run fails"), WORKER_DIED);
    }
}
