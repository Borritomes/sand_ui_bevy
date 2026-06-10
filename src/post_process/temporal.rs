use bevy::{
    core_pipeline::{Core2d, FullscreenShader},
    image::ToExtents,
    material::descriptor::{
        BindGroupLayoutDescriptor, CachedRenderPipelineId, FragmentState, RenderPipelineDescriptor,
    },
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup,
        camera::ExtractedCamera,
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

use crate::{TEXTURE_FORMAT, post_process::threshold::threshold_system};

pub const TEMPORAL_SHADER: &str = "shaders/temporal.wgsl";

#[derive(Default)]
pub struct TemporalPlugin;

impl Plugin for TemporalPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<TemporalSettings>::default(),
            UniformComponentPlugin::<TemporalSettings>::default(),
            ExtractComponentPlugin::<TemporalTexture>::default(),
        ));

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        // render_app.add_observer(on_temporal_settings_add);
        render_app.add_systems(RenderStartup, init_temporal_pipeline);
        render_app.add_systems(
            Render,
            prepare_cached_texture::<TemporalTexture, TemporalSettings>,
        );
        render_app.add_systems(Core2d, temporal_system.after(threshold_system));
    }
}

/// fade speed is how much is subtracted from the brightness every frame
/// heat speed is how fast the temperature increases every frame
/// cold speed is how fast the temperature decreases every frame
#[derive(Component, Reflect, Clone, ExtractComponent, ShaderType)]
#[reflect(Component)]
pub struct TemporalSettings {
    pub fade_in_speed: u32,
    pub fade_out_speed: u32,
    pub heat_speed: u32,
    pub cool_speed: u32,
}

impl TemporalSettings {
    pub fn preset() -> Self {
        Self {
            fade_in_speed: 50 * 3,
            fade_out_speed: 15 * 3,
            heat_speed: 6,
            cool_speed: 2,
        }
    }
}

impl Default for TemporalSettings {
    fn default() -> Self {
        Self {
            fade_in_speed: 1,
            fade_out_speed: 1,
            heat_speed: 1,
            cool_speed: 1,
        }
    }
}

#[derive(Component, Clone, ExtractComponent)]
pub struct TemporalTexture {
    pub cached: CachedTexture,
}

impl From<CachedTexture> for TemporalTexture {
    fn from(value: CachedTexture) -> Self {
        TemporalTexture { cached: value }
    }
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
        &mut TemporalTexture,
        &DynamicUniformIndex<TemporalSettings>,
    )>,
    temporal_pipeline: Option<Res<TemporalPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<TemporalSettings>>,
    render_device: Res<RenderDevice>,
    mut texture_cache: ResMut<TextureCache>,
    mut ctx: RenderContext,
) {
    let Some(temporal_pipeline) = temporal_pipeline else {
        return;
    };

    let (view_target, _temporal_settings, mut temporal_texture, settings_index) = view.into_inner();

    let Some(pipeline) = pipeline_cache.get_render_pipeline(temporal_pipeline.pipeline_id) else {
        return;
    };

    let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
        return;
    };

    let post_process = view_target.post_process_write();

    {
        let bind_group = &ctx.render_device().create_bind_group(
            "temporal_bind_group",
            &pipeline_cache.get_bind_group_layout(&temporal_pipeline.layout),
            &BindGroupEntries::sequential((
                post_process.source,
                &temporal_texture.cached.default_view,
                &temporal_pipeline.sampler,
                settings_binding.clone(),
            )),
        );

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
    temporal_texture.cached = new_cached_texture;

    ctx.command_encoder().copy_texture_to_texture(
        TexelCopyTextureInfo {
            texture: post_process.destination_texture,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
        },
        TexelCopyTextureInfo {
            texture: &temporal_texture.cached.texture,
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

// A is the cached texture, b is the settings
// query runs on entities with B but not A
// if the entity does not have A it is created for it
pub fn prepare_cached_texture<
    TextureComponent: Component + From<CachedTexture>,
    ShaderSettings: Component,
>(
    mut commands: Commands,
    mut texture_cache: ResMut<TextureCache>,
    render_device: Res<RenderDevice>,
    views: Query<(Entity, &ExtractedCamera), (Without<TextureComponent>, With<ShaderSettings>)>,
) {
    for (entity, camera) in views {
        if let Some(size) = camera.physical_viewport_size {
            let texture_descriptor = TextureDescriptor {
                label: Some("cached_texture"),
                size: size
                    .as_vec2()
                    .round()
                    .as_uvec2()
                    .max(UVec2::ONE)
                    .to_extents(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TEXTURE_FORMAT,
                usage: TextureUsages::RENDER_ATTACHMENT
                    | TextureUsages::TEXTURE_BINDING
                    | TextureUsages::COPY_DST,
                view_formats: &[],
            };

            let texture = texture_cache.get(&render_device, texture_descriptor);

            commands
                .entity(entity)
                .insert(TextureComponent::from(texture));
        }
    }
}

// fn on_temporal_settings_add(
//     event: On<Add, TemporalSettings>,
//     render_device: Res<RenderDevice>,
//     // window: Single<&Window>,
//     mut commands: Commands,
// ) {
//     let texture_descriptor = TextureDescriptor {
//         label: Some("temporal_texture"),
//         size: Extent3d {
//             width: 768,
//             height: 768,
//             // width: window.width() as u32,
//             // height: window.height() as u32,
//             depth_or_array_layers: 1,
//         },
//         mip_level_count: 1,
//         sample_count: 1,
//         dimension: TextureDimension::D2,
//         format: TEXTURE_FORMAT,
//         usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
//         view_formats: &[],
//     };

//     let texture = render_device.create_texture(&texture_descriptor);

//     commands
//         .entity(event.entity)
//         .insert(TemporalTexture { texture: texture, cached: None });
// }
