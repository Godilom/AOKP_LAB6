//! Вывод FPS (ЛР №4) и количества ходов в заголовок окна.

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

use crate::config::WINDOW_TITLE;
use crate::game::CurrentLevel;
use crate::schedule::GameSet;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_systems(Update, update_window_title.in_set(GameSet::Render));
    }
}

fn update_window_title(
    diagnostics: Res<DiagnosticsStore>,
    level: Res<CurrentLevel>,
    mut window: Single<&mut Window>,
    mut last_title: Local<String>,
) {
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|fps| fps.smoothed())
        .unwrap_or_default()
        .round()
        .max(0.0) as u32;
    let title = format!("{WINDOW_TITLE} [{fps} FPS] [ходов: {}]", level.0.moves());

    // Заголовок меняется, только если текст изменился.
    if title != *last_title {
        window.title = title.clone();
        *last_title = title;
    }
}
