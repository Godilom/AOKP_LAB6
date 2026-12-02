//! Графический объект: матрица модели, ссылки на меш и материал.

use bevy::prelude::*;

use crate::phong_material::PhongShaderMaterial;

/// Позиция и угол принадлежат объекту (композиция), меш и материал
/// хранятся по ссылкам Handle и могут быть общими (агрегация).
#[derive(Component, Debug, Clone)]
pub struct GraphicObject {
    /// Позиция объекта в глобальной системе координат.
    pub position: Vec3,

    /// Угол поворота вокруг оси Oy, в градусах.
    pub angle_deg: f32,

    /// Разделяемая ссылка на меш (геометрическую форму).
    pub mesh: Handle<Mesh>,

    /// Разделяемая ссылка на материал.
    pub material: Handle<PhongShaderMaterial>,
}

impl GraphicObject {
    pub fn new(
        position: Vec3,
        angle_deg: f32,
        mesh: Handle<Mesh>,
        material: Handle<PhongShaderMaterial>,
    ) -> Self {
        Self {
            position,
            angle_deg,
            mesh,
            material,
        }
    }

    pub fn to_transform(&self) -> Transform {
        let angle_rad = -self.angle_deg.to_radians();
        Transform::from_translation(self.position).with_rotation(Quat::from_rotation_y(angle_rad))
    }

    pub fn render_components(&self) -> (Mesh3d, MeshMaterial3d<PhongShaderMaterial>, Transform) {
        (
            Mesh3d(self.mesh.clone()),
            MeshMaterial3d(self.material.clone()),
            self.to_transform(),
        )
    }
}

pub fn spawn_graphic_object(commands: &mut Commands, object: GraphicObject) -> Entity {
    let components = object.render_components();
    commands.spawn((object, components)).id()
}
