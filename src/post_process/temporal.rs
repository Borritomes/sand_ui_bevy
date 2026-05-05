use bevy::{
    core_pipeline::{Core2d, FullscreenShader, upscaling::upscaling},
    material::descriptor::{
        BindGroupLayoutDescriptor, CachedRenderPipelineId, FragmentState, RenderPipelineDescriptor,
    },
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_asset::RenderAssets,
        render_resource::{
            BindGroupEntries, BindGroupLayoutEntries, BindingResource, ColorTargetState,
            ColorWrites, Extent3d, Operations, Origin3d, PipelineCache, RenderPassColorAttachment,
            RenderPassDescriptor, Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages,
            ShaderType, TexelCopyTextureInfo, TextureAspect, TextureSampleType,
            binding_types::{sampler, texture_2d, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::GpuImage,
        uniform::{ComponentUniforms, DynamicUniformIndex, UniformComponentPlugin},
        view::ViewTarget,
    },
    window::WindowResized,
};

use crate::{TEXTURE_FORMAT, post_process::threshold::threshold_system};

pub const TEMPORAL_SHADER: &str = "shaders/temporal.wgsl";

#[derive(Default)]
pub struct TemporalPlugin;

impl Plugin for TemporalPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<TemporalSettings>::default(),
            ExtractComponentPlugin::<TemporalImage>::default(),
            UniformComponentPlugin::<TemporalSettings>::default(),
        ));
        app.add_systems(Update, update_temporal_image_size);

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app.add_systems(RenderStartup, init_temporal_pipeline);
        render_app.add_systems(
            Core2d,
            temporal_system.after(threshold_system).before(upscaling),
        );
    }
}

/// fade speed is how much is subtracted from the brightness every frame
/// heat speed is how fast the temperature increases every frame
/// cold speed is how fast the temperature decreases every frame
#[derive(Component, Reflect, Clone, ExtractComponent, ShaderType)]
#[reflect(Component)]
pub struct TemporalSettings {
    fade_speed: u32,
    heat_speed: u32,
    cool_speed: u32,
}

impl Default for TemporalSettings {
    fn default() -> Self {
        return TemporalSettings {
            fade_speed: 1,
            heat_speed: 1,
            cool_speed: 1,
        };
    }
}

#[derive(Component, Reflect, Clone, ExtractComponent)]
#[reflect(Component)]
pub struct TemporalImage {
    pub image: Handle<Image>,
}

#[derive(Resource)]
pub struct TemporalPipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    pipeline_id: CachedRenderPipelineId,
}

pub fn temporal_system(
    view: ViewQuery<(
        &ViewTarget,
        &TemporalSettings,
        &TemporalImage,
        &DynamicUniformIndex<TemporalSettings>,
    )>,
    render_images: Res<RenderAssets<GpuImage>>,
    temporal_pipeline: Option<Res<TemporalPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<TemporalSettings>>,
    mut ctx: RenderContext,
) {
    let Some(temporal_pipeline) = temporal_pipeline else {
        return;
    };

    let (view_target, _temporal_settings, temporal_image, settings_index) = view.into_inner();
    let Some(gpu_temporal_image) = render_images.get(&temporal_image.image) else {
        return;
    };

    let Some(pipeline) = pipeline_cache.get_render_pipeline(temporal_pipeline.pipeline_id) else {
        return;
    };

    let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
        return;
    };

    let post_process = view_target.post_process_write();

    let bind_group = &ctx.render_device().create_bind_group(
        "temporal_bind_group",
        &pipeline_cache.get_bind_group_layout(&temporal_pipeline.layout),
        &BindGroupEntries::sequential((
            post_process.source,
            BindingResource::TextureView(&gpu_temporal_image.texture_view),
            &temporal_pipeline.sampler,
            settings_binding.clone(),
        )),
    );

    {
        let mut render_pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("temporal_pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: post_process.destination,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations::default(),
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

        render_pass.set_pipeline(pipeline);

        render_pass.set_bind_group(0, bind_group, &[settings_index.index()]);
        render_pass.draw(0..3, 0..1);
    }

    // dbg!(post_process.destination_texture.size(), gpu_temporal_image.texture.size());
    ctx.command_encoder().copy_texture_to_texture(
        TexelCopyTextureInfo {
            texture: post_process.destination_texture,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
        },
        TexelCopyTextureInfo {
            texture: &gpu_temporal_image.texture,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
        },
        post_process.destination.texture().size(),
    );
}

fn init_temporal_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
    pipeline_cache: Res<PipelineCache>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "temporal_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                // screen texture
                texture_2d(TextureSampleType::Float { filterable: true }),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::NonFiltering),
                uniform_buffer::<TemporalSettings>(true),
            ),
        ),
    );

    let sampler = render_device.create_sampler(&SamplerDescriptor::default());

    let shader = asset_server.load(TEMPORAL_SHADER);

    let pipeline_id = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("temporal_pipeline".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: shader.clone(),
            targets: vec![Some(ColorTargetState {
                format: TEXTURE_FORMAT,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    });

    commands.insert_resource(TemporalPipeline {
        layout,
        sampler,
        pipeline_id,
    });
}

fn update_temporal_image_size(
    mut window_resize: MessageReader<WindowResized>,
    query: Query<&TemporalImage>,
    mut images: ResMut<Assets<Image>>,
) {
    for event in window_resize.read() {
        for temporal_image in &query {
            if let Some(mut image) = images.get_mut(temporal_image.image.id()) {
                image.resize(Extent3d {
                    width: event.width as u32,
                    height: event.height as u32,
                    ..default()
                })
            }
        }
    }
}
