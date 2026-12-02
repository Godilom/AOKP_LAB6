use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

use crate::phong_material::PhongShaderMaterial;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightComponent {
    Ambient,
    Diffuse,
    Specular,
    Emission,
}

#[derive(Resource)]
pub struct SceneLight {
    /// Позиция источника в глобальной системе координат.
    position: Vec3,

    ambient: Vec4,

    diffuse: Vec4,

    specular: Vec4,

    enabled: [bool; 4],
}

/// Параметры источника в том виде, в котором их читает шейдер phong.wgsl.
#[derive(Debug, Clone, PartialEq, ShaderType)]
pub struct LightUniform {
    pub position: Vec4,
    pub ambient: Vec4,
    pub diffuse: Vec4,
    pub specular: Vec4,
    pub enabled: Vec4,
}

#[derive(Component)]
pub struct SceneLightMarker;

impl SceneLight {
    pub fn new(position: Vec3) -> Self {
        Self {
            position,
            ambient: Vec4::new(0.2, 0.2, 0.2, 1.0),
            diffuse: Vec4::ONE,
            specular: Vec4::ONE,
            enabled: [true; 4],
        }
    }

    pub fn set_ambient(&mut self, color: Vec4) {
        self.ambient = color;
    }

    pub fn set_diffuse(&mut self, color: Vec4) {
        self.diffuse = color;
    }

    pub fn set_specular(&mut self, color: Vec4) {
        self.specular = color;
    }

    pub fn position(&self) -> Vec3 {
        self.position
    }

    pub fn toggle(&mut self, component: LightComponent) {
        let enabled = &mut self.enabled[component as usize];
        *enabled = !*enabled;
    }

    pub fn is_enabled(&self, component: LightComponent) -> bool {
        self.enabled[component as usize]
    }

    pub fn uniform(&self) -> LightUniform {
        let flag = |on: bool| if on { 1.0 } else { 0.0 };
        let [a, d, s, e] = self.enabled;

        LightUniform {
            position: self.position.extend(1.0),
            ambient: self.ambient,
            diffuse: self.diffuse,
            specular: self.specular,
            enabled: Vec4::new(flag(a), flag(d), flag(s), flag(e)),
        }
    }

    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.position)
    }
}

pub fn spawn_scene_light(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    light: &SceneLight,
) {
    let d = light.diffuse;
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.2))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(d.x, d.y, d.z),
            unlit: true,
            ..default()
        })),
        light.transform(),
        SceneLightMarker,
    ));
}

pub fn toggle_light_components(keyboard: Res<ButtonInput<KeyCode>>, mut light: ResMut<SceneLight>) {
    let keys = [
        (KeyCode::Digit1, LightComponent::Ambient),
        (KeyCode::Digit2, LightComponent::Diffuse),
        (KeyCode::Digit3, LightComponent::Specular),
        (KeyCode::Digit4, LightComponent::Emission),
    ];

    for (key, component) in keys {
        if keyboard.just_pressed(key) {
            light.toggle(component);
        }
    }
}

/// Переносит параметры ресурса во все материалы Фонга и в метку источника.
/// is_changed() пропускает работу, если ресурс не менялся.
pub fn apply_light(
    light: Res<SceneLight>,
    mut materials: ResMut<Assets<PhongShaderMaterial>>,
    mut markers: Query<&mut Transform, With<SceneLightMarker>>,
) {
    if !light.is_changed() {
        return;
    }

    let uniform = light.uniform();
    for (_, material) in materials.iter_mut() {
        material.light = uniform.clone();
    }

    for mut transform in &mut markers {
        *transform = light.transform();
    }
}
