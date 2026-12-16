mod bomb;
mod camera;
mod config;
mod game;
mod ground;
mod hud;
mod logic;
mod materials;
mod monsters;
mod scene;
mod schedule;

use bevy::prelude::*;

use bomb::BombPlugin;
use camera::CameraPlugin;
use game::GamePlugin;
use ground::GroundPlugin;
use hud::HudPlugin;
use materials::MaterialsPlugin;
use monsters::MonstersPlugin;
use scene::ScenePlugin;
use schedule::SchedulePlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: config::WINDOW_TITLE.to_string(),
                resolution: (config::WINDOW_WIDTH, config::WINDOW_HEIGHT).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            SchedulePlugin,
            GamePlugin,
            ScenePlugin,
            GroundPlugin,
            MonstersPlugin,
            BombPlugin,
            MaterialsPlugin,
            CameraPlugin,
            HudPlugin,
        ))
        .run();
}
