use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;

use crate::kernel::hle::io::SCE_ERROR_ERRNO_ENOENT;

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
}

impl Vfs {
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
            cwd: String::new(),
            fds: HashMap::new(),
            next_fd: 3,
        }
    }

    pub fn mount_game_folder(&mut self, game_path: PathBuf) -> &str {
        let name = game_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap();
        let cwd = format!("ms0:/PSP/GAME/{name}");
        tracing::info!(%cwd, "setting cwd");

        self.handlers
            .insert(cwd.clone(), Box::new(HostFileSystem::new(game_path)));

        self.cwd = cwd;
        &self.cwd
    }

    pub fn open(&mut self, path: &str, flags: u32) -> u32 {
        let resolved = self.resolve(path);
        let Some((handler, rel)) = self.find_handler(&resolved) else {
            tracing::error!(path = %resolved, "file not found");
            return SCE_ERROR_ERRNO_ENOENT;
        };

        let Some(file) = handler.open(rel, flags) else {
            tracing::warn!(path = %resolved, "file does not exist");
            return SCE_ERROR_ERRNO_ENOENT;
        };

        let fd = self.next_fd;
        self.next_fd += 1;

        tracing::info!(fd, path = %resolved, "opening file");
        self.fds.insert(fd, file);

        fd
    }

    pub fn read(&mut self, fd: u32, buffer: &mut [u8]) -> usize {
        self.fds.get_mut(&fd).unwrap().read(buffer)
    }

    pub fn write(&mut self, fd: u32, data: &[u8]) -> usize {
        self.fds.get_mut(&fd).unwrap().write(data)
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
}

trait VfsHandler {
    fn open(&self, path: &str, flags: u32) -> Option<OpenFile>;
}

enum OpenFile {
    Host(std::fs::File),
    Virt(std::io::Cursor<Vec<u8>>),
}

impl OpenFile {
    fn read(&mut self, buffer: &mut [u8]) -> usize {
        match self {
            Self::Host(file) => file.read(buffer).unwrap(),
            Self::Virt(cursor) => unimplemented!(),
        }
    }

    fn write(&mut self, data: &[u8]) -> usize {
        match self {
            Self::Host(file) => {
                file.write_all(data).unwrap();
                data.len()
            }
            Self::Virt(cursor) => unimplemented!(),
        }
    }
}
