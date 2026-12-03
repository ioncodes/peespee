use std::collections::HashMap;
use std::io::{Cursor, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::Address;
use crate::format::Iso;
use crate::format::iso::IsoSlice;
use crate::kernel::hle::io::{SCE_ERROR_ERRNO_ENOENT, SCE_KERNEL_ERROR_BADF};

const SCE_O_RDONLY: u32 = 0x0001;
const SCE_O_WRONLY: u32 = 0x0002;
const SCE_O_APPEND: u32 = 0x0100;
const SCE_O_CREAT: u32 = 0x0200;
const SCE_O_TRUNC: u32 = 0x0400;

pub struct Vfs {
    handlers: HashMap<String, Box<dyn VfsHandler>>,
    cwd: String,
    fds: HashMap<u32, OpenFile>,
    next_fd: u32,
    async_state: HashMap<u32, AsyncRequest>,
}

impl Vfs {
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
            cwd: String::new(),
            fds: HashMap::new(),
            next_fd: 3,
            async_state: HashMap::new(),
        }
    }

    pub fn mount_game_folder(&mut self, game_path: &Path, buffer: &[u8]) -> &str {
        let crc = crc32fast::hash(buffer);
        let cwd = format!("ms0:/PSP/GAME/{crc:08X}");
        tracing::info!(%cwd, "setting cwd");

        let folder = game_path.parent().unwrap().to_path_buf();
        self.handlers
            .insert(cwd.clone(), Box::new(HostFileSystem::new(folder)));

        self.cwd = cwd;
        &self.cwd
    }

    pub fn mount_disc(&mut self, iso: Iso) {
        self.handlers.insert(String::from("disc0:"), Box::new(iso));
    }

    pub fn open(&mut self, path: &str, flags: u32) -> u32 {
        let resolved = self.resolve(path);
        let Some((handler, rel)) = self.find_handler(&resolved) else {
            tracing::error!(path = %resolved, "file not found");
            return SCE_ERROR_ERRNO_ENOENT;
        };

        let Some(file) = handler.open(rel, flags) else {
            tracing::debug!(path = %resolved, "file does not exist");
            return SCE_ERROR_ERRNO_ENOENT;
        };

        let fd = self.insert(file);
        tracing::debug!(fd, path = %resolved, "opening file");

        fd
    }

    pub fn open_directory(&mut self, path: &str) -> u32 {
        let resolved = self.resolve(path);
        if !self.is_directory(&resolved) {
            tracing::debug!(path = %resolved, "directory does not exist");
            return SCE_ERROR_ERRNO_ENOENT;
        }

        let fd = self.insert(OpenFile::Directory);
        tracing::debug!(fd, path = %resolved, "opening directory");

        fd
    }

    pub fn status(&self, path: &str) -> Option<FileStatus> {
        let resolved = self.resolve(path);
        let (handler, rel) = self.find_handler(&resolved)?;
        handler.status(rel)
    }

    pub fn read(&mut self, fd: u32, buffer: &mut [u8]) -> usize {
        self.fds.get_mut(&fd).unwrap().read(buffer)
    }

    pub fn write(&mut self, fd: u32, data: &[u8]) -> usize {
        self.fds.get_mut(&fd).unwrap().write(data)
    }

    pub fn cwd(&mut self, path: &str) -> u32 {
        let resolved = self.resolve(path);
        if !self.is_directory(&resolved) {
            return SCE_ERROR_ERRNO_ENOENT;
        }

        self.cwd = resolved;
        0
    }

    pub fn close(&mut self, fd: u32) -> u32 {
        if self.fds.remove(&fd).is_some() {
            0
        } else {
            SCE_KERNEL_ERROR_BADF
        }
    }

    pub fn seek(&mut self, fd: u32, offset: i64, whence: u32) -> u64 {
        if let Some(file) = self.fds.get_mut(&fd) {
            file.seek(offset, whence)
        } else {
            SCE_KERNEL_ERROR_BADF as u64
        }
    }

    pub fn fd_exists(&self, fd: u32) -> bool {
        self.fds.contains_key(&fd)
    }

    pub fn begin_async(&mut self, fd: u32, operation: AsyncOperation) {
        self.async_state.insert(
            fd,
            AsyncRequest {
                operation,
                result: 0,
                running: true,
                address: None,
            },
        );
    }

    pub fn finish_async(&mut self, fd: u32, result: i64) {
        if let Some(async_request) = self.async_state.get_mut(&fd) {
            async_request.result = result;
            async_request.running = false;
        }
    }

    pub fn async_request(&self, fd: u32) -> Option<&AsyncRequest> {
        self.async_state.get(&fd)
    }

    pub fn async_request_mut(&mut self, fd: u32) -> Option<&mut AsyncRequest> {
        self.async_state.get_mut(&fd)
    }

    pub fn collect_async(&mut self, fd: u32) {
        let request = self.async_state.remove(&fd).unwrap();
        if matches!(request.operation, AsyncOperation::Close) {
            self.fds.remove(&fd);
        }
    }

    fn insert(&mut self, file: OpenFile) -> u32 {
        let fd = self.next_fd;
        self.next_fd += 1;
        self.fds.insert(fd, file);
        fd
    }

    fn is_directory(&self, resolved: &str) -> bool {
        self.find_handler(resolved)
            .is_some_and(|(handler, rel)| handler.is_directory(rel))
    }

    fn resolve(&self, path: &str) -> String {
        let normalized = path.replace('\\', "/");
        let (device, raw_path) = match normalized.split_once(':') {
            Some((device, rest)) => (device, rest.to_string()),
            None => {
                let (device, cwd_rest) = self.cwd.split_once(':').unwrap();
                let joined = if normalized.starts_with('/') {
                    normalized
                } else {
                    format!("{cwd_rest}/{normalized}")
                };
                (device, joined)
            }
        };

        let mut segments = Vec::new();
        for part in raw_path.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    segments.pop();
                }
                name => segments.push(name),
            }
        }

        format!("{device}:/{}", segments.join("/"))
    }

    fn find_handler<'a>(&'a self, path: &'a str) -> Option<(&'a dyn VfsHandler, &'a str)> {
        self.handlers
            .iter()
            .filter_map(|(mount, handler)| {
                let rel = strip_mount(path, mount)?;
                Some((mount.len(), handler.as_ref(), rel))
            })
            .max_by_key(|(len, _, _)| *len)
            .map(|(_, handler, rel)| (handler, rel))
    }
}

