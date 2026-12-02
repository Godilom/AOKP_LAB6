//! Модуль общих данных: карта проходимости, файлы мешей и материалов,
//! типы объектов, загруженные данные и игровые объекты на карте.

use bevy::prelude::*;

use crate::light::SceneLight;
use crate::phong_material::PhongShaderMaterial;

pub const MAP_SIZE: usize = 21;
pub const MAP_CENTER: i32 = 10;
pub const CELL_SIZE: f32 = 1.0;
/// Меши кубов 1 × 1 × 1 с центром в начале координат: подъём на 0.5.
pub const OBJECT_HEIGHT: f32 = 0.5;

#[rustfmt::skip]
pub const PASSABILITY_MAP: [[u8; MAP_SIZE]; MAP_SIZE] = [
    [3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3],
    [3,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,2,0,0,0,3],
    [3,0,2,1,2,0,2,0,2,2,2,1,2,0,2,0,2,0,2,2,3],
    [3,0,2,0,2,0,0,0,2,0,2,0,0,0,2,0,1,0,0,0,3],
    [3,0,1,0,2,2,1,2,2,0,2,0,2,2,2,1,2,0,2,0,3],
    [3,0,0,0,0,0,0,0,0,0,2,0,0,0,0,0,2,0,2,0,3],
    [3,0,2,2,1,1,2,0,2,0,2,2,2,2,2,0,2,2,2,0,3],
    [3,0,2,0,0,0,2,0,2,0,0,0,0,0,2,0,0,0,0,0,3],
    [3,0,2,0,2,2,2,0,2,0,2,2,1,2,2,2,1,2,2,0,3],
    [3,0,0,0,2,0,0,0,2,0,2,0,0,0,0,0,0,0,1,0,3],
    [3,2,2,2,2,0,2,2,2,0,2,0,2,2,2,2,2,2,2,0,3],
    [3,0,0,0,2,0,0,0,1,0,2,0,0,0,2,0,0,0,0,0,3],
    [3,0,2,0,2,2,2,0,2,1,2,0,2,2,2,0,2,2,2,2,3],
    [3,0,2,0,0,0,2,0,0,0,2,0,0,0,2,0,2,0,0,0,3],
    [3,2,2,2,2,0,2,2,2,0,2,2,2,0,1,0,2,2,2,0,3],
    [3,0,0,0,0,0,2,0,2,0,0,0,2,0,1,0,0,0,2,0,3],
    [3,0,2,0,2,1,2,0,2,0,2,2,2,0,2,2,2,0,2,0,3],
    [3,0,1,0,1,0,0,0,0,0,2,0,0,0,2,0,0,0,0,0,3],
    [3,0,2,1,2,0,2,2,2,2,2,0,2,0,2,0,2,2,2,2,3],
    [3,0,0,0,0,0,0,0,0,0,0,0,2,0,2,0,0,0,0,0,3],
    [3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3],
];

pub const MESH_FILES: [&str; 3] = [
    "assets/meshes/SimplePlane.obj", // 0 — плоскость (основание сцены)
    "assets/meshes/ChamferBox.obj",  // 1 — куб со скруглёнными рёбрами
    "assets/meshes/Box.obj",         // 2 — куб
];

pub const MATERIAL_FILES: [&str; 4] = [
    "assets/materials/green_plane.txt",
    "assets/materials/yellow_chamfer.txt",
    "assets/materials/light_gray.txt",
    "assets/materials/dark_gray.txt",
];

/// Меш и материал основания сцены: индексы в MESH_FILES и MATERIAL_FILES.
pub const PLANE: (usize, usize) = (0, 0);

/// Тип объекта на карте → (номер меша, номер материала); 0 — ячейка пуста.
pub fn object_type(kind: u8) -> Option<(usize, usize)> {
    match kind {
        1 => Some((1, 1)),
        2 => Some((2, 2)),
        3 => Some((2, 3)),
        _ => None,
    }
}

#[derive(Resource, Default)]
pub struct SceneAssets {
    pub meshes: Vec<Handle<Mesh>>,
    pub materials: Vec<Handle<PhongShaderMaterial>>,
}

#[derive(Resource)]
pub struct MapObjects {
    cells: [[Option<Entity>; MAP_SIZE]; MAP_SIZE],
}

impl Default for MapObjects {
    fn default() -> Self {
        Self {
            cells: [[None; MAP_SIZE]; MAP_SIZE],
        }
    }
}

impl MapObjects {
    pub fn get(&self, cell: IVec2) -> Option<Entity> {
        self.cells[cell.y as usize][cell.x as usize]
    }

    pub fn set(&mut self, cell: IVec2, entity: Entity) {
        self.cells[cell.y as usize][cell.x as usize] = Some(entity);
    }

    pub fn count(&self) -> usize {
        self.cells.iter().flatten().flatten().count()
    }
}

pub fn initial_camera_position() -> Vec3 {
    Vec3::new(14.0, 26.0, 24.0)
}

pub fn initial_light() -> SceneLight {
    let mut light = SceneLight::new(Vec3::new(8.0, 20.0, 12.0));
    light.set_ambient(Vec4::new(0.3, 0.3, 0.3, 1.0));
    light.set_diffuse(Vec4::new(1.0, 1.0, 1.0, 1.0));
    light.set_specular(Vec4::new(1.0, 1.0, 1.0, 1.0));
    light
}
