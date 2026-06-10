use bevy::{
    camera::{Hdr, RenderTarget},
    camera_controller::free_camera::{FreeCamera, FreeCameraPlugin},
    color::palettes::css,
    core_pipeline::tonemapping::Tonemapping,
    post_process::bloom::Bloom,
    prelude::*,
    render::render_resource::TextureFormat,
    window::WindowResolution,
};

use crate::{bloom::BloomCompositeMode, follow_cursor::FollowCursor, post_process::prelude::*};

// pub const TEXTURE_FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;
pub const TEXTURE_FORMAT: TextureFormat = TextureFormat::Rgba16Float;

mod bloom;
mod follow_cursor;
mod post_process;
mod ui;

fn main() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            resolution: WindowResolution::new(512, 512), //.with_scale_factor_override(1.0),
            ..default()
        }),
        ..default()
    }));
    app.add_plugins((
        ThresholdPlugin,
        MixPlugin,
        GaussianBlurPlugin,
        TemporalPlugin,
        SandPlugin,
        ui::UiPlugin,
        follow_cursor::FollowCursorPlugin,
        FreeCameraPlugin,
        bloom::BloomCustomPlugin,
    ));

    app.add_systems(Startup, setup_2d);
    app.add_systems(
        Update,
        (
            update_gaussian_blur_settings,
            update_mix_settings,
            toggle_sand,
            change_tonemap,
        ),
    );
    app.add_systems(FixedUpdate, (ui_circle_move, worldspace_circle_move));

    app.run();
}

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
pub struct PrimaryCamera;

#[allow(unused)]
fn setup_2d(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        PrimaryCamera,
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(css::BLACK.into()),
            ..default()
        },
        GaussianBlurSettings::default(),
        MixSettings::default(),
        ThresholdSettings::default(),
        TemporalSettings::preset(),
        SandSettings::default(),
        bloom::Bloom {
            intensity: 0.02,
            low_frequency_boost: 0.7,
            low_frequency_boost_curvature: 0.95,
            high_pass_frequency: 1.0,
            prefilter: bloom::BloomPrefilter {
                threshold: 0.0,
                threshold_softness: 0.0,
            },
            composite_mode: BloomCompositeMode::EnergyConserving,
            ..default()
        },
        Tonemapping::AcesFitted,
        Hdr,
    ));

    // let rect_handle = asset_server.load("images/app_outline.png");

    // commands.spawn((
    //     Sprite {
    //         image: rect_handle.clone(),
    //         custom_size: Some(Vec2::new(128.0, 128.0)),
    //         ..default()
    //     },
    //     Transform {
    //         translation: Vec3::new(-32.0, 32.0, 1.0),
    //         ..default()
    //     },
    //     MoveInCircle {
    //         radius: 32.0,
    //         speed: 8.0,
    //         rotation: 0.0,
    //     },
    // ));
    // commands.spawn((
    //     Sprite {
    //         image: rect_handle.clone(),
    //         custom_size: Some(Vec2::new(128.0, 128.0)),
    //         ..default()
    //     },
    //     Transform {
    //         translation: Vec3::new(32.0, -32.0, 1.0),
    //         ..default()
    //     },
    //     FollowCursor,
    // ));
}