fn strip_mount<'a>(path: &'a str, mount: &str) -> Option<&'a str> {
    let rest = path.strip_prefix(mount)?;
    if rest.is_empty() {
        Some("")
    } else {
        rest.strip_prefix('/')
    }
}

struct HostFileSystem {
    root: PathBuf,
}

impl HostFileSystem {
    fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

impl VfsHandler for HostFileSystem {
    fn open(&self, path: &str, flags: u32) -> Option<OpenFile> {
        let supported = SCE_O_RDONLY | SCE_O_WRONLY | SCE_O_APPEND | SCE_O_CREAT | SCE_O_TRUNC;
        if flags & !supported != 0 {
            unimplemented!("sceIoOpen flags {flags:#010X} for {path}");
        }

        let file = std::fs::OpenOptions::new()
            .read(flags & SCE_O_RDONLY != 0)
            .write(flags & SCE_O_WRONLY != 0)
            .append(flags & SCE_O_APPEND != 0)
            .create(flags & SCE_O_CREAT != 0)
            .truncate(flags & SCE_O_TRUNC != 0)
            .open(self.root.join(path));

        match file {
            Ok(file) => Some(OpenFile::Host(file)),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => panic!("failed to open {path} with flags {flags:#010X}: {error}"),
        }
    }

    fn is_directory(&self, path: &str) -> bool {
        self.root.join(path).is_dir()
    }

    fn status(&self, path: &str) -> Option<FileStatus> {
        let metadata = std::fs::metadata(self.root.join(path)).ok()?;
        Some(FileStatus {
            directory: metadata.is_dir(),
            size: metadata.len(),
            sector: 0,
        })
    }
}

impl VfsHandler for Iso {
    fn open(&self, path: &str, flags: u32) -> Option<OpenFile> {
        if flags != SCE_O_RDONLY {
            tracing::error!(
                path,
                flags = format_args!("{flags:#010X}"),
                "unsupported sceIoOpen flags on a disc, opening read-only"
            );
        }

        if let Some(s) = path.strip_prefix("sce_lbn") {
            let parts: Vec<&str> = s.split("_size").collect();
            let lba = u32::from_str_radix(parts[0].trim_start_matches("0x"), 16).unwrap();
            let size = u32::from_str_radix(parts[1].trim_start_matches("0x"), 16).unwrap();
            return Some(OpenFile::Disc(Cursor::new(
                self.sectors(lba, size as usize),
            )));
        }

        Iso::open(self, path).map(|file| OpenFile::Disc(Cursor::new(file)))
    }

    fn is_directory(&self, path: &str) -> bool {
        Iso::is_directory(self, path)
    }

    fn status(&self, path: &str) -> Option<FileStatus> {
        let lba = self.sector(path)?;
        let range = self.file_range(path)?;

        Some(FileStatus {
            directory: self.is_directory(path),
            size: range.len() as u64,
            sector: lba,
        })
    }
}

trait VfsHandler {
    fn open(&self, path: &str, flags: u32) -> Option<OpenFile>;
    fn is_directory(&self, path: &str) -> bool;
    fn status(&self, path: &str) -> Option<FileStatus>;
}

enum OpenFile {
    Host(std::fs::File),
    Disc(Cursor<IsoSlice>),
    Directory,
}

impl OpenFile {
    fn read(&mut self, buffer: &mut [u8]) -> usize {
        match self {
            Self::Host(file) => file.read(buffer).unwrap(),
            Self::Disc(cursor) => cursor.read(buffer).unwrap(),
            Self::Directory => unimplemented!("sceIoRead on a directory descriptor"),
        }
    }

    fn write(&mut self, data: &[u8]) -> usize {
        match self {
            Self::Host(file) => {
                file.write_all(data).unwrap();
                data.len()
            }
            Self::Disc(_) => {
                tracing::error!("unsupported sceIoWrite to a disc file");
                0
            }
            Self::Directory => unimplemented!("sceIoWrite on a directory descriptor"),
        }
    }

    fn seek(&mut self, offset: i64, whence: u32) -> u64 {
        let position = match whence {
            0 => SeekFrom::Start(offset as u64),
            1 => SeekFrom::Current(offset),
            2 => SeekFrom::End(offset),
            _ => unimplemented!("sceIoLseek with whence {whence}"),
        };

        match self {
            Self::Host(file) => file.seek(position).unwrap(),
            Self::Disc(cursor) => cursor.seek(position).unwrap(),
            Self::Directory => unimplemented!("sceIoLseek on a directory descriptor"),
        }
    }
}

pub struct FileStatus {
    pub directory: bool,
    pub size: u64,
    pub sector: u32,
}

pub struct AsyncRequest {
    pub operation: AsyncOperation,
    pub result: i64,
    pub running: bool,
    pub address: Option<Address>,
}

pub enum AsyncOperation {
    Open,
    Read { data: Address, size: u32 },
    Write { data: Address, size: u32 },
    Seek { offset: i64, whence: u32 },
    Close,
}
