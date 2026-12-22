//! A limit on the memory that this program and everything it starts may have in use together: a
//! Windows job object. `gpu-lock run` sets one, so that a test that loops without end cannot take
//! the memory of everybody else on the PC.
//!
//! The calls and their structures are declared here, as `winnt.h` and `jobapi2.h` have them: one
//! more feature of the `windows` crate would build that crate, and `wgpu` on top of it, again in
//! every worktree.

use std::ffi::c_void;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

/// `JobObjectExtendedLimitInformation`, the class of [`ExtendedLimits`].
const EXTENDED_LIMITS: i32 = 9;

/// `JOB_OBJECT_LIMIT_JOB_MEMORY`: [`ExtendedLimits::job_memory`] counts.
const LIMIT_JOB_MEMORY: u32 = 0x0200;

/// `JOBOBJECT_BASIC_LIMIT_INFORMATION`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct BasicLimits {
    process_time: i64,
    job_time: i64,
    flags: u32,
    smallest_working_set: usize,
    largest_working_set: usize,
    processes: u32,
    affinity: usize,
    priority_class: u32,
    scheduling_class: u32,
}

/// `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`, with `IO_COUNTERS` as its six numbers.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct ExtendedLimits {
    basic: BasicLimits,
    io: [u64; 6],
    process_memory: usize,
    job_memory: usize,
    peak_process_memory: usize,
    peak_job_memory: usize,
}

/// The size Windows expects with [`EXTENDED_LIMITS`].
const SIZE: u32 = size_of::<ExtendedLimits>() as u32;

#[cfg(target_pointer_width = "64")]
const _: () = assert!(size_of::<BasicLimits>() == 64 && SIZE == 144);

#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(security: *const c_void, name: *const u16) -> *mut c_void;
    fn SetInformationJobObject(job: *mut c_void, class: i32, limits: *const ExtendedLimits, size: u32) -> i32;
    fn QueryInformationJobObject(
        job: *mut c_void,
        class: i32,
        limits: *mut ExtendedLimits,
        size: u32,
        written: *mut u32,
    ) -> i32;
    fn AssignProcessToJobObject(job: *mut c_void, process: *mut c_void) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
}

/// This program, and every program it starts from now on, as one group with a memory limit.
#[derive(Debug)]
pub struct MemoryLimit {
    group: OwnedHandle,
}

impl MemoryLimit {
    /// Puts this program into a group that may have at most `bytes` in use at once, in RAM and in
    /// the pagefile together. Windows refuses the group any memory past that, and a program that
    /// is refused memory nearly always ends there. The limit holds until this program ends.
    ///
    /// No program may leave the group (`JOB_OBJECT_LIMIT_BREAKAWAY_OK` is not set): Git's bash
    /// takes everything it starts out of a group that allows it, so a script would have no limit.
    ///
    /// # Errors
    ///
    /// When Windows does not make the group, or does not take this program into it.
    pub fn on_this_program(bytes: u64) -> io::Result<Self> {
        // SAFETY: null for both means the default security and no name.
        let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `raw` is the handle of the job object just made, and nothing else owns it.
        let group = unsafe { OwnedHandle::from_raw_handle(raw) };
        let limits = ExtendedLimits {
            basic: BasicLimits {
                flags: LIMIT_JOB_MEMORY,
                ..BasicLimits::default()
            },
            job_memory: usize::try_from(bytes).unwrap_or(usize::MAX),
            ..ExtendedLimits::default()
        };
        // SAFETY: `group` is an open job object, and `limits` is the structure of this class and `SIZE` its size.
        if unsafe { SetInformationJobObject(group.as_raw_handle(), EXTENDED_LIMITS, &limits, SIZE) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `group` is an open job object, and GetCurrentProcess returns a handle that is always valid.
        if unsafe { AssignProcessToJobObject(group.as_raw_handle(), GetCurrentProcess()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { group })
    }

    /// The most memory in bytes that the group has had in use at once so far.
    ///
    /// # Errors
    ///
    /// When Windows does not say.
    pub fn most_used(&self) -> io::Result<u64> {
        let mut limits = ExtendedLimits::default();
        // SAFETY: `group` is an open job object, `limits` is the writable structure of this class
        // and `SIZE` its size, and the last pointer may be null.
        let read = unsafe {
            QueryInformationJobObject(
                self.group.as_raw_handle(),
                EXTENDED_LIMITS,
                &mut limits,
                SIZE,
                std::ptr::null_mut(),
            )
        };
        if read == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(u64::try_from(limits.peak_job_memory).unwrap_or(u64::MAX))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The refusal itself is tested in `tools/gpu-lock`, on a program of its own: this limit is far
    /// above what these tests use, because it holds for all of them.
    #[test]
    fn the_group_knows_the_most_memory_it_had() {
        const MB: u64 = 1 << 20;
        let limit = MemoryLimit::on_this_program(1 << 40).unwrap();
        let kept = std::hint::black_box(vec![1_u8; 200 << 20]);
        assert!(limit.most_used().unwrap() >= 200 * MB);
        drop(kept);
        let most = limit.most_used().unwrap();
        assert!(most >= 200 * MB, "the most it had, not what it has now: {most}");
    }
}
