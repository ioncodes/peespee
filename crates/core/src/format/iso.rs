use std::io::Cursor;

use hadris_iso::IsoImage;

use crate::format::{Prx, Sfo};

const SECTOR_SIZE: usize = 2048;

pub struct Iso<'a> {
    buffer: &'a [u8],
    image: IsoImage<Cursor<&'a [u8]>>,
}

impl<'a> Iso<'a> {
    pub fn new(buffer: &'a [u8]) -> Self {
        Self {
            buffer,
            image: IsoImage::open(Cursor::new(buffer)).expect("failed to open ISO image"),
        }
    }

    pub fn param(&self) -> Sfo<'a> {
        Sfo::new(
            self.file("PSP_GAME/PARAM.SFO")
                .expect("PARAM.SFO doesn't exist"),
        )
    }

    pub fn prx(&self) -> Prx {
        let boot = self
            .file("PSP_GAME/SYSDIR/BOOT.BIN")
            .expect("decrypted BOOT.BIN doesnt exist and we dont have kirk shit yet!!");
        Prx::parse(boot).expect("hello prx???")
    }

    fn file(&self, path: &str) -> Option<&'a [u8]> {
        let entry = self
            .image
            .find_path(path)
            .unwrap_or_else(|error| panic!("failed to look up {path}: {error}"))?;

        let extent = entry.extents().next().expect("file has no extent");
        let start = extent.sector.0 * SECTOR_SIZE;
        Some(&self.buffer[start..start + extent.length as usize])
    }
}
