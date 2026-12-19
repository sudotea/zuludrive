use std::collections::HashMap;
use std::io::SeekFrom;

use russh_sftp::protocol::{
    Attrs, Data, File, FileAttributes, Handle, Name, OpenFlags, SftpHandle, SftpString, Status, StatusCode, Version,
};
use tokio::io::{AsyncSeekExt, AsyncWriteExt};

use crate::models::node::Node;
use crate::remote_access::drive::{Drive, Entry, FsError, PendingWrite};
use crate::remote_access::paths;

const DIRECTORY_PERMISSIONS: u32 = 0o755;
const FILE_PERMISSIONS: u32 = 0o644;

enum OpenHandle {
    Directory { entries: Vec<File>, is_sent: bool },
    Read(Node),
    Write(PendingWrite),
}

pub struct SftpHandler {
    drive: Drive,
    handles: HashMap<String, OpenHandle>,
    next_handle: u64,
}

impl SftpHandler {
    pub fn new(drive: Drive) -> Self {
        Self {
            drive,
            handles: HashMap::new(),
            next_handle: 1,
        }
    }

    fn store(&mut self, handle: OpenHandle) -> String {
        let key = format!("h{}", self.next_handle);
        self.next_handle += 1;
        self.handles.insert(key.clone(), handle);
        key
    }

    fn ok(id: u32) -> Status {
        Status {
            id,
            status_code: StatusCode::Ok,
            error_message: "Ok".to_string(),
            language_tag: "en-US".to_string(),
        }
    }
}

fn handle_key(handle: &SftpHandle) -> String {
    String::from_utf8_lossy(handle.as_bytes()).into_owned()
}

fn status_for(error: FsError) -> StatusCode {
    match error {
        FsError::NotFound => StatusCode::NoSuchFile,
        FsError::PermissionDenied => StatusCode::PermissionDenied,
        FsError::AlreadyExists => StatusCode::Failure,
        FsError::Failure(message) => {
            tracing::debug!(%message, "SFTP request failed");
            StatusCode::Failure
        }
    }
}

fn root_attributes() -> FileAttributes {
    let mut attributes = FileAttributes::empty();
    attributes.set_dir(true);
    attributes.permissions = Some(attributes.permissions.unwrap_or(0) | DIRECTORY_PERMISSIONS);
    attributes
}

fn attributes_of(node: &Node) -> FileAttributes {
    let mut attributes = FileAttributes::empty();
    if node.is_folder() {
        attributes.set_dir(true);
        attributes.permissions = Some(attributes.permissions.unwrap_or(0) | DIRECTORY_PERMISSIONS);
    } else {
        attributes.set_regular(true);
        attributes.permissions = Some(attributes.permissions.unwrap_or(0) | FILE_PERMISSIONS);
        attributes.size = Some(node.size_bytes.max(0) as u64);
    }
    let modified = node.updated_at.max(0) as u32;
    attributes.mtime = Some(modified);
    attributes.atime = Some(modified);
    attributes
}

fn entry_attributes(entry: &Entry) -> FileAttributes {
    match entry {
        Entry::Root => root_attributes(),
        Entry::Item(node) => attributes_of(node),
    }
}

impl russh_sftp::server::Handler for SftpHandler {
    type Error = StatusCode;

    fn unimplemented(&self) -> Self::Error {
        StatusCode::OpUnsupported
    }

    async fn init(&mut self, _version: u32, _extensions: HashMap<String, String>) -> Result<Version, Self::Error> {
        Ok(Version::new())
    }

    async fn realpath(&mut self, id: u32, path: SftpString) -> Result<Name, Self::Error> {
        let normalized = paths::display(&paths::segments(&path));
        Ok(Name {
            id,
            files: vec![File::dummy(normalized)],
        })
    }

    async fn stat(&mut self, id: u32, path: SftpString) -> Result<Attrs, Self::Error> {
        let entry = self.drive.lookup(&paths::segments(&path)).await.map_err(status_for)?;
        Ok(Attrs {
            id,
            attrs: entry_attributes(&entry),
        })
    }

    async fn lstat(&mut self, id: u32, path: SftpString) -> Result<Attrs, Self::Error> {
        self.stat(id, path).await
    }

    async fn fstat(&mut self, id: u32, handle: SftpHandle) -> Result<Attrs, Self::Error> {
        let attrs = match self.handles.get(&handle_key(&handle)) {
            Some(OpenHandle::Read(node)) => attributes_of(node),
            Some(OpenHandle::Directory { .. }) => root_attributes(),
            Some(OpenHandle::Write(pending)) => {
                let mut attributes = FileAttributes::empty();
                attributes.set_regular(true);
                attributes.size = pending.file.metadata().await.ok().map(|metadata| metadata.len());
                attributes
            }
            None => return Err(StatusCode::Failure),
        };
        Ok(Attrs { id, attrs })
    }

    async fn setstat(&mut self, id: u32, _path: SftpString, _attrs: FileAttributes) -> Result<Status, Self::Error> {
        Ok(Self::ok(id))
    }

    async fn fsetstat(&mut self, id: u32, _handle: SftpHandle, _attrs: FileAttributes) -> Result<Status, Self::Error> {
        Ok(Self::ok(id))
    }

