use psp_core::ge::render::{ColorFormat, TexturePixelFormat, TextureState, TextureStorageMode};
use psp_core::{Address, Memory, Mmio};

#[derive(PartialEq, Eq, Hash)]
pub(crate) struct TextureKey {
    address: Address,
    width: u32,
    height: u32,
    stride: u32,
    format: TexturePixelFormat,
    mode: TextureStorageMode,
    clut: u64, // hash of clut content
}

impl TextureKey {
    pub(crate) fn from_state(texture: &TextureState) -> Self {
        Self {
            address: texture.address,
            width: texture.width,
            height: texture.height,
            stride: texture.stride,
            format: texture.format,
            mode: texture.mode,
            clut: if let Some(clut) = &texture.clut {
                xxhash_rust::xxh3::xxh3_64(&clut.data)
            } else {
                0
            },
        }
    }
}

pub(crate) fn decode_texture(memory: &Mmio, texture: &TextureState) -> Vec<[u8; 4]> {
    let read = |size| {
        let mut raw = vec![0; size];
        memory.read(texture.address, &mut raw);
        raw
    };

    let width = texture.width as usize;
    let height = texture.height as usize;
    let stride = texture.stride as usize;
    let bits_per_texel = texture.format.bits_per_texel();
    let size = (((height - 1) * stride + width) * bits_per_texel).div_ceil(8);

    let unswizzled = match texture.mode {
        TextureStorageMode::Normal => read(size),
        TextureStorageMode::Fast => {
            let byte_width = stride * bits_per_texel / 8;
            let blocks_per_band = byte_width / 16;
            let buffer = read(height.div_ceil(8) * 8 * byte_width);
            let mut raw = vec![0; buffer.len().max(size)];

            for (index, piece) in buffer.chunks_exact(16).enumerate() {
                let (block, row) = (index / 8, index % 8);
                let y = block / blocks_per_band * 8 + row;
                let x = block % blocks_per_band * 16;
                raw[y * byte_width + x..][..16].copy_from_slice(piece);
            }
            raw
        }
    };

    let indices: Vec<u8> = match texture.format {
        TexturePixelFormat::Index4 => unswizzled
            .into_iter()
            .flat_map(|byte| [byte & 0x0F, byte >> 4])
            .collect(),
        TexturePixelFormat::Index8 => unswizzled,
        format => unimplemented!("unsupported texture pixel format {format:?}"),
    };

    let clut = texture.clut.as_ref().expect("missing CLUT");
    let palette: &[[u8; 4]] = match clut.format {
        ColorFormat::Color8888 => bytemuck::cast_slice(&clut.data),
        format => unimplemented!("unsupported CLUT format {format:?}"),
    };

    (0..height)
        .flat_map(|y| &indices[y * stride..][..width])
        .map(|&index| palette[clut.entry(index)])
        .collect()
}
