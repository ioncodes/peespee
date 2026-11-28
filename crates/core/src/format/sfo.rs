use std::ffi::CStr;
use std::mem::size_of;

const FORMAT_STRING: u16 = 0x0204;

pub struct Sfo<'a> {
    buffer: &'a [u8],
}

impl<'a> Sfo<'a> {
    pub fn new(buffer: &'a [u8]) -> Self {
        assert_eq!(&buffer[0..4], b"\0PSF", "invalid SFO magic");
        Self { buffer }
    }

    pub fn string(&self, key: &str) -> Option<&'a str> {
        let header: RawHeader =
            bytemuck::pod_read_unaligned(&self.buffer[..size_of::<RawHeader>()]);

        for index in 0..header.entries as usize {
            let start = size_of::<RawHeader>() + index * size_of::<RawEntry>();
            let entry: RawEntry =
                bytemuck::pod_read_unaligned(&self.buffer[start..start + size_of::<RawEntry>()]);

            let name = CStr::from_bytes_until_nul(
                &self.buffer[(header.key_table + entry.key_offset as u32) as usize..],
            )
            .expect("unterminated SFO key");
            if name.to_bytes() != key.as_bytes() {
                continue;
            }

            assert_eq!(
                entry.format, FORMAT_STRING,
                "SFO entry {key} is not a string"
            );
            let data_start = (header.data_table + entry.data_offset) as usize;
            let data = &self.buffer[data_start..data_start + entry.length as usize];
            let data = data.split(|&byte| byte == 0).next().unwrap();
            return Some(std::str::from_utf8(data).expect("SFO string is not UTF-8"));
        }

        None
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct RawHeader {
    magic: u32,
    version: u32,
    key_table: u32,
    data_table: u32,
    entries: u32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct RawEntry {
    key_offset: u16,
    format: u16,
    length: u32,
    max_length: u32,
    data_offset: u32,
}
