// Mixes the render with the previous frame
// runs after gaussian_blur and before threshold

use bevy::{
    core_pipeline::{Core2d, FullscreenShader},
    material::descriptor::{
        BindGroupLayoutDescriptor, CachedRenderPipelineId, FragmentState, RenderPipelineDescriptor,
    },
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_resource::{
            BindGroupEntries, BindGroupLayoutEntries, ColorTargetState, ColorWrites, Operations,
            Origin3d, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, Sampler,
            SamplerBindingType, SamplerDescriptor, ShaderStages, ShaderType, TexelCopyTextureInfo,
            TextureAspect, TextureDescriptor, TextureDimension, TextureSampleType, TextureUsages,
            binding_types::{sampler, texture_2d, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, TextureCache},
        uniform::{ComponentUniforms, DynamicUniformIndex, UniformComponentPlugin},
        view::ViewTarget,
    },
};

use crate::{
    TEXTURE_FORMAT,
    post_process::{gaussian_blur, temporal::prepare_cached_texture},
};

pub const MIX_SHADER: &str = "shaders/mix.wgsl";

#[derive(Default)]
pub struct MixPlugin;

impl Plugin for MixPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<MixSettings>::default(),
            UniformComponentPlugin::<MixSettings>::default(),
            ExtractComponentPlugin::<MixTexture>::default(),
        ));

        let render_app = app
            .get_sub_app_mut(RenderApp)
            .expect("failed to get RenderApp");

        render_app.add_systems(RenderStartup, init_mix_pipeline);
        render_app.add_systems(Render, prepare_cached_texture::<MixTexture, MixSettings>);
        render_app.add_systems(
            Core2d,
            mix_system.after(gaussian_blur::gaussian_blur_system),
        );
    }
}

#[derive(Component, Reflect, Clone, ExtractComponent, ShaderType)]
#[reflect(Component)]
pub struct MixSettings {
    pub alpha: f32,
}

impl Default for MixSettings {
    fn default() -> Self {
        Self { alpha: 0.9 }
    }
}

#[derive(Component, Clone, ExtractComponent)]
pub struct MixTexture {
    pub cached: CachedTexture,
}

impl From<CachedTexture> for MixTexture {
    fn from(value: CachedTexture) -> Self {
        MixTexture { cached: value }
    }
}

#[derive(Resource)]
pub struct MixPipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    pipeline_id: CachedRenderPipelineId,
}

pub fn mix_system(
    view: ViewQuery<(
        &ViewTarget,
        &MixSettings,
        &mut MixTexture,
        &DynamicUniformIndex<MixSettings>,
    )>,
    mix_pipeline: Option<Res<MixPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<MixSettings>>,
    render_device: Res<RenderDevice>,
    mut texture_cache: ResMut<TextureCache>,
    mut ctx: RenderContext,
) {
    let Some(mix_pipeline) = mix_pipeline else {
        warn!("MixPipeline Resource is None");
        return;
    };

    let (view_target, _mix_settings, mut mix_texture, settings_index) = view.into_inner();

    let Some(pipeline) = pipeline_cache.get_render_pipeline(mix_pipeline.pipeline_id) else {
        return;
    };

    let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
        return;
    };

    let post_process = view_target.post_process_write();

    {
        let bind_group = &ctx.render_device().create_bind_group(
            "mix_bind_group",
            &pipeline_cache.get_bind_group_layout(&mix_pipeline.layout),
            &BindGroupEntries::sequential((
                post_process.source,
                &mix_texture.cached.default_view,
                &mix_pipeline.sampler,
                settings_binding.clone(),
            )),
        );

        let mut render_pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("mix_pass"),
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

    let texture_descriptor = TextureDescriptor {
        label: Some("cached_texture"),
        size: post_process.destination_texture.size(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TEXTURE_FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT
            | TextureUsages::TEXTURE_BINDING
            | TextureUsages::COPY_DST,
        view_formats: &[],
    };

    let new_cached_texture = texture_cache.get(&render_device, texture_descriptor);
    mix_texture.cached = new_cached_texture;

    ctx.command_encoder().copy_texture_to_texture(
        TexelCopyTextureInfo {
            texture: post_process.destination_texture,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
        },
        TexelCopyTextureInfo {
            texture: &mix_texture.cached.texture,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
        },
        post_process.destination.texture().size(),
    );
}

fn init_mix_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
    pipeline_cache: Res<PipelineCache>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "mix_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                // screen texture
                texture_2d(TextureSampleType::Float { filterable: true }),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::NonFiltering),
                uniform_buffer::<MixSettings>(true),
            ),
        ),
    );

    let sampler = render_device.create_sampler(&SamplerDescriptor::default());

    let shader = asset_server.load(MIX_SHADER);

    let pipeline_id = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("mix_pipeline".into()),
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

    commands.insert_resource(MixPipeline {
        layout,
        sampler,
        pipeline_id,
    });
}
