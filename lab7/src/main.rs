mod camera;
mod config;
mod game;
mod hud;
mod logic;
mod scene;
mod schedule;

use bevy::prelude::*;

use camera::CameraPlugin;
use game::GamePlugin;
use hud::HudPlugin;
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
            CameraPlugin,
            HudPlugin,
        ))
        .run();
}
