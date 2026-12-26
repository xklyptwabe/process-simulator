use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows_sys::Win32::System::JobObjects::{
    CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, DeleteProcThreadAttributeList, InitializeProcThreadAttributeList,
    TerminateProcess, UpdateProcThreadAttribute, WaitForSingleObject, EXTENDED_STARTUPINFO_PRESENT,
    INFINITE, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_JOB_LIST, STARTUPINFOEXW,
};

pub(crate) struct KillOnCloseJob(OwnedHandle);
pub(crate) struct StubProcess(OwnedHandle);

impl KillOnCloseJob {
    pub(crate) fn new() -> io::Result<Self> {
        // SAFETY: both arguments may be null.
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the handle was just created and nothing else owns it.
        let job = Self(unsafe { OwnedHandle::from_raw_handle(handle) });

        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: the pointer and length match the information class.
        let set = unsafe {
            SetInformationJobObject(
                job.0.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&limits).cast(),
                size_of_val(&limits) as u32,
            )
        };
        if set == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(job)
    }

    pub(crate) fn launch(&self, path: &Path) -> io::Result<StubProcess> {
        let image: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let job = self.0.as_raw_handle();
        let mut size = 0;
        // SAFETY: a null list queries the required buffer size.
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size) };
        let mut buffer = vec![0usize; size.div_ceil(size_of::<usize>())];
        let list = buffer.as_mut_ptr().cast();
        // SAFETY: the aligned buffer lives until the list is deleted below.
        if unsafe { InitializeProcThreadAttributeList(list, 1, 0, &mut size) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut startup = STARTUPINFOEXW::default();
        startup.StartupInfo.cb = size_of_val(&startup) as u32;
        startup.lpAttributeList = list;
        let mut process = PROCESS_INFORMATION::default();
        // Assign at creation so a crash between spawn and assignment cannot orphan the Stub.
        // SAFETY: the job handle, list, image and both structures outlive both calls.
        let created = unsafe {
            UpdateProcThreadAttribute(
                list,
                0,
                PROC_THREAD_ATTRIBUTE_JOB_LIST as usize,
                std::ptr::from_ref(&job).cast(),
                size_of_val(&job),
                null_mut(),
                null(),
            ) != 0
                && CreateProcessW(
                    image.as_ptr(),
                    null_mut(),
                    null(),
                    null(),
                    0,
                    EXTENDED_STARTUPINFO_PRESENT,
                    null(),
                    null(),
                    &startup.StartupInfo,
                    &mut process,
                ) != 0
        };
        let error = (!created).then(io::Error::last_os_error);
        // SAFETY: the list was initialised successfully and is no longer in use.
        unsafe { DeleteProcThreadAttributeList(list) };
        if let Some(error) = error {
            return Err(error);
        }
        // SAFETY: CreateProcessW transferred ownership of both handles to us.
        unsafe {
            drop(OwnedHandle::from_raw_handle(process.hThread));
            Ok(StubProcess(OwnedHandle::from_raw_handle(process.hProcess)))
        }
    }
}

impl StubProcess {
    pub(crate) fn exited(&self) -> bool {
        // SAFETY: the process handle is open while borrowed.
        unsafe { WaitForSingleObject(self.0.as_raw_handle(), 0) == WAIT_OBJECT_0 }
    }

    pub(crate) fn stop(&self) -> io::Result<()> {
        let process = self.0.as_raw_handle();
        // SAFETY: the process handle remains open until termination completes.
        unsafe {
            if TerminateProcess(process, 0) == 0 {
                let error = io::Error::last_os_error();
                if WaitForSingleObject(process, 0) == WAIT_TIMEOUT {
                    return Err(error);
                }
            }
            if WaitForSingleObject(process, INFINITE) != WAIT_OBJECT_0 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }
}
