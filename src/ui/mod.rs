use bevy::prelude::*;
use tokens::*;

mod tokens;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(dropdown_menu_observer);

        app.add_systems(Update, dropdown_menu_item_hover);
        app.add_systems(Startup, scene.spawn());
    }
}

fn scene() -> impl SceneList {
    return bsn_list![button("button")];
}

fn button(label: &str) -> impl Scene {
    bsn! {
        #button
        // BackgroundColor(BLACK)
        Node {
            border: UiRect::all(STROKE_SIZE),
            border_radius: BorderRadius::all(BORDER_RADIUS),
            margin: UiRect::all(MARGIN),
            flex_direction: FlexDirection::Column
        }
        Outline {
            width: STROKE_SIZE,
            color: WHITE
        }
        Text(label)
        TextColor(WHITE)
        TextFont {
            font_size: FontSize::Px(FONT_SIZE)
        }
        DropdownMenu
        HoverInvert
        Button
    }
}

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
pub struct DropdownMenu {
    is_open: bool,
    label: String,
    items: Vec<String>,
}

impl Default for DropdownMenu {
    fn default() -> Self {
        let mut items: Vec<String> = Vec::new();
        items.push("Menu1".to_string());
        items.push("Menu2".to_string());
        items.push("Menu3".to_string());

        return DropdownMenu {
            is_open: false,
            label: "Dropdown".into(),
            items: items,
        };
    }
}

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
pub struct DropdownMenuItem;

#[derive(Component, Reflect, Debug, Default, Clone)]
#[reflect(Component)]
pub struct HoverInvert;

fn dropdown_menu_item_hover(
    query: Query<(&mut BackgroundColor, &mut TextColor, &Interaction), (Changed<Interaction>, With<HoverInvert>)>,
) {
    for (mut background_color, mut text_color, interaction) in query {
        match *interaction {
            Interaction::None => {
                background_color.0 = BLACK;
                text_color.0 = WHITE;
            }
            _ => {
                background_color.0 = WHITE;
                text_color.0 = BLACK;
            }
        }
    }
}

fn dropdown_menu_observer(
    event: On<Pointer<Press>>,
    mut commands: Commands,
    mut query_dropdown: Query<(&mut DropdownMenu, Option<&Children>)>,
    query_dropdown_menu_item: Query<Has<DropdownMenuItem>>,
) {
    if let Ok((mut dropdown_menu, children)) = query_dropdown.get_mut(event.entity) {
        if dropdown_menu.is_open == true {
            println!("close");
            if let Some(children) = children {
                for entity in children.iter() {
                    if let Ok(is_dropdown_menu_item) = query_dropdown_menu_item.get(entity) {
                        if is_dropdown_menu_item == true {
                            commands.entity(entity).despawn();
                        }
                    }
                }
            }

            dropdown_menu.is_open = false;
        } else {
            println!("open");
            for label in dropdown_menu.items.iter() {
                commands.spawn((
                    Text(label.clone()),
                    TextFont {
                        font_size: FontSize::Px(FONT_SIZE),
                        ..default()
                    },
                    TextColor(WHITE),
                    BackgroundColor(BLACK),
                    DropdownMenuItem,
                    Button,
                    HoverInvert,
                    ChildOf(event.entity),
                ));
            }

            dropdown_menu.is_open = true;
        }
    }
}
