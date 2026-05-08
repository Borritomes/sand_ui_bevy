use bevy::{
    core_pipeline::{Core2d, FullscreenShader},
    material::descriptor::{
        BindGroupLayoutDescriptor, CachedRenderPipelineId, FragmentState, RenderPipelineDescriptor,
    },
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_resource::{
            BindGroupEntries, BindGroupLayoutEntries, ColorTargetState, ColorWrites, Operations,
            PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, Sampler,
            SamplerBindingType, SamplerDescriptor, ShaderStages, ShaderType, TextureSampleType,
            binding_types::{sampler, texture_2d, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        uniform::{ComponentUniforms, DynamicUniformIndex, UniformComponentPlugin},
        view::ViewTarget,
    },
    ui_render::ui_pass,
};

use crate::TEXTURE_FORMAT;

pub const GAUSSIAN_BLUR_SHADER: &str = "shaders/gaussian_blur.wgsl";

#[derive(Default)]
pub struct GaussianBlurPlugin;

impl Plugin for GaussianBlurPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<GaussianBlurSettings>::default(),
            UniformComponentPlugin::<GaussianBlurSettings>::default(),
        ));

        let render_app = app
            .get_sub_app_mut(RenderApp)
            .expect("failed to get RenderApp");

        render_app.add_systems(RenderStartup, init_gaussian_blur_pipeline);
        render_app.add_systems(Core2d, gaussian_blur_system.after(ui_pass));
        // .in_set(Core2dSystems::PostProcess)
        // .before(threshold::threshold_system),
    }
}

#[derive(Component, Reflect, Clone, ExtractComponent, ShaderType)]
#[reflect(Component)]
pub struct GaussianBlurSettings {
    pub kernel_size: i32,
    pub sampling_distance_factor: f32,
}

impl Default for GaussianBlurSettings {
    fn default() -> Self {
        return GaussianBlurSettings {
            kernel_size: 32,
            sampling_distance_factor: 1.0,
        };
    }
}

#[derive(Resource)]
pub struct GaussianBlurPipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    horizontal_pipeline_id: CachedRenderPipelineId,
    vertical_pipeline_id: CachedRenderPipelineId,
}

pub fn gaussian_blur_system(
    view: ViewQuery<(
        &ViewTarget,
        &GaussianBlurSettings,
        &DynamicUniformIndex<GaussianBlurSettings>,
    )>,
    gaussian_blur_pipeline: Option<Res<GaussianBlurPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<GaussianBlurSettings>>,
    mut ctx: RenderContext,
) {
    let Some(gaussian_blur_pipeline) = gaussian_blur_pipeline else {
        return;
    };

    let (view_target, _gaussian_blur_settings, settings_index) = view.into_inner();

    let (Some(horizontal_pipeline), Some(vertical_pipeline)) = (
        pipeline_cache.get_render_pipeline(gaussian_blur_pipeline.horizontal_pipeline_id),
        pipeline_cache.get_render_pipeline(gaussian_blur_pipeline.vertical_pipeline_id),
    ) else {
        return;
    };

    let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
        return;
    };

    for pipeline in [horizontal_pipeline, vertical_pipeline] {
        let post_process = view_target.post_process_write();

        let bind_group = &ctx.render_device().create_bind_group(
            "gaussian_blur_bind_group",
            &pipeline_cache.get_bind_group_layout(&gaussian_blur_pipeline.layout),
            &BindGroupEntries::sequential((
                post_process.source,
                &gaussian_blur_pipeline.sampler,
                settings_binding.clone(),
            )),
        );

        let mut render_pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("gaussian_blur_pass"),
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
}

fn init_gaussian_blur_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
    pipeline_cache: Res<PipelineCache>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "gaussian_blur_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                // screen texture
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::NonFiltering),
                uniform_buffer::<GaussianBlurSettings>(true),
            ),
        ),
    );

    let sampler = render_device.create_sampler(&SamplerDescriptor::default());

    let shader = asset_server.load(GAUSSIAN_BLUR_SHADER);

    let horizontal_pipeline_id = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("horizontal_gaussian_blur_pipeline".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: shader.clone(),
            entry_point: Some("horizontal_gaussian_blur".into()),
            targets: vec![Some(ColorTargetState {
                format: TEXTURE_FORMAT,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    });

    let vertical_pipeline_id = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("vertical_gaussian_blur_pipeline".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader,
            entry_point: Some("vertical_gaussian_blur".into()),
            targets: vec![Some(ColorTargetState {
                format: TEXTURE_FORMAT,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    });

    commands.insert_resource(GaussianBlurPipeline {
        layout,
        sampler,
        horizontal_pipeline_id,
        vertical_pipeline_id,
    });
}
