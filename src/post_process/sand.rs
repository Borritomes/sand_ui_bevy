use bevy::core_pipeline::upscaling::upscaling;
use bevy::core_pipeline::{Core2d, FullscreenShader};
use bevy::material::descriptor::{
    BindGroupLayoutDescriptor, CachedRenderPipelineId, FragmentState, RenderPipelineDescriptor,
};
use bevy::prelude::*;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_resource::binding_types::{sampler, texture_2d, uniform_buffer};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutEntries, ColorTargetState, ColorWrites, Operations,
    PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, Sampler, SamplerBindingType,
    SamplerDescriptor, ShaderStages, ShaderType, TextureSampleType,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::uniform::{ComponentUniforms, DynamicUniformIndex, UniformComponentPlugin};
use bevy::render::view::ViewTarget;
use bevy::render::{RenderApp, RenderStartup};

use crate::TEXTURE_FORMAT;
use crate::post_process::temporal::temporal_system;

pub const SAND_SHADER: &str = "shaders/sand.wgsl";

pub struct SandPlugin;

impl Plugin for SandPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<SandSettings>::default(),
            UniformComponentPlugin::<SandSettings>::default(),
        ));

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            warn!("failed to get RenderApp");
            return;
        };

        render_app.add_systems(RenderStartup, init_sand_pipeline);
        render_app.add_systems(Core2d, sand_system.after(temporal_system).before(upscaling));
    }
}

#[derive(Component, Reflect, Clone, ExtractComponent, ShaderType)]
#[reflect(Component)]
pub struct SandSettings {
    pub fill_color: LinearRgba,
    pub non_fill_color: LinearRgba,
    pub noisiness: f32,
    pub distortion: f32,
}

impl Default for SandSettings {
    fn default() -> Self {
        return SandSettings {
            // fill_color: LinearRgba { red: 0.84, green: 0.1776, blue: 192.71, alpha: 1.0},
            // non_fill_color: LinearRgba { red: 0.2735, green: 0.0197, blue: 70.94, alpha: 1.0},
            // fill_color: Vec4::new(-0.12772, 0.84747, 0.81928, 1.0),
            // non_fill_color: Vec4::new(0.02682, 0.01918, 0.01213, 1.0),
            fill_color: LinearRgba::new(0.0, 0.9734452903984125, 0.7835377915261935, 1.0),
            non_fill_color: LinearRgba::new(
                0.03688945040110004,
                0.018500220128379697,
                0.010960094006488246,
                1.0,
            ),
            noisiness: 0.5,
            distortion: 0.025,
        };
    }
}

#[derive(Resource)]
pub struct SandPipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    pipeline_id: CachedRenderPipelineId,
}

pub fn sand_system(
    view: ViewQuery<(
        &ViewTarget,
        &SandSettings,
        &DynamicUniformIndex<SandSettings>,
    )>,
    sand_pipeline: Option<Res<SandPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<SandSettings>>,
    mut ctx: RenderContext,
) {
    let Some(sand_pipeline) = sand_pipeline else {
        return;
    };

    let (view_target, _sand_settings, settings_index) = view.into_inner();

    let Some(pipeline) = pipeline_cache.get_render_pipeline(sand_pipeline.pipeline_id) else {
        return;
    };

    let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
        return;
    };

    let post_process = view_target.post_process_write();

    let bind_group = &ctx.render_device().create_bind_group(
        "sand_bind_group",
        &pipeline_cache.get_bind_group_layout(&sand_pipeline.layout),
        &BindGroupEntries::sequential((
            post_process.source,
            &sand_pipeline.sampler,
            settings_binding.clone(),
        )),
    );

    let mut render_pass = ctx
        .command_encoder()
        .begin_render_pass(&RenderPassDescriptor {
            label: Some("sand_pass"),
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

fn init_sand_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
    pipeline_cache: Res<PipelineCache>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "sand_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                // screen texture
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::NonFiltering),
                uniform_buffer::<SandSettings>(true),
            ),
        ),
    );

    let sampler = render_device.create_sampler(&SamplerDescriptor::default());

    let shader = asset_server.load(SAND_SHADER);

    let pipeline_id = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("sand_pipeline".into()),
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

    commands.insert_resource(SandPipeline {
        layout,
        sampler,
        pipeline_id,
    });
}
