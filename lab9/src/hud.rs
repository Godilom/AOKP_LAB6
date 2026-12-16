//! Вывод FPS (ЛР №4), количества ходов, текстуры и режима фильтрации
//! основания в заголовок окна.

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

use crate::config::WINDOW_TITLE;
use crate::game::CurrentLevel;
use crate::ground::{Ground, GroundTexture, TextureFilter, UseMipmaps};
use crate::schedule::GameSet;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_systems(Update, update_window_title.in_set(GameSet::Render));
    }
}

/// Работает и после гибели игрока: состояние игрока читается из модели,
/// основание — обычным запросом, а не `Single`.
fn update_window_title(
    diagnostics: Res<DiagnosticsStore>,
    level: Res<CurrentLevel>,
    ground: Query<(&GroundTexture, &TextureFilter, &UseMipmaps), With<Ground>>,
    mut window: Single<&mut Window>,
    mut last_title: Local<String>,
) {
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|fps| fps.smoothed())
        .unwrap_or_default()
        .round()
        .max(0.0) as u32;
    let player = if level.0.player_alive() {
        format!("ходов: {}", level.0.moves())
    } else {
        "Игрок погиб".to_string()
    };
    let ground = ground
        .single()
        .map(|(texture, filter, mipmaps)| {
            // Клавиша M действует только на точечную и билинейную фильтрацию.
            let mip = match (filter, mipmaps.0) {
                (TextureFilter::Trilinear | TextureFilter::Anisotropic, _) => "всегда",
                (_, true) => "вкл",
                (_, false) => "выкл",
            };
            format!(
                " [T: {}] [1–4: {}] [M мип-карты: {mip}]",
                texture.name(),
                filter.name()
            )
        })
        .unwrap_or_default();
    let title = format!("{WINDOW_TITLE} [{fps} FPS] [{player}]{ground}");

    // Заголовок меняется, только если текст изменился.
    if title != *last_title {
        window.title = title.clone();
        *last_title = title;
    }
}
