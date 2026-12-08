pub mod iso;
pub mod pbp;
pub mod prx;
pub mod sfo;
pub mod pgf;

use std::sync::Arc;

pub use iso::Iso;
pub use pbp::Pbp;
pub use prx::Prx;
pub use sfo::Sfo;
pub use pgf::Pgf;

pub enum Executable<'a> {
    Pbp(Pbp<'a>),
    Prx(Prx),
    Iso(Iso),
}

impl<'a> Executable<'a> {
    pub fn parse(buffer: &'a Arc<Vec<u8>>) -> Executable<'a> {
        if &buffer[0..4] == b"\0PBP" {
            Executable::Pbp(Pbp::new(buffer))
        } else if buffer
            .get(0x8001..0x8006)
            .is_some_and(|identifier| identifier == b"CD001")
        {
            Executable::Iso(Iso::new(buffer.clone()))
        } else {
            Executable::Prx(Prx::parse(buffer).expect("failed to parse executable"))
        }
    }

    pub fn executable(self) -> Prx {
        match self {
            Executable::Pbp(pbp) => pbp.prx(),
            Executable::Prx(prx) => prx,
            Executable::Iso(iso) => iso.prx(),
        }
    }

    pub fn title(&self) -> Option<&str> {
        match self {
            Executable::Pbp(pbp) => pbp.param().string("TITLE"),
            Executable::Iso(iso) => iso.param().string("TITLE"),
            Executable::Prx(prx) => Some(&prx.name),
        }
    }
}
