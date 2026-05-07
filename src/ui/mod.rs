use bevy::prelude::*;
use tokens::*;

mod tokens;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, scene.spawn());
    }
}

fn scene() -> impl SceneList {
    return bsn_list![button("button")];
}

fn button(label: &str) -> impl Scene {
    bsn! {
        // BackgroundColor(BLACK)
        Node {
            height: px(32),
            border: UiRect::all(STROKE_SIZE),
            border_radius: BorderRadius::all(BORDER_RADIUS),
            margin: UiRect::all(MARGIN),
        }
        Outline {
            width: STROKE_SIZE,
            color: WHITE
        }
        Text(label)
        TextFont {
            font_size: FontSize::Px(FONT_SIZE)
        }
    }
}
