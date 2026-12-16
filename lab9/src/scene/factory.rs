//! Шаблон «простая фабрика»: создание игровых объектов по типу.
//! Внешний вид объектов описан в JSON-файле.

use std::collections::HashMap;
use std::fs;

use bevy::prelude::*;
use serde::Deserialize;

use super::game_object::{BoardLayout, GameObject};
use super::graphic_object::GraphicObject;
use super::mesh::ObjMesh;
use crate::logic::Cell;

/// Тип игрового объекта. Определяет только внешний вид:
/// поведение задаётся клеткой модели.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameObjectType {
    LightObject,
    HeavyObject,
    BorderObject,
    Player,
    Monster,
}

impl GameObjectType {
    pub fn from_cell(cell: Cell) -> Option<Self> {
        match cell {
            Cell::Empty => None,
            Cell::Light => Some(Self::LightObject),
            Cell::Heavy => Some(Self::HeavyObject),
            Cell::Border => Some(Self::BorderObject),
        }
    }
}

/// Описание внешнего вида объектов одного типа в JSON-файле.
///
/// Поля структуры заполняются библиотекой serde автоматически:
/// имя поля совпадает с ключом записи JSON.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GameObjectDescription {
    /// Путь к obj-файлу с геометрической формой.
    mesh: String,
    /// Параметры материала (вложенная запись).
    material: MaterialDescription,
}

/// Параметры материала; имена совпадают с полями StandardMaterial (ЛР №5).
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct MaterialDescription {
    /// Альбедо (r, g, b, a) в пространстве sRGB.
    base_color: [f32; 4],
    /// 0.0 — диэлектрик, 1.0 — металл.
    metallic: f32,
    /// Шероховатость от 0.0 (гладкая) до 1.0 (матовая).
    perceptual_roughness: f32,
    /// Сила блика диэлектрика.
    reflectance: f32,
    /// Самосвечение (r, g, b) в линейном пространстве, кд/м².
    emissive: [f32; 3],
}

impl Default for MaterialDescription {
    fn default() -> Self {
        Self {
            base_color: [1.0, 1.0, 1.0, 1.0],
            metallic: 0.0,
            perceptual_roughness: 0.5,
            reflectance: 0.5,
            emissive: [0.0, 0.0, 0.0],
        }
    }
}

impl MaterialDescription {
    fn to_standard_material(&self) -> StandardMaterial {
        let [r, g, b, a] = self.base_color;
        let [er, eg, eb] = self.emissive;
        StandardMaterial {
            base_color: Color::srgba(r, g, b, a),
            metallic: self.metallic,
            perceptual_roughness: self.perceptual_roughness,
            reflectance: self.reflectance,
            emissive: LinearRgba::rgb(er, eg, eb),
            ..default()
        }
    }
}

/// Фабрика игровых объектов: меш и материал для каждого типа.
#[derive(Resource)]
pub struct GameObjectFactory {
    /// Меш для каждого типа объекта.
    meshes: HashMap<GameObjectType, Handle<Mesh>>,
    /// Материал для каждого типа объекта.
    materials: HashMap<GameObjectType, Handle<StandardMaterial>>,
    /// Раскладка карты: по ней объекты переводят клетки в координаты сцены.
    layout: BoardLayout,
}

impl GameObjectFactory {
    /// Читает JSON-файл, загружает меши и создаёт материалы всех типов.
    /// Один obj-файл загружается один раз, даже если его используют
    /// несколько типов.
    pub fn init(
        path: &str,
        layout: BoardLayout,
        mesh_assets: &mut Assets<Mesh>,
        material_assets: &mut Assets<StandardMaterial>,
    ) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
        let descriptions: HashMap<GameObjectType, GameObjectDescription> =
            serde_json::from_str(&text).map_err(|error| format!("{path}: {error}"))?;

        let mut loaded: HashMap<&str, Handle<Mesh>> = HashMap::new();
        let mut meshes = HashMap::new();
        let mut materials = HashMap::new();

        for (&kind, description) in &descriptions {
            let mesh = match loaded.get(description.mesh.as_str()) {
                Some(mesh) => mesh.clone(),
                None => {
                    let mesh = mesh_assets.add(ObjMesh::load(&description.mesh)?.to_bevy_mesh());
                    loaded.insert(&description.mesh, mesh.clone());
                    mesh
                }
            };
            meshes.insert(kind, mesh);
            materials.insert(
                kind,
                material_assets.add(description.material.to_standard_material()),
            );
        }

        Ok(Self {
            meshes,
            materials,
            layout,
        })
    }

    /// Создаёт игровой объект заданного типа в заданной клетке.
    /// Объекты одного типа разделяют меш и материал (клоны ссылок).
    pub fn create(&self, kind: GameObjectType, position: IVec2) -> Result<GameObject, String> {
        let (Some(mesh), Some(material)) = (self.meshes.get(&kind), self.materials.get(&kind))
        else {
            return Err(format!("тип объекта {kind:?} не описан в JSON-файле"));
        };
        let graphic_object = GraphicObject::new(Vec3::ZERO, 0.0, mesh.clone(), material.clone());
        Ok(GameObject::new(graphic_object, position, self.layout))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_file_describes_all_types() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/game_objects.json");
        let text = fs::read_to_string(path).unwrap();
        let descriptions: HashMap<GameObjectType, GameObjectDescription> =
            serde_json::from_str(&text).unwrap();
        assert_eq!(descriptions.len(), 5);
        assert!(
            descriptions[&GameObjectType::Player]
                .mesh
                .ends_with("Sphere.obj")
        );
    }

    #[test]
    fn json_error_has_line_number() {
        let error = serde_json::from_str::<HashMap<GameObjectType, GameObjectDescription>>(
            "{\n  \"player\": {\n    \"mesh\": 1\n  }\n}",
        )
        .unwrap_err();
        assert_eq!(error.line(), 3);
    }
}
