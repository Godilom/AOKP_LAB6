//! Вывод FPS в заголовок окна. Кадры считает встроенный плагин Bevy
//! FrameTimeDiagnosticsPlugin, система только читает его значение.

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

use crate::light::SceneLight;
use crate::phong_material::Emission;

pub fn update_window_title(
    diagnostics: Res<DiagnosticsStore>,
    light: Res<SceneLight>,
    emission: Res<Emission>,
    mut windows: Query<&mut Window>,
    mut last_title: Local<String>,
) {
    let Some(fps) = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|fps| fps.smoothed())
    else {
        return;
    };
    let fps = fps.round().max(0.0) as u32;
    let on_off = |enabled: bool| if enabled { "вкл" } else { "выкл" };
    let title = format!(
        "Lab06 [{fps} FPS] [1 фон: {}] [2 свечение: {}]",
        on_off(light.is_ambient_enabled()),
        on_off(emission.is_enabled()),
    );

    if title != *last_title {
        for mut window in &mut windows {
            window.title = title.clone();
        }
        *last_title = title;
    }
}
