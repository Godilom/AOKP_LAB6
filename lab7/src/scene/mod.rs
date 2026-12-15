//! Представление: создание сцены по уровню с помощью фабрики,
//! перемещение объектов, источник света.

mod factory;
mod game_object;
mod graphic_object;
mod light;
mod material;
mod mesh;

use std::collections::{BTreeMap, HashMap};

use bevy::prelude::*;

use crate::config::{GAME_OBJECTS_PATH, PLANE_MATERIAL_PATH, PLANE_MESH_PATH};
use crate::game::CurrentLevel;
use crate::schedule::GameSet;
use factory::{GameObjectFactory, GameObjectType};
use game_object::{BoardLayout, animate_game_objects, sync_game_objects};
use graphic_object::GraphicObject;
use light::{SceneLight, apply_light, spawn_scene_light};
use material::PhongMaterial;
use mesh::ObjMesh;

pub use game_object::{GameObject, Player};

/// Связь клеток уровня с сущностями, которые их изображают.
///
/// Логика игры оперирует клетками, а анимацию нужно запустить
/// у конкретной сущности: этот ресурс переводит одно в другое.
#[derive(Resource, Default)]
pub struct CellEntities(HashMap<IVec2, Entity>);

impl CellEntities {
    /// Переносит сущность из клетки `from` в клетку `to`.
    pub fn relocate(&mut self, from: IVec2, to: IVec2) -> Option<Entity> {
        let entity = self.0.remove(&from)?;
        self.0.insert(to, entity);
        Some(entity)
    }
}

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::BLACK))
            .init_resource::<SceneLight>()
            .init_resource::<CellEntities>()
            .add_systems(Startup, (setup_scene, spawn_scene_light))
            .add_systems(Update, animate_game_objects.in_set(GameSet::Animation))
            .add_systems(
                Update,
                (sync_game_objects, apply_light).in_set(GameSet::Render),
            );
    }
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cell_entities: ResMut<CellEntities>,
    level: Res<CurrentLevel>,
) {
    let level = &level.0;
    let layout = BoardLayout::new(level.width(), level.height());

    // Без фабрики работа программы невозможна.
    let factory = GameObjectFactory::init(GAME_OBJECTS_PATH, layout, &mut meshes, &mut materials)
        .unwrap_or_else(|error| panic!("Ошибка создания фабрики: {error}"));

    let plane_mesh = ObjMesh::load(PLANE_MESH_PATH)
        .unwrap_or_else(|error| panic!("Ошибка загрузки меша: {error}"));
    let plane_material = PhongMaterial::load(PLANE_MATERIAL_PATH)
        .unwrap_or_else(|error| panic!("Ошибка загрузки материала: {error}"));
    let plane = GraphicObject::new(
        Vec3::ZERO,
        0.0,
        meshes.add(plane_mesh.to_bevy_mesh()),
        materials.add(plane_material.to_standard_material()),
    );
    commands.spawn(plane.render_components());

    let mut counts: BTreeMap<GameObjectType, usize> = BTreeMap::new();
    let mut spawn = |kind: GameObjectType, position: IVec2| -> Entity {
        let object = factory
            .create(kind, position)
            .unwrap_or_else(|error| panic!("{error}"));
        *counts.entry(kind).or_insert(0) += 1;
        let components = object.graphic_object().render_components();
        commands.spawn((object, components)).id()
    };

    for (position, cell) in level.objects() {
        if let Some(kind) = GameObjectType::from_cell(cell) {
            let entity = spawn(kind, position);
            cell_entities.0.insert(position, entity);
        }
    }

    let player = spawn(GameObjectType::Player, level.player());
    commands.entity(player).insert(Player);

    for (kind, count) in &counts {
        println!("[setup_scene] {kind:?}: {count}");
    }

    commands.insert_resource(factory);
}
