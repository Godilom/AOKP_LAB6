//! Вывод FPS и включённых составляющих освещённости в заголовок окна.

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

use crate::light::{LightComponent, SceneLight};

pub fn update_window_title(
    diagnostics: Res<DiagnosticsStore>,
    light: Res<SceneLight>,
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

    let flag = |component, name| {
        if light.is_enabled(component) {
            name
        } else {
            "-"
        }
    };
    let title = format!(
        "Lab06 [{fps} FPS] [{} {} {} {}]",
        flag(LightComponent::Ambient, "A"),
        flag(LightComponent::Diffuse, "D"),
        flag(LightComponent::Specular, "S"),
        flag(LightComponent::Emission, "E"),
    );

    if title != *last_title {
        for mut window in &mut windows {
            window.title = title.clone();
        }
        *last_title = title;
    }
}
