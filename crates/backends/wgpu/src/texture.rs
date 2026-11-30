use psp_core::ge::render::{ColorFormat, TexturePixelFormat, TextureState, TextureStorageMode};
use psp_core::{Address, Memory, Mmio};

#[derive(PartialEq, Eq, Hash)]
pub(crate) struct TextureKey {
    address: Address,
    width: u32,
    height: u32,
    stride: u32,
    format: TexturePixelFormat,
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
            clut: if let Some(clut) = &texture.clut {
                xxhash_rust::xxh3::xxh3_64(&clut.data)
            } else {
                0
            },
        }
    }
}

pub(crate) fn decode_texture(memory: &Mmio, texture: &TextureState) -> Vec<[u8; 4]> {
    if texture.mode != TextureStorageMode::Normal {
        unimplemented!("unsupported texture storage mode {:?}", texture.mode);
    }

    let read = |size| {
        let mut raw = vec![0; size];
        memory.read(texture.address, &mut raw);
        raw
    };

    let stride = texture.stride as usize;
    let texels = stride * texture.height as usize;
    let indices: Vec<u8> = match texture.format {
        TexturePixelFormat::Index4 => read(texels / 2)
            .into_iter()
            .flat_map(|byte| [byte & 0x0F, byte >> 4])
            .collect(),
        TexturePixelFormat::Index8 => read(texels),
        format => unimplemented!("unsupported texture pixel format {format:?}"),
    };

    let clut = texture.clut.as_ref().expect("missing CLUT");
    let palette: &[[u8; 4]] = match clut.format {
        ColorFormat::Color8888 => bytemuck::cast_slice(&clut.data),
        format => unimplemented!("unsupported CLUT format {format:?}"),
    };

    indices
        .chunks_exact(stride)
        .flat_map(|row| &row[..texture.width as usize])
        .map(|&index| palette[clut.entry(index)])
        .collect()
}
