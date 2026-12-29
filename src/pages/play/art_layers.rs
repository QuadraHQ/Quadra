use super::readable::{CORNER_REACH, gamma_of_shade};
use iced::advanced::image::{Handle, Id};
use iced::wgpu;
use iced::widget::shader::{self, Viewport};
use iced::{Color, Rectangle};
use std::collections::HashMap;

const SHADER: &str = include_str!("art_layers.wgsl");
const LAYER_FLOATS: usize = 12;

#[derive(Debug, Clone)]
pub struct Layer {
    pub picture: Handle,
    pub part: Rectangle,
    pub opacity: f32,
}

impl Layer {
    fn uniforms(&self) -> [f32; LAYER_FLOATS] {
        let Rectangle {
            x,
            y,
            width,
            height,
        } = self.part;
        let mut uniforms = [0.0; LAYER_FLOATS];
        uniforms[..5].copy_from_slice(&[x, y, width, height, self.opacity]);
        uniforms
    }
}

fn corner_uniforms(color: Color, is_srgb: bool) -> [f32; LAYER_FLOATS] {
    let [red, green, blue, _] = if is_srgb {
        color.into_linear()
    } else {
        [color.r, color.g, color.b, color.a]
    };
    let (across, up) = CORNER_REACH;
    let blending = if is_srgb { gamma_of_shade(color) } else { 1.0 };
    [
        0.0, 0.0, 1.0, 1.0, color.a, 1.0, across, up, red, green, blue, blending,
    ]
}

#[derive(Debug)]
pub struct ArtLayers {
    pub pictures: Vec<Layer>,
    pub corner: Option<Color>,
}

impl ArtLayers {
    fn count(&self) -> usize {
        self.pictures.len() + usize::from(self.corner.is_some())
    }
}

impl shader::Primitive for ArtLayers {
    type Pipeline = ArtPipeline;

    fn prepare(
        &self,
        pipeline: &mut ArtPipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _bounds: &Rectangle,
        _viewport: &Viewport,
    ) {
        let is_shown = |id: &Id| self.pictures.iter().any(|layer| layer.picture.id() == *id);
        pipeline.pictures.retain(|id, _| is_shown(id));
        for (position, layer) in self.pictures.iter().enumerate() {
            pipeline.upload(device, queue, &layer.picture);
            if let Some(slot) = pipeline.fitted_slot(device, position, layer.picture.id()) {
                let uniforms = layer.uniforms();
                queue.write_buffer(&slot.uniforms, 0, bytemuck::cast_slice(&uniforms));
            }
        }
        let any_picture = self.pictures.last().map(|layer| layer.picture.id());
        if let (Some(color), Some(any_picture)) = (self.corner, any_picture) {
            let uniforms = corner_uniforms(color, pipeline.is_srgb);
            if let Some(slot) = pipeline.fitted_slot(device, self.pictures.len(), any_picture) {
                queue.write_buffer(&slot.uniforms, 0, bytemuck::cast_slice(&uniforms));
            }
        }
    }

    fn draw(&self, pipeline: &ArtPipeline, render_pass: &mut wgpu::RenderPass<'_>) -> bool {
        render_pass.set_pipeline(&pipeline.paint);
        for position in 0..self.count() {
            if let Some(slot) = pipeline.slots.get(&position) {
                render_pass.set_bind_group(0, &slot.group, &[]);
                render_pass.draw(0..3, 0..1);
            }
        }
        true
    }
}

struct Slot {
    picture: Id,
    uniforms: wgpu::Buffer,
    group: wgpu::BindGroup,
}

pub struct ArtPipeline {
    is_srgb: bool,
    paint: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    pictures: HashMap<Id, wgpu::TextureView>,
    slots: HashMap<usize, Slot>,
}

impl ArtPipeline {
    fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, handle: &Handle) {
        let Handle::Rgba {
            id,
            width,
            height,
            pixels,
        } = handle
        else {
            return;
        };
        if self.pictures.contains_key(id) {
            return;
        }
        let texture = texture(device, *width, *height, self.is_srgb);
        queue.write_texture(
            texture.as_image_copy(),
            pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            texture.size(),
        );
        self.pictures.insert(
            *id,
            texture.create_view(&wgpu::TextureViewDescriptor::default()),
        );
    }

    fn fitted_slot(&mut self, device: &wgpu::Device, at: usize, picture: Id) -> Option<&Slot> {
        let is_fitted = self
            .slots
            .get(&at)
            .is_some_and(|slot| slot.picture == picture);
        if is_fitted {
            return self.slots.get(&at);
        }
        let shown = self.pictures.get(&picture)?;
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("art layer"),
            size: std::mem::size_of::<[f32; LAYER_FLOATS]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("art layer"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(shown),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        self.slots.insert(
            at,
            Slot {
                picture,
                uniforms,
                group,
            },
        );
        self.slots.get(&at)
    }
}

fn texture(device: &wgpu::Device, width: u32, height: u32, is_srgb: bool) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("art"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: if is_srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        },
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

impl shader::Pipeline for ArtPipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("art layer"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("art"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("art"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let paint = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("art"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("whole_area"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("paint"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("art"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        let is_srgb = format.is_srgb();
        Self {
            is_srgb,
            paint,
            layout,
            sampler,
            pictures: HashMap::new(),
            slots: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shader_is_valid_wgsl() {
        let module = naga::front::wgsl::parse_str(SHADER).unwrap();
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::default(),
        )
        .validate(&module)
        .unwrap();
    }
}
