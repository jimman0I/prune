//! Whether anything an uninstaller started is still running.
//!
//! A job object rather than the process tree: an uninstaller that copies
//! itself elsewhere, starts the copy and exits leaves a child whose parent is
//! gone, and a list of processes taken after that cannot say whose it was.
//! Everything a process of the job starts is in the job too. Nothing here ends
//! a process: closing the job leaves them running.
use std::process::Child;

#[cfg(windows)]
mod platform {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::process::Child;

    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_BREAKAWAY_OK,
        JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectBasicAccountingInformation, JobObjectExtendedLimitInformation, QueryInformationJobObject,
        SetInformationJobObject,
    };

    pub struct Job(OwnedHandle);

    impl Job {
        fn handle(&self) -> HANDLE {
            HANDLE(self.0.as_raw_handle())
        }

        pub fn new() -> Option<Job> {
            // SAFETY: an unnamed job, owned from here on.
            let job = unsafe { Job(OwnedHandle::from_raw_handle(CreateJobObjectW(None, None).ok()?.0)) };
            // Without this a program that asks to start outside its job, as
            // some updaters do, could not start at all.
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_BREAKAWAY_OK;
            // SAFETY: the structure the class names, with its size.
            unsafe {
                SetInformationJobObject(
                    job.handle(),
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size_of_val(&limits) as u32,
                )
                .ok()?;
            }
            Some(job)
        }

        pub fn adopt(&self, child: &Child) {
            // SAFETY: both handles are open. A refusal leaves the job empty,
            // which reads as nothing running.
            let _ = unsafe { AssignProcessToJobObject(self.handle(), HANDLE(child.as_raw_handle())) };
        }

        pub fn is_working(&self) -> bool {
            let mut now = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
            // SAFETY: the structure the class names, with its size.
            let read = unsafe {
                QueryInformationJobObject(
                    Some(self.handle()),
                    JobObjectBasicAccountingInformation,
                    (&raw mut now).cast(),
                    size_of_val(&now) as u32,
                    None,
                )
            };
            read.is_ok() && now.ActiveProcesses > 0
        }
    }
}

#[cfg(not(windows))]
mod platform {
    pub struct Job;
    impl Job {
        pub fn new() -> Option<Job> {
            None
        }
        pub fn adopt(&self, _: &std::process::Child) {}
        pub fn is_working(&self) -> bool {
            false
        }
    }
}

/// An uninstaller and everything it starts.
pub struct Family(platform::Job);

impl Family {
    /// `None` when Windows gives no job: the run then goes by the entry alone.
    pub fn new() -> Option<Family> {
        platform::Job::new().map(Family)
    }

    /// Called right after the start, before the process has started another.
    pub fn adopt(&self, child: &Child) {
        self.0.adopt(child);
    }

    pub fn is_working(&self) -> bool {
        self.0.is_working()
    }
}
