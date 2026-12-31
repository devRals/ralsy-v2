use std::path::Path;

use image::{EncodableLayout, GenericImageView, ImageError};
use wgpu::*;

use crate::{
    context::GraphicsContext,
    material::{Material, MaterialData},
    resource_manager::ResourceManager,
};

/// A texture with image data contained. To use this pass this to the
/// [`crate::resource_manager::ResourceManager::create_texture_resource`]
///
/// In creation process these settings are applied by default and can be changed before passing to
/// the resource creation
///
/// - `dimension`: `TextureDimension::D2`
/// - `filters`: `FilterMode::Linear`
/// - `fill_modes`: `AddressMode::ClampToEdge`
pub struct Texture {
    pub(crate) image: image::DynamicImage,
    pub settings: TextureSettings,
}

impl Texture {
    pub fn from_bytes(bytes: impl AsRef<[u8]>) -> Result<Texture, ImageError> {
        let image = image::load_from_memory(bytes.as_ref())?;

        Texture::from_image(image)
    }

    pub fn from_image(image: image::DynamicImage) -> Result<Texture, ImageError> {
        Ok(Texture {
            image,
            settings: TextureSettings::default(),
        })
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Texture, ImageError> {
        let image = image::open(path)?;
        Texture::from_image(image)
    }

    pub fn raw_bytes(&self) -> &[u8] {
        self.image.as_bytes()
    }

    pub fn rgba8_bytes(&self) -> Vec<u8> {
        self.image.to_rgba8().as_bytes().to_vec()
    }

    pub fn dimensions(&self) -> (u32, u32) {
        self.image.dimensions()
    }

    pub fn into_material(
        self,
        cx: &GraphicsContext,
        resource_manager: &ResourceManager,
    ) -> TextureMaterial {
        let device = cx.device();
        let queue = cx.queue();

        let rgba = self.rgba8_bytes();
        let dim = self.dimensions();
        let size = Extent3d {
            width: dim.0,
            height: dim.1,
            depth_or_array_layers: 1,
        };

        let sampler = device.create_sampler(&SamplerDescriptor {
            label: None,
            address_mode_u: self.settings.fill_modes.u,
            address_mode_v: self.settings.fill_modes.v,
            address_mode_w: self.settings.fill_modes.w,
            mag_filter: self.settings.filters.mag,
            min_filter: self.settings.filters.min,
            mipmap_filter: self.settings.filters.mipmap,
            ..Default::default()
        });

        let texture = device.create_texture(&TextureDescriptor {
            label: None,
            size,
            dimension: self.settings.dimension,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            mip_level_count: 1,
            sample_count: 1,
            texture_binding_view_dimension: None,
        });

        let view = texture.create_view(&TextureViewDescriptor::default());

        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            &rgba,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(dim.0 * 4),
                rows_per_image: Some(dim.1),
            },
            size,
        );

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &resource_manager.defaults.texture_resources.layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });

        TextureMaterial {
            view,
            sampler,
            bind_group,
        }
    }
}

pub struct TextureSettings {
    pub filters: TextureFilters,
    pub fill_modes: TextureFillModes,
    pub dimension: wgpu::TextureDimension,
}

pub struct TextureFilters {
    pub mag: wgpu::FilterMode,
    pub min: wgpu::FilterMode,
    pub mipmap: wgpu::MipmapFilterMode,
}

pub struct TextureFillModes {
    pub u: wgpu::AddressMode,
    pub v: wgpu::AddressMode,
    pub w: wgpu::AddressMode,
}

impl TextureSettings {
    pub const fn default() -> TextureSettings {
        TextureSettings {
            dimension: wgpu::TextureDimension::D2,
            filters: TextureFilters {
                mag: wgpu::FilterMode::Linear,
                min: wgpu::FilterMode::Linear,
                mipmap: wgpu::MipmapFilterMode::Linear,
            },
            fill_modes: TextureFillModes {
                u: wgpu::AddressMode::ClampToEdge,
                v: wgpu::AddressMode::ClampToEdge,
                w: wgpu::AddressMode::ClampToEdge,
            },
        }
    }
}

impl Default for TextureSettings {
    fn default() -> Self {
        TextureSettings::default()
    }
}

pub struct TextureMaterial {
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub bind_group: wgpu::BindGroup,
}

impl Material for TextureMaterial {
    fn data(&self) -> crate::material::MaterialData {
        MaterialData::Texture {
            bind_group: self.bind_group.clone(),
        }
    }
}