#[allow(unused)]
fn setup_3d(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    // window: Single<&Window, With<PrimaryWindow>>,
) {
    let image_handle = images.add(Image::new_target_texture(
        1024,
        1024,
        TEXTURE_FORMAT,
        Some(TEXTURE_FORMAT),
    ));

    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let cube_material_handle = materials.add(StandardMaterial {
        base_color_texture: Some(image_handle.clone()),
        reflectance: 0.02,
        unlit: true,
        ..default()
    });

    commands.spawn((
        PrimaryCamera,
        Camera2d,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(css::BLACK.into()),
            ..default()
        },
        GaussianBlurSettings::default(),
        ThresholdSettings::default(),
        TemporalSettings {
            fade_in_speed: 50,
            fade_out_speed: 15,
            heat_speed: 6,
            cool_speed: 2,
        },
        SandSettings::default(),
        RenderTarget::Image(image_handle.clone().into()),
    ));

    let rect_handle = asset_server.load("images/app_outline.png");

    commands.spawn((
        Sprite {
            image: rect_handle.clone(),
            custom_size: Some(Vec2::new(128.0, 128.0)),
            ..default()
        },
        Transform {
            translation: Vec3::new(-32.0, 32.0, 1.0),
            ..default()
        },
        MoveInCircle {
            radius: 32.0,
            speed: 6.0,
            rotation: 0.0,
        },
    ));
    commands.spawn((
        Sprite {
            image: rect_handle.clone(),
            custom_size: Some(Vec2::new(128.0, 128.0)),
            ..default()
        },
        Transform {
            translation: Vec3::new(32.0, -32.0, 1.0),
            ..default()
        },
        FollowCursor,
    ));

    commands.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(cube_material_handle.clone()),
        Transform::from_xyz(-1.0, 0.0, 0.0),
    ));
    commands.spawn((
        Mesh3d(cube),
        MeshMaterial3d(cube_material_handle),
        Transform::from_xyz(1.0, 0.0, 0.0),
    ));

    commands.spawn((
        Camera3d::default(),
        FreeCamera::default(),
        Transform::from_xyz(0.0, 0.0, 15.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

const MIX_ADJUST_SPEED: f32 = 0.25;

fn update_mix_settings(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query: Query<&mut MixSettings>,
) {
    for mut mix_settings in query {
        let prev_alpha = mix_settings.alpha;

        if keyboard_input.pressed(KeyCode::Period) {
            mix_settings.alpha += time.delta_secs() * MIX_ADJUST_SPEED;
        }
        if keyboard_input.pressed(KeyCode::Comma) {
            mix_settings.alpha -= time.delta_secs() * MIX_ADJUST_SPEED;
        }

        if prev_alpha != mix_settings.alpha {
            println!("alpha: {} -> {}", prev_alpha, mix_settings.alpha);
        }
    }
}

fn toggle_sand(
    mut commands: Commands,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query: Query<(Entity, Has<SandSettings>, Has<TemporalSettings>)>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyO) {
        for (entity, has_sand, has_temporal) in query {
            if has_sand {
                commands.entity(entity).remove::<SandSettings>();
            } else {
                commands.entity(entity).insert(SandSettings::default());
            }

            if has_temporal {
                commands.entity(entity).remove::<TemporalSettings>();
            } else {
                commands.entity(entity).insert(TemporalSettings::preset());
            }
        }
    }
}

fn update_gaussian_blur_settings(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query: Query<&mut GaussianBlurSettings>,
) {
    for mut gaussian_blur_settings in query {
        if keyboard_input.just_pressed(KeyCode::ArrowUp) {
            println!(
                "kernel_size {} -> {}",
                gaussian_blur_settings.kernel_size,
                gaussian_blur_settings.kernel_size + 1
            );
            gaussian_blur_settings.kernel_size += 1;
        }
        if keyboard_input.just_pressed(KeyCode::ArrowDown) {
            println!(
                "kernel_size {} -> {}",
                gaussian_blur_settings.kernel_size,
                gaussian_blur_settings.kernel_size.saturating_sub(1)
            );
            gaussian_blur_settings.kernel_size =
                gaussian_blur_settings.kernel_size.saturating_sub(1);
        }

        if keyboard_input.just_pressed(KeyCode::Equal) {
            println!(
                "sampling_distance_factor {} -> {}",
                gaussian_blur_settings.sampling_distance_factor,
                gaussian_blur_settings.sampling_distance_factor + 1.0
            );
            gaussian_blur_settings.sampling_distance_factor += 1.0;
        }
        if keyboard_input.just_pressed(KeyCode::Minus) {
            println!(
                "sampling_distance_factor {} -> {}",
                gaussian_blur_settings.sampling_distance_factor,
                gaussian_blur_settings.sampling_distance_factor - 1.0
            );
            gaussian_blur_settings.sampling_distance_factor -= 1.0;
        }
    }
}

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
struct MoveInCircle {
    radius: f32,
    speed: f32,
    rotation: f32,
}

impl Default for MoveInCircle {
    fn default() -> Self {
        return MoveInCircle {
            radius: 16.0,
            speed: 1.0,
            rotation: 0.0,
        };
    }
}

fn ui_circle_move(query: Query<(&mut MoveInCircle, &mut UiTransform)>) {
    for (mut move_in_circle, mut transform) in query {
        let vec = Vec2::from_angle(0.01745329 * move_in_circle.rotation) * move_in_circle.radius;
        transform.translation = Val2::new(px(vec.x), px(vec.y));
        move_in_circle.rotation += move_in_circle.speed;
    }
}

fn worldspace_circle_move(query: Query<(&mut MoveInCircle, &mut Transform)>) {
    for (mut move_in_circle, mut transform) in query {
        let vec = Vec2::from_angle(0.01745329 * move_in_circle.rotation) * move_in_circle.radius;
        transform.translation = vec.extend(transform.translation.z);
        move_in_circle.rotation += move_in_circle.speed;
    }
}

fn change_tonemap(
    mut commands: Commands,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query_tonemapping: Query<(Entity, &Tonemapping)>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyT) {
        for (entity, tonemapping) in query_tonemapping {
            dbg!(next_tonemap(tonemapping));
            commands.entity(entity).insert(next_tonemap(tonemapping));
        }
    }
}

fn next_tonemap(tonemapping: &Tonemapping) -> Tonemapping {
    match tonemapping {
        Tonemapping::None => Tonemapping::AcesFitted,
        Tonemapping::AcesFitted => Tonemapping::AgX,
        Tonemapping::AgX => Tonemapping::BlenderFilmic,
        Tonemapping::BlenderFilmic => Tonemapping::Reinhard,
        Tonemapping::Reinhard => Tonemapping::ReinhardLuminance,
        Tonemapping::ReinhardLuminance => Tonemapping::PbrNeutral,
        Tonemapping::PbrNeutral => Tonemapping::SomewhatBoringDisplayTransform,
        Tonemapping::SomewhatBoringDisplayTransform => Tonemapping::TonyMcMapface,
        Tonemapping::TonyMcMapface => Tonemapping::None,
    }
}