    async fn opendir(&mut self, id: u32, path: SftpString) -> Result<Handle, Self::Error> {
        let children = self.drive.list(&paths::segments(&path)).await.map_err(status_for)?;
        let entries = children
            .iter()
            .map(|node| File::new(node.name.clone(), attributes_of(node)))
            .collect();
        let key = self.store(OpenHandle::Directory { entries, is_sent: false });
        Ok(Handle { id, handle: key.into() })
    }

    async fn readdir(&mut self, id: u32, handle: SftpHandle) -> Result<Name, Self::Error> {
        match self.handles.get_mut(&handle_key(&handle)) {
            Some(OpenHandle::Directory { entries, is_sent }) if !*is_sent => {
                *is_sent = true;
                Ok(Name {
                    id,
                    files: std::mem::take(entries),
                })
            }
            Some(OpenHandle::Directory { .. }) => Err(StatusCode::Eof),
            _ => Err(StatusCode::Failure),
        }
    }

    async fn open(
        &mut self,
        id: u32,
        filename: SftpString,
        pflags: OpenFlags,
        _attrs: FileAttributes,
    ) -> Result<Handle, Self::Error> {
        let segments = paths::segments(&filename);
        let wants_write = pflags.contains(OpenFlags::WRITE)
            || pflags.contains(OpenFlags::CREATE)
            || pflags.contains(OpenFlags::APPEND)
            || pflags.contains(OpenFlags::TRUNCATE);

        let handle = if wants_write {
            let existing = self.drive.lookup(&segments).await;
            if pflags.contains(OpenFlags::EXCLUDE) && existing.is_ok() {
                return Err(StatusCode::Failure);
            }
            if matches!(existing, Ok(Entry::Root)) || matches!(&existing, Ok(Entry::Item(node)) if node.is_folder()) {
                return Err(StatusCode::Failure);
            }
            let keep_existing = !pflags.contains(OpenFlags::TRUNCATE);
            let pending = self.drive.start_write(&segments, keep_existing).await.map_err(status_for)?;
            OpenHandle::Write(pending)
        } else {
            match self.drive.lookup(&segments).await.map_err(status_for)? {
                Entry::Item(node) if node.is_file() => OpenHandle::Read(node),
                _ => return Err(StatusCode::Failure),
            }
        };
        let key = self.store(handle);
        Ok(Handle { id, handle: key.into() })
    }

    async fn read(&mut self, id: u32, handle: SftpHandle, offset: u64, len: u32) -> Result<Data, Self::Error> {
        let Some(OpenHandle::Read(node)) = self.handles.get(&handle_key(&handle)) else {
            return Err(StatusCode::Failure);
        };
        let node = node.clone();
        let data = self.drive.read(&node, offset, len).await.map_err(status_for)?;
        if data.is_empty() {
            return Err(StatusCode::Eof);
        }
        Ok(Data { id, data })
    }

    async fn write(&mut self, id: u32, handle: SftpHandle, offset: u64, data: Vec<u8>) -> Result<Status, Self::Error> {
        let Some(OpenHandle::Write(pending)) = self.handles.get_mut(&handle_key(&handle)) else {
            return Err(StatusCode::Failure);
        };
        pending.file.seek(SeekFrom::Start(offset)).await.map_err(|_| StatusCode::Failure)?;
        pending.file.write_all(&data).await.map_err(|_| StatusCode::Failure)?;
        Ok(Self::ok(id))
    }

    async fn close(&mut self, id: u32, handle: SftpHandle) -> Result<Status, Self::Error> {
        match self.handles.remove(&handle_key(&handle)) {
            Some(OpenHandle::Write(pending)) => {
                self.drive.finish_write(pending).await.map_err(status_for)?;
                Ok(Self::ok(id))
            }
            Some(_) => Ok(Self::ok(id)),
            None => Err(StatusCode::Failure),
        }
    }

    async fn mkdir(&mut self, id: u32, path: SftpString, _attrs: FileAttributes) -> Result<Status, Self::Error> {
        self.drive.make_folder(&paths::segments(&path)).await.map_err(status_for)?;
        Ok(Self::ok(id))
    }

    async fn rmdir(&mut self, id: u32, path: SftpString) -> Result<Status, Self::Error> {
        self.drive.trash(&paths::segments(&path), true).await.map_err(status_for)?;
        Ok(Self::ok(id))
    }

    async fn remove(&mut self, id: u32, filename: SftpString) -> Result<Status, Self::Error> {
        self.drive.trash(&paths::segments(&filename), false).await.map_err(status_for)?;
        Ok(Self::ok(id))
    }

    async fn rename(&mut self, id: u32, oldpath: SftpString, newpath: SftpString) -> Result<Status, Self::Error> {
        self.drive
            .rename(&paths::segments(&oldpath), &paths::segments(&newpath))
            .await
            .map_err(status_for)?;
        Ok(Self::ok(id))
    }
}

impl Drop for SftpHandler {
    fn drop(&mut self) {
        for (_, handle) in self.handles.drain() {
            if let OpenHandle::Write(pending) = handle {
                let temp_path = pending.temp_path.clone();
                drop(pending);
                let _ = std::fs::remove_file(temp_path);
            }
        }
    }
}
