//! Точечный источник света и фоновое освещение (ЛР №5).

use bevy::prelude::*;

use crate::config::{AMBIENT_BRIGHTNESS, LIGHT_INTENSITY, LIGHT_POSITION, LIGHT_RANGE};

#[derive(Resource)]
pub struct SceneLight {
    /// Позиция источника в глобальной системе координат.
    position: Vec3,
    /// Цвет диффузной и зеркальной составляющих.
    color: Color,
    /// Световой поток, люмены.
    intensity: f32,
    /// Радиус действия источника.
    range: f32,
    /// Цвет фоновой составляющей.
    ambient_color: Color,
    /// Яркость фоновой составляющей, кд/м².
    ambient_brightness: f32,
}

#[derive(Component)]
pub struct SceneLightMarker;

impl Default for SceneLight {
    fn default() -> Self {
        Self {
            position: LIGHT_POSITION,
            color: Color::WHITE,
            intensity: LIGHT_INTENSITY,
            range: LIGHT_RANGE,
            ambient_color: Color::WHITE,
            ambient_brightness: AMBIENT_BRIGHTNESS,
        }
    }
}

impl SceneLight {
    fn point_light(&self) -> PointLight {
        PointLight {
            color: self.color,
            intensity: self.intensity,
            range: self.range,
            ..default()
        }
    }

    fn transform(&self) -> Transform {
        Transform::from_translation(self.position)
    }

    fn ambient_light(&self) -> GlobalAmbientLight {
        GlobalAmbientLight {
            color: self.ambient_color,
            brightness: self.ambient_brightness,
            ..default()
        }
    }
}

pub fn spawn_scene_light(mut commands: Commands, light: Res<SceneLight>) {
    commands.spawn((light.point_light(), light.transform(), SceneLightMarker));
}

/// Переносит параметры ресурса в сущность источника и в фоновое освещение.
/// is_changed() пропускает работу, если ресурс не менялся.
pub fn apply_light(
    light: Res<SceneLight>,
    mut query: Query<(&mut PointLight, &mut Transform), With<SceneLightMarker>>,
    mut ambient: ResMut<GlobalAmbientLight>,
) {
    if !light.is_changed() {
        return;
    }
    for (mut point_light, mut transform) in &mut query {
        *point_light = light.point_light();
        *transform = light.transform();
    }
    *ambient = light.ambient_light();
}
