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
    clut: u64,    // hash of clut content
    texture: u64, // hash of texture content
}

impl TextureKey {
    pub(crate) fn from_state(texture: &TextureState, memory: &Mmio) -> Self {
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
            texture: {
                let mut raw = vec![0; texture.size()];
                memory.read(texture.address, &mut raw);
                xxhash_rust::xxh3::xxh3_64(&raw)
            },
        }
    }
}

pub(crate) fn decode_texture(memory: &Mmio, texture: &TextureState) -> Vec<[u8; 4]> {
    let mut buffer = vec![0; texture.size()];
    memory.read(texture.address, &mut buffer);

    let width = texture.width as usize;
    let height = texture.height as usize;
    let stride = texture.stride as usize;

    let unswizzled = match texture.mode {
        TextureStorageMode::Normal => buffer,
        TextureStorageMode::Fast => {
            let byte_width = stride * texture.format.bits_per_texel() / 8;
            let blocks_per_band = byte_width / 16;
            let mut raw = vec![0; buffer.len()];

            for (index, piece) in buffer.chunks_exact(16).enumerate() {
                let (block, row) = (index / 8, index % 8);
                let y = block / blocks_per_band * 8 + row;
                let x = block % blocks_per_band * 16;
                raw[y * byte_width + x..][..16].copy_from_slice(piece);
            }
            raw
        }
    };

    let texels: Vec<[u8; 4]> = match texture.format {
        TexturePixelFormat::Color8888 => bytemuck::cast_slice(&unswizzled).to_vec(),
        TexturePixelFormat::Color5551 => decode_color5551(&unswizzled),
        TexturePixelFormat::Color5650 => decode_color5650(&unswizzled),
        TexturePixelFormat::Index4 | TexturePixelFormat::Index8 => {
            let indices = match texture.format {
                TexturePixelFormat::Index4 => unswizzled
                    .into_iter()
                    .flat_map(|byte| [byte & 0x0F, byte >> 4])
                    .collect(),
                _ => unswizzled,
            };

            let clut = texture.clut.as_ref().expect("missing CLUT");
            let palette: &[[u8; 4]] = match clut.format {
                ColorFormat::Color8888 => bytemuck::cast_slice(&clut.data),
                ColorFormat::Color5551 => &decode_color5551(&clut.data),
                ColorFormat::Color5650 => &decode_color5650(&clut.data),
                format => unimplemented!("unsupported CLUT format {format:?}"),
            };

            indices
                .into_iter()
                .map(|index| palette[clut.entry(index)])
                .collect()
        }
        format => unimplemented!("unsupported texture pixel format {format:?}"),
    };

    (0..height)
        .flat_map(|y| &texels[y * stride..][..width])
        .copied()
        .collect()
}

fn decode_color5551(linear: &[u8]) -> Vec<[u8; 4]> {
    linear
        .chunks_exact(2)
        .map(|color| {
            let color = u16::from_le_bytes([color[0], color[1]]);
            [
                (((color >> 0) & 0x1F) as u8) << 3,
                (((color >> 5) & 0x1F) as u8) << 3,
                (((color >> 10) & 0x1F) as u8) << 3,
                (((color >> 15) & 0x01) as u8) * 255,
            ]
        })
        .collect()
}

fn decode_color5650(linear: &[u8]) -> Vec<[u8; 4]> {
    linear
        .chunks_exact(2)
        .map(|color| {
            let color = u16::from_le_bytes([color[0], color[1]]);
            [
                (((color >> 0) & 0x1F) as u8) << 3,
                (((color >> 5) & 0x3F) as u8) << 2,
                (((color >> 11) & 0x1F) as u8) << 3,
                255,
            ]
        })
        .collect()
}
