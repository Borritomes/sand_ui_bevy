use bevy::{math::ops::abs, prelude::*};
use bevy_egui::EguiPlugin;
use bevy_inspector_egui::quick::WorldInspectorPlugin;

use crate::post_process::{DistanceFieldSettings, ThresholdShaderSettings, SmoothSdfSettings, UiPostProcessPlugin};

mod post_process;

fn main() {
    let mut app = App::new();

    app.add_plugins((DefaultPlugins, UiPostProcessPlugin));

    // Add 3rd party plugins
    app.add_plugins((EguiPlugin::default(), WorldInspectorPlugin::default()));

    app.add_systems(Startup, setup);
    app.add_systems(Update, jiggle_system);

    app.run();
}

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
pub struct Jiggle {
    anchor_point: Vec2,
    current_offset: Vec2,
    max_offset: Vec2,
    travel_direction: Vec2,
    speed: f32,
}

impl Jiggle {
    fn randomize_travel_direction(&mut self) {
        self.travel_direction.x = rand::random_range(-1.0..=1.0);
        self.travel_direction.y = rand::random_range(-1.0..=1.0);
        self.travel_direction = self.travel_direction.normalize_or(Vec2::ONE);
        self.travel_direction *= self.speed;
    }
}

fn setup(mut commands: Commands, asset_server: ResMut<AssetServer>) {
    commands.spawn((
        Name::new("Cat"),
        Transform::default(),
        Sprite::from_image(asset_server.load("soggycat.jpg")),
        Jiggle {
            anchor_point: Vec2::ZERO,
            current_offset: Vec2::ZERO,
            max_offset: Vec2::new(32.0, 32.0),
            travel_direction: Vec2::ZERO,
            speed: 2.0,
        },
    ));

    commands.spawn((
        Camera2d,
        ThresholdShaderSettings { threshold: 0.5 },
        DistanceFieldSettings { size: 16.0 },
        SmoothSdfSettings { threshold: 0.5 }
    ));

    commands.spawn((
        Node {
            width: vw(50),
            height: vh(50),
            border: UiRect::all(px(4.)),
            justify_self: JustifySelf::Center,
            align_self: AlignSelf::Center,
            border_radius: BorderRadius::all(px(32)),
            ..default()
        },
        BorderColor::all(bw(1.0)),
    ));
}

fn jiggle_system(query: Query<(&mut Jiggle, &mut Transform)>) {
    for (mut jiggle, mut transform) in query {
        if jiggle.travel_direction.length() == 0.0 {
            jiggle.randomize_travel_direction();
        }

        if abs(jiggle.current_offset.length()) > jiggle.max_offset.length() {
            jiggle.randomize_travel_direction();
        }

        jiggle.current_offset.x += jiggle.travel_direction.x;
        jiggle.current_offset.y += jiggle.travel_direction.y;

        transform.translation.x = jiggle.anchor_point.x + jiggle.current_offset.x;
        transform.translation.y = jiggle.anchor_point.y + jiggle.current_offset.y;
    }
}

fn bw(brightness: f32) -> Color {
    return Color::srgba(brightness, brightness, brightness, 1.0);
}
#[allow(unused)]
fn bwa(brightness: f32, alpha: f32) -> Color {
    return Color::srgba(brightness, brightness, brightness, alpha);
}

#[allow(unused)]
fn bw_u8(brightness: u8) -> Color {
    return Color::srgba_u8(brightness, brightness, brightness, 255);
}
#[allow(unused)]
fn bwa_u8(brightness: u8, alpha: u8) -> Color {
    return Color::srgba_u8(brightness, brightness, brightness, alpha);
}
