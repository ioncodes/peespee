use std::io::Cursor;
use std::ops::Range;
use std::sync::Arc;

use hadris_iso::IsoImage;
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

    fn file_range(&self, path: &str) -> Option<Range<usize>> {
        let entry = self.entry(path)?;
        let extent = entry.extents().next().expect("file has no extent");
        let start = extent.sector.0 * SECTOR_SIZE;
        Some(start..start + extent.length as usize)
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
