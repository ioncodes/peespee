use psp_core::ge::render::{ColorFormat, TexturePixelFormat, TextureState, TextureStorageMode};
use psp_core::{Address, Memory, Mmio};
use rustc_hash::FxHashMap;
use wgpu::util::DeviceExt;

pub(crate) const TEXTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub(crate) struct Textures {
    cache: FxHashMap<TextureKey, wgpu::TextureView>,
    pub(crate) dummy: wgpu::TextureView,
}

impl Textures {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let dummy = device
            .create_texture(&texture_descriptor(
                "dummy",
                1,
                1,
                wgpu::TextureUsages::TEXTURE_BINDING,
            ))
            .create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            cache: FxHashMap::default(),
            dummy,
        }
    }

    pub(crate) fn view(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        memory: &Mmio,
        texture: &TextureState,
    ) -> wgpu::TextureView {
        self.cache
            .entry(TextureKey::from_state(texture, memory))
            .or_insert_with(|| {
                let pixels = decode_texture(memory, texture);
                device
                    .create_texture_with_data(
                        queue,
                        &texture_descriptor(
                            "texture",
                            texture.width,
                            texture.height,
                            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                        ),
                        wgpu::util::TextureDataOrder::LayerMajor,
                        bytemuck::cast_slice(&pixels),
                    )
                    .create_view(&wgpu::TextureViewDescriptor::default())
            })
            .clone()
    }
}

pub(crate) fn texture_descriptor(
    label: &str,
    width: u32,
    height: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::TextureDescriptor<'_> {
    wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TEXTURE_FORMAT,
        usage,
        view_formats: &[],
    }
}

#[derive(PartialEq, Eq, Hash)]
struct TextureKey {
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
    fn from_state(texture: &TextureState, memory: &Mmio) -> Self {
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

fn decode_texture(memory: &Mmio, texture: &TextureState) -> Vec<[u8; 4]> {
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

    let mut texels: Vec<[u8; 4]> = match texture.format {
        TexturePixelFormat::Color8888 => bytemuck::cast_slice(&unswizzled).to_vec(),
        TexturePixelFormat::Color5551 => decode_color5551(&unswizzled),
        TexturePixelFormat::Color5650 => decode_color5650(&unswizzled),
        TexturePixelFormat::Color4444 => decode_color4444(&unswizzled),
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
                ColorFormat::Color4444 => &decode_color4444(&clut.data),
            };

            indices
                .into_iter()
                .map(|index| palette[clut.entry(index)])
                .collect()
        }
        format => unimplemented!("unsupported texture pixel format {format:?}"),
    };

    // a row can be wider than the buffer width, so texels past it are padded
    texels.resize(texels.len().max((height - 1) * stride + width), [0; 4]);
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

fn decode_color4444(linear: &[u8]) -> Vec<[u8; 4]> {
    linear
        .chunks_exact(2)
        .map(|color| {
            let color = u16::from_le_bytes([color[0], color[1]]);
            [
                (((color >> 0) & 0x0F) as u8) << 4,
                (((color >> 4) & 0x0F) as u8) << 4,
                (((color >> 8) & 0x0F) as u8) << 4,
                (((color >> 12) & 0x0F) as u8) << 4,
            ]
        })
        .collect()
}