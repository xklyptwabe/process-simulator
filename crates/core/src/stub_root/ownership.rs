use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use serde::{Deserialize, Deserializer, Serialize};
use windows_sys::Win32::Storage::FileSystem::{
    FileDispositionInfo, GetFileInformationByHandle, SetFileInformationByHandle,
    BY_HANDLE_FILE_INFORMATION, DELETE, FILE_DISPOSITION_INFO, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_SHARE_READ,
};

use crate::stub::STUB_EXE;
use crate::Error;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(super) struct FileStamp {
    volume: u32,
    index: u64,
    modified: Option<u64>,
    size: u64,
}

impl FileStamp {
    fn from_handle(file: &File) -> io::Result<Self> {
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: the file stays open and info is writable throughout the call.
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let metadata = file.metadata()?;
        Ok(Self {
            volume: info.dwVolumeSerialNumber,
            index: (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
            modified: Some(metadata.last_write_time()),
            size: metadata.len(),
        })
    }

    fn verified(&self, mut file: &File) -> io::Result<Option<Self>> {
        let current = Self::from_handle(file)?;
        if self.modified.is_some() {
            return Ok((*self == current).then_some(current));
        }
        // Until the writer closes the timestamp isn't final. Verify the image as well as its ID.
        if self.volume != current.volume
            || self.index != current.index
            || current.size != STUB_EXE.len() as u64
        {
            return Ok(None);
        }
        let mut image = Vec::with_capacity(STUB_EXE.len());
        file.read_to_end(&mut image)?;
        Ok((image == STUB_EXE).then_some(current))
    }
}

type Entries = BTreeMap<String, Option<FileStamp>>;

pub(super) fn read_entries<'de, D: Deserializer<'de>>(input: D) -> Result<Entries, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Files {
        Recorded(Entries),
        Legacy(Vec<String>),
    }
    Files::deserialize(input).map(|files| match files {
        Files::Recorded(entries) => entries,
        Files::Legacy(paths) => paths.into_iter().map(|path| (path, None)).collect(),
    })
}

pub(super) fn create(path: &Path) -> crate::Result<FileStamp> {
    let mut writer = OpenOptions::new()
        .write(true)
        .create_new(true)
        .access_mode(FILE_GENERIC_WRITE | DELETE)
        .share_mode(0)
        .open(path)
        .map_err(|error| match error.kind() {
            io::ErrorKind::AlreadyExists => Error::Collision(path.to_owned()),
            _ => Error::Io(error),
        })?;
    let written = writer
        .write_all(STUB_EXE)
        .and_then(|_| FileStamp::from_handle(&writer));
    let mut created = written.inspect_err(|_| {
        let _ = delete(&writer);
    })?;
    created.modified = None;
    Ok(created)
}

pub(super) fn lock_for_launch(path: &Path, stamp: &mut FileStamp) -> crate::Result<File> {
    let reader = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    *stamp = stamp
        .verified(&reader)?
        .ok_or_else(|| Error::Collision(path.to_owned()))?;
    Ok(reader)
}

pub(super) fn remove(path: &Path, recorded: Option<FileStamp>) -> crate::Result<()> {
    let Some(recorded) = recorded else {
        return if path.try_exists()? {
            Err(Error::Collision(path.to_owned()))
        } else {
            Ok(())
        };
    };
    let file = match OpenOptions::new()
        .access_mode(FILE_GENERIC_READ | DELETE)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    if recorded.verified(&file)?.is_some() {
        delete(&file)?;
    }
    Ok(())
}

fn delete(file: &File) -> io::Result<()> {
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: this marks the verified open file for deletion, even if the path changes.
    let deleted = unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfo,
            std::ptr::from_ref(&disposition).cast(),
            size_of_val(&disposition) as u32,
        )
    };
    if deleted == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
