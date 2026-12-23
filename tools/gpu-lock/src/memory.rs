//! The memory limit of a job (`run --memory-gb`), and the most memory it had in use.
//!
//! On 2026-12-22 a test that looped without end took 47 GB in two minutes, and the PC had none left
//! for anybody. So a run puts itself into a Windows group with a limit before it starts its job, and
//! everything the job starts is in it too. What WSL does is not (its virtual machine has a limit of
//! its own), nor is a server that already ran. Elsewhere than on Windows there is no limit.

/// One GB, as `--memory-gb` and the log count it.
const GB: f64 = 1_073_741_824.0;

/// `--memory-gb` in bytes.
#[must_use]
pub fn bytes(gb: f64) -> u64 {
    // A float becomes the nearest whole number that a `u64` can hold.
    (gb * GB) as u64
}

/// Bytes as people read them: `24 GB`, `0.5 GB`, `41 MB`.
fn in_gb(bytes: u64) -> String {
    let gb = bytes as f64 / GB;
    if gb < 0.1 {
        return format!("{} MB", bytes >> 20);
    }
    let text = format!("{gb:.1}");
    format!("{} GB", text.strip_suffix(".0").unwrap_or(&text))
}

/// The limit on a run's job.
#[derive(Debug)]
pub struct Memory {
    limit: u64,
    #[cfg(windows)]
    group: std::io::Result<fh6_win::job::MemoryLimit>,
}

impl Memory {
    /// Limits this run, and with it the job it starts next, to `limit` bytes.
    #[must_use]
    pub fn limit(limit: u64) -> Self {
        Self {
            limit,
            #[cfg(windows)]
            group: fh6_win::job::MemoryLimit::on_this_program(limit),
        }
    }

    /// The most memory the job has had in use at once, in bytes.
    fn most(&self) -> Option<u64> {
        #[cfg(windows)]
        {
            self.group.as_ref().ok()?.most_used().ok()
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    /// For the log's `released` line.
    #[must_use]
    pub fn note(&self) -> String {
        #[cfg(windows)]
        if let Err(error) = &self.group {
            return format!("; it ran without a memory limit: {error}");
        }
        self.most()
            .map_or_else(String::new, |most| format!("; {} of memory at once", in_gb(most)))
    }

    /// What to tell the caller of a job that failed, when its memory may be why: it had at least half
    /// of its limit. A list that grows asks for twice what it has, so it is refused from there on.
    #[must_use]
    pub fn hint(&self) -> Option<String> {
        let most = self.most()?;
        (most >= self.limit / 2).then(|| {
            format!(
                "the job failed after it had {} of memory in use at once, and its limit is {}. A loop without end? If it needs more, raise the limit with --memory-gb",
                in_gb(most),
                in_gb(self.limit)
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limit_reads_as_people_write_it() {
        assert_eq!(in_gb(bytes(24.0)), "24 GB");
        assert_eq!(in_gb(bytes(0.5)), "0.5 GB");
        assert_eq!(in_gb(3_435_973_837), "3.2 GB");
        assert_eq!(in_gb(41 << 20), "41 MB", "not 0 GB");
        assert_eq!(bytes(0.5), 1 << 29);
    }
}
