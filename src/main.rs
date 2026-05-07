use bevy::{
    camera::ScalingMode,
    color::palettes::css, prelude::*, render::render_resource::TextureFormat,
    window::WindowResolution,
};

use crate::{follow_cursor::FollowCursor, post_process::prelude::*};

pub const TEXTURE_FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;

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
        GaussianBlurPlugin,
        TemporalPlugin,
        SandPlugin,
        ui::UiPlugin,
        follow_cursor::FollowCursorPlugin,
    ));

    app.add_systems(Startup, setup);
    app.add_systems(Update, update_gaussian_blur_settings);
    app.add_systems(FixedUpdate, (ui_circle_move, worldspace_circle_move));

    app.run();
}

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
pub struct PrimaryCamera;

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    // mut images: ResMut<Assets<Image>>,
    // window: Single<&Window, With<PrimaryWindow>>,
) {
    // let image = Image::new_target_texture(
    //     window.width() as u32,
    //     window.width() as u32,
    //     TEXTURE_FORMAT,
    //     Some(TEXTURE_FORMAT),
    // );
    // let handle = images.add(image);

    commands.spawn((
        PrimaryCamera,
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(css::BLACK.into()),
            ..default()
        },
        GaussianBlurSettings::default(),
        ThresholdSettings::default(),
        TemporalSettings {
            fade_in_speed: 100,
            fade_out_speed: 20,
            heat_speed: 20,
            cool_speed: 2,
        },
        SandSettings::default(),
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
