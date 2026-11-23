use std::collections::HashMap;
use std::path::PathBuf;

use crate::kernel::hle::io::SCE_ERROR_ERRNO_ENOENT;

pub struct Vfs {
    handlers: HashMap<String, Box<dyn VfsHandler>>,
    cwd: String,
    fds: HashMap<u32, String>,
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

    pub fn mount_game_folder(&mut self, game_path: PathBuf) {
        let name = game_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap();
        let cwd = format!("ms0:/PSP/GAME/{name}");
        tracing::info!(%cwd, "setting cwd");

        self.handlers
            .insert(cwd.clone(), Box::new(HostFileSystem::new(game_path)));

        self.cwd = cwd;
    }

    pub fn open(&mut self, path: &str) -> u32 {
        let resolved = self.resolve(path);
        let handler = self.find_handler(&resolved);

        if handler.is_none() {
            tracing::error!(path = %resolved, "file not found");
            return SCE_ERROR_ERRNO_ENOENT;
        }

        let (handler, rel) = handler.unwrap();
        if !handler.exists(rel) {
            tracing::warn!(path = %resolved, "file does not exist");
            return SCE_ERROR_ERRNO_ENOENT;
        }

        let fd = self.next_fd;
        self.next_fd += 1;

        tracing::info!(fd, path = %resolved, "opening file");
        self.fds.insert(fd, resolved);

        fd
    }

    pub fn read(&self, fd: u32) -> Option<Vec<u8>> {
        let path = self.fds.get(&fd)?;
        let (handler, rel) = self.find_handler(path)?;
        handler.read(rel)
    }

    pub fn write(&mut self, fd: u32, data: &[u8]) -> bool {
        let Some(path) = self.fds.get(&fd).cloned() else {
            return false;
        };
        let Some((handler, rel)) = self.find_handler_mut(&path) else {
            return false;
        };
        handler.write(rel, data)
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

    fn find_handler_mut<'a>(
        &'a mut self,
        path: &'a str,
    ) -> Option<(&'a mut dyn VfsHandler, &'a str)> {
        self.handlers
            .iter_mut()
            .filter_map(|(mount, handler)| {
                let rel = strip_mount(path, mount)?;
                Some((mount.len(), handler.as_mut(), rel))
            })
            .max_by_key(|(len, _, _)| *len)
            .map(|(_, handler, rel)| (handler as &mut dyn VfsHandler, rel))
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
    fn exists(&self, path: &str) -> bool {
        self.root.join(path).exists()
    }

    fn read(&self, path: &str) -> Option<Vec<u8>> {
        std::fs::read(self.root.join(path)).ok()
    }

    fn write(&mut self, path: &str, data: &[u8]) -> bool {
        std::fs::write(self.root.join(path), data).is_ok()
    }
}

trait VfsHandler {
    fn exists(&self, path: &str) -> bool;
    fn read(&self, path: &str) -> Option<Vec<u8>>;
    fn write(&mut self, path: &str, data: &[u8]) -> bool;
}
