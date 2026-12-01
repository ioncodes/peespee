use std::io::Cursor;
use std::ops::Range;
use std::sync::Arc;

use hadris_iso::IsoImage;
use hadris_iso::directory::DirectoryRef;
use hadris_iso::read::DirEntry;

use crate::format::{Prx, Sfo};

const SECTOR_SIZE: usize = 2048;

pub struct Iso {
    buffer: Arc<Vec<u8>>,
    image: IsoImage<Cursor<IsoSlice>>,
}

impl Iso {
    pub fn new(buffer: Arc<Vec<u8>>) -> Self {
        let whole = IsoSlice {
            range: 0..buffer.len(),
            buffer: buffer.clone(),
        };

        Self {
            buffer,
            image: IsoImage::open(Cursor::new(whole)).expect("failed to open ISO image"),
        }
    }

    pub fn param(&self) -> Sfo<'_> {
        let range = self
            .file_range("PSP_GAME/PARAM.SFO")
            .expect("PARAM.SFO doesn't exist");
        Sfo::new(&self.buffer[range])
    }

    pub fn prx(&self) -> Prx {
        let range = self
            .file_range("PSP_GAME/SYSDIR/BOOT.BIN")
            .expect("decrypted BOOT.BIN doesnt exist and we dont have kirk shit yet!!");
        Prx::parse(&self.buffer[range]).expect("hello prx???")
    }

    pub fn open(&self, path: &str) -> Option<IsoSlice> {
        Some(IsoSlice {
            buffer: self.buffer.clone(),
            range: self.file_range(path)?,
        })
    }

    pub fn is_directory(&self, path: &str) -> bool {
        path.is_empty() || self.entry(path).is_some_and(|entry| entry.is_directory())
    }

    pub fn files(&self) -> IsoFiles<'_> {
        IsoFiles {
            iso: self,
            directories: vec![(
                String::new(),
                self.read_directory(self.image.root_dir().dir_ref()),
            )],
        }
    }

    pub fn sector(&self, path: &str) -> Option<u32> {
        let entry = self.entry(path)?;
        Some(entry.extents().next().expect("file has no extent").sector.0 as u32)
    }

    pub fn file_range(&self, path: &str) -> Option<Range<usize>> {
        Some(Self::entry_range(&self.entry(path)?))
    }

    pub fn sectors(&self, lba: u32, size: usize) -> IsoSlice {
        IsoSlice {
            buffer: self.buffer.clone(),
            range: lba as usize * SECTOR_SIZE..lba as usize * SECTOR_SIZE + size,
        }
    }

    fn entry_range(entry: &DirEntry) -> Range<usize> {
        let extent = entry.extents().next().expect("file has no extent");
        let start = extent.sector.0 * SECTOR_SIZE;
        start..start + extent.length as usize
    }

    fn read_directory(&self, directory: DirectoryRef) -> std::vec::IntoIter<DirEntry> {
        self.image
            .open_dir(directory)
            .read_entries()
            .unwrap_or_else(|error| panic!("failed to read ISO directory: {error}"))
            .into_iter()
    }

    fn entry(&self, path: &str) -> Option<DirEntry> {
        self.image
            .find_path(path)
            .unwrap_or_else(|error| panic!("failed to look up {path}: {error}"))
    }
}

pub struct IsoSlice {
    buffer: Arc<Vec<u8>>,
    range: Range<usize>,
}

impl AsRef<[u8]> for IsoSlice {
    fn as_ref(&self) -> &[u8] {
        &self.buffer[self.range.clone()]
    }
}

pub struct IsoFile {
    pub path: String,
    pub data: IsoSlice,
}

pub struct IsoFiles<'a> {
    iso: &'a Iso,
    directories: Vec<(String, std::vec::IntoIter<DirEntry>)>,
}

impl Iterator for IsoFiles<'_> {
    type Item = IsoFile;

    fn next(&mut self) -> Option<IsoFile> {
        loop {
            let (directory, entries) = self.directories.last_mut()?;
            let Some(entry) = entries.next() else {
                self.directories.pop();
                continue;
            };

            if entry.is_special() {
                continue;
            }

            let name = entry.display_name();
            let name = name.split_once(';').map_or(&*name, |(base, _)| base);
            let path = match directory.is_empty() {
                true => name.to_owned(),
                false => format!("{directory}/{name}"),
            };

            if entry.is_directory() {
                let directory = entry
                    .as_dir_ref(&self.iso.image)
                    .unwrap_or_else(|error| panic!("failed to open {path}: {error}"));
                self.directories
                    .push((path, self.iso.read_directory(directory)));
            } else {
                return Some(IsoFile {
                    path,
                    data: IsoSlice {
                        buffer: self.iso.buffer.clone(),
                        range: Iso::entry_range(&entry),
                    },
                });
            }
        }
    }
}
