use psp_core::display::{DISPLAY_HEIGHT, DISPLAY_WIDTH};
use psp_core::ge::render::DisplayFramebuffer;
use psp_core::{Address, Memory, Mmio};
use rustc_hash::FxHashMap;

use crate::depth::DEPTH_FORMAT;
use crate::texture::texture_descriptor;

pub(crate) struct Framebuffers {
    targets: FxHashMap<Address, wgpu::TextureView>,
    depths: FxHashMap<Address, wgpu::TextureView>,
    displayed: Address,

    display_texture: wgpu::Texture,
    display_view: wgpu::TextureView,
    upload: Upload,
}

impl Framebuffers {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let display_texture = device.create_texture(&texture_descriptor(
            "display",
            DISPLAY_WIDTH,
            DISPLAY_HEIGHT,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        ));
        let display_view = display_texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            targets: FxHashMap::default(),
            depths: FxHashMap::default(),
            displayed: Address::NULL,
            display_texture,
            display_view,
            upload: Upload {
                bytes: vec![0; (DISPLAY_WIDTH * DISPLAY_HEIGHT * 4) as usize],
            },
        }
    }

    pub(crate) fn frame(&self) -> &wgpu::TextureView {
        self.targets
            .get(&self.displayed)
            .unwrap_or(&self.display_view)
    }

    pub(crate) fn get(&self, address: Address) -> Option<&wgpu::TextureView> {
        self.targets.get(&address)
    }

    pub(crate) fn target(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        memory: &Mmio,
        address: Address,
        stride: u32,
    ) -> &wgpu::TextureView {
        self.targets.entry(address).or_insert_with(|| {
            let texture = device.create_texture(&texture_descriptor(
                "framebuffer",
                DISPLAY_WIDTH,
                DISPLAY_HEIGHT,
                wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_DST,
            ));
            self.upload.write(queue, memory, &texture, address, stride);
            texture.create_view(&wgpu::TextureViewDescriptor::default())
        })
    }

    pub(crate) fn depth(&mut self, device: &wgpu::Device, address: Address) -> &wgpu::TextureView {
        self.depths.entry(address).or_insert_with(|| {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                format: DEPTH_FORMAT,
                ..texture_descriptor(
                    "depth",
                    DISPLAY_WIDTH,
                    DISPLAY_HEIGHT,
                    wgpu::TextureUsages::RENDER_ATTACHMENT,
                )
            });
            texture.create_view(&wgpu::TextureViewDescriptor::default())
        })
    }

    pub(crate) fn display(
        &mut self,
        queue: &wgpu::Queue,
        memory: &Mmio,
        framebuffer: &DisplayFramebuffer,
    ) {
        self.displayed = framebuffer.address;
        if self.targets.contains_key(&framebuffer.address) {
            return;
        }

        self.upload.write(
            queue,
            memory,
            &self.display_texture,
            framebuffer.address,
            framebuffer.stride,
        );
    }
}

struct Upload {
    bytes: Vec<u8>,
}

impl Upload {
    fn write(
        &mut self,
        queue: &wgpu::Queue,
        memory: &Mmio,
        texture: &wgpu::Texture,
        address: Address,
        stride: u32,
    ) {
        let bytes_per_row = DISPLAY_WIDTH * 4;
        if address == Address::NULL {
            self.bytes.fill(0);
        } else {
            for (y, row) in self
                .bytes
                .chunks_exact_mut(bytes_per_row as usize)
                .enumerate()
            {
                memory.read(address.wrapping_add(y * (stride * 4) as usize), row);
            }
        }

        queue.write_texture(
            texture.as_image_copy(),
            &self.bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(DISPLAY_HEIGHT),
            },
            texture.size(),
        );
    }
}
