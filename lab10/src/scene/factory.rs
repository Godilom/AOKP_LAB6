//! Шаблон «простая фабрика»: создание игровых объектов по типу.
//! Внешний вид объектов описан в JSON-файле; тип материала каждого
//! вида — полем "type".

use std::collections::HashMap;
use std::fs;

use bevy::image::ImageSamplerDescriptor;
use bevy::prelude::*;
use serde::Deserialize;

use super::game_object::{BoardLayout, GameObject};
use super::graphic_object::GraphicObject;
use super::mesh::ObjMesh;
use crate::logic::Cell;
use crate::materials::{MaterialDescription, PbrMaterials, TextureCache};

/// Вид объекта в JSON-файле: ключ, по которому находятся меш и материал.
/// Определяет только внешний вид: поведение задаётся моделью.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub enum GameObjectType {
    LightObject,
    HeavyObject,
    BorderObject,
    Player,
    Monster,
    Bomb,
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

/// Описание внешнего вида объектов одного вида в JSON-файле.
#[derive(Debug, Deserialize)]
struct GameObjectDescription {
    /// Путь к obj-файлу с геометрической формой.
    mesh: String,
    /// Материал; его тип задаётся полем "type".
    material: MaterialDescription,
}

/// Ресурсы, в которые фабрика загружает меши, материалы и текстуры.
pub struct FactoryAssets<'a> {
    pub meshes: &'a mut Assets<Mesh>,
    pub materials: &'a mut Assets<StandardMaterial>,
    pub images: &'a mut Assets<Image>,
    /// PBR-материалы запоминаются для просмотра их карт (клавиша P).
    pub pbr: &'a mut PbrMaterials,
}

/// Фабрика игровых объектов: меш и материал для каждого вида.
#[derive(Resource)]
pub struct GameObjectFactory {
    /// Меш для каждого вида объекта.
    meshes: HashMap<GameObjectType, Handle<Mesh>>,
    /// Материал для каждого вида объекта.
    materials: HashMap<GameObjectType, Handle<StandardMaterial>>,
    /// Раскладка карты: по ней объекты переводят клетки в координаты сцены.
    layout: BoardLayout,
}

impl GameObjectFactory {
    /// Читает JSON-файл, загружает меши и текстуры и создаёт материалы.
    ///
    /// Материал создаётся через общий интерфейс `SceneMaterial`, поэтому код
    /// не зависит от того, какие типы материалов существуют. Одинаковые
    /// obj-файлы и текстуры загружаются один раз.
    pub fn init(
        path: &str,
        layout: BoardLayout,
        assets: FactoryAssets,
        sampler: ImageSamplerDescriptor,
    ) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
        // Ошибка формата и неизвестный "type" — с номером строки и столбца.
        let descriptions: HashMap<GameObjectType, GameObjectDescription> =
            serde_json::from_str(&text).map_err(|error| format!("{path}: {error}"))?;

        let mut textures = TextureCache::new(assets.images, sampler);
        let mut loaded: HashMap<&str, Handle<Mesh>> = HashMap::new();
        let mut meshes = HashMap::new();
        let mut materials = HashMap::new();

        for (&kind, description) in &descriptions {
            let mesh = match loaded.get(description.mesh.as_str()) {
                Some(mesh) => mesh.clone(),
                None => {
                    // Касательные нужны карте нормалей PBR-материала.
                    let mesh = ObjMesh::load(&description.mesh)?
                        .to_bevy_mesh()
                        .with_generated_tangents()
                        .map_err(|error| format!("{}: {error}", description.mesh))?;
                    let mesh = assets.meshes.add(mesh);
                    loaded.insert(&description.mesh, mesh.clone());
                    mesh
                }
            };
            let material = description
                .material
                .as_material()
                .build(&mut textures)
                .map_err(|error| format!("{path}, {kind:?}: {error}"))?;
            let handle = assets.materials.add(material.clone());
            assets.pbr.register(&handle, &material);
            meshes.insert(kind, mesh);
            materials.insert(kind, handle);
        }

        println!(
            "Описано видов объектов: {}, загружено мешей: {}, текстур: {}",
            descriptions.len(),
            loaded.len(),
            textures.count()
        );
        Ok(Self {
            meshes,
            materials,
            layout,
        })
    }

    /// Компоненты вывода для вида `kind`: клоны ссылок на общий меш
    /// и общий материал этого вида.
    pub fn render_components(
        &self,
        kind: GameObjectType,
    ) -> Result<(Mesh3d, MeshMaterial3d<StandardMaterial>), String> {
        match (self.meshes.get(&kind), self.materials.get(&kind)) {
            (Some(mesh), Some(material)) => {
                Ok((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())))
            }
            _ => Err(format!("вид объекта {kind:?} не описан в JSON-файле")),
        }
    }

    /// Создаёт игровой объект заданного вида в заданной клетке.
    pub fn create(&self, kind: GameObjectType, position: IVec2) -> Result<GameObject, String> {
        let (Mesh3d(mesh), MeshMaterial3d(material)) = self.render_components(kind)?;
        let graphic_object = GraphicObject::new(Vec3::ZERO, 0.0, mesh, material);
        Ok(GameObject::new(graphic_object, position, self.layout))
    }

    /// Точка сцены для клетки (центр клетки на высоте объектов).
    pub fn world_position(&self, cell: IVec2) -> Vec3 {
        self.layout.to_world(cell.as_vec2())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_file_describes_all_types() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/GameObjectsDescription.json"
        );
        let text = fs::read_to_string(path).unwrap();
        let descriptions: HashMap<GameObjectType, GameObjectDescription> =
            serde_json::from_str(&text).unwrap();
        assert_eq!(descriptions.len(), 6);
        let kind = |kind| &descriptions[&kind].material;
        assert!(matches!(
            kind(GameObjectType::LightObject),
            MaterialDescription::PhongMaterialWithTexture(_)
        ));
        assert!(matches!(
            kind(GameObjectType::HeavyObject),
            MaterialDescription::PbrMaterial(_)
        ));
        assert!(matches!(
            kind(GameObjectType::Player),
            MaterialDescription::PhongMaterial(_)
        ));
    }

    #[test]
    fn unknown_material_type_has_line_number() {
        let error = serde_json::from_str::<HashMap<GameObjectType, GameObjectDescription>>(
            "{\n  \"Player\": {\n    \"mesh\": \"a.obj\",\n    \"material\": {\"type\": \"Gold\"}\n  }\n}",
        )
        .unwrap_err();
        assert_eq!(error.line(), 4);
    }
}
