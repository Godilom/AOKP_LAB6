mod camera;
mod data;
mod display;
mod game_object;
mod graphic_object;
mod light;
mod mesh;
mod phong_material;
mod simulation;

use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;

use camera::CameraRig;
use data::{
    MATERIAL_FILES, MESH_FILES, MapObjects, PASSABILITY_MAP, PLANE, SceneAssets,
    initial_camera_position, initial_light, object_type,
};
use display::update_window_title;
use game_object::{GameObject, spawn_game_object, sync_game_objects};
use graphic_object::{GraphicObject, spawn_graphic_object};
use light::{SceneLight, apply_light, spawn_scene_light, toggle_ambient_emission};
use mesh::ObjMesh;
use phong_material::{Emission, PhongMaterial, apply_emission};
use simulation::{apply_camera_transform, simulate_camera};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Lab06".into(),
                resolution: (1000, 700).into(),
                ..default()
            }),
            ..default()
        }))
        // Встроенный плагин подсчёта FPS (из ЛР №4).
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        // Чёрный фон сцены.
        .insert_resource(ClearColor(Color::srgb(0.0, 0.0, 0.0)))
        // Ресурс камеры из ЛР №4.
        .insert_resource(CameraRig::new(initial_camera_position()))
        // Ресурс источника света.
        .insert_resource(initial_light())
        .init_resource::<Emission>()
        .init_resource::<SceneAssets>()
        .init_resource::<MapObjects>()
        // Создание сцены при старте приложения.
        .add_systems(Startup, setup_scene)
        // Системы, выполняемые каждый кадр, в строгом порядке.
        .add_systems(
            Update,
            (
                simulate_camera,
                apply_camera_transform,
                toggle_ambient_emission,
                apply_light,
                apply_emission,
                sync_game_objects,
                update_window_title,
            )
                .chain(),
        )
        .run();
}

#[allow(clippy::too_many_arguments)]
fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut emission: ResMut<Emission>,
    mut scene_assets: ResMut<SceneAssets>,
    mut map_objects: ResMut<MapObjects>,
    camera_rig: Res<CameraRig>,
    light: Res<SceneLight>,
) {
    // Каждый меш загружается один раз; при ошибке — пустой меш и сообщение.
    scene_assets.meshes = MESH_FILES
        .iter()
        .map(|path| {
            let mesh = ObjMesh::load(path).unwrap_or_else(|error| {
                eprintln!("Ошибка загрузки меша: {error}");
                ObjMesh::default()
            });
            meshes.add(mesh.to_bevy_mesh())
        })
        .collect();

    scene_assets.materials = MATERIAL_FILES
        .iter()
        .map(|path| {
            let phong = PhongMaterial::load(path).unwrap_or_else(|error| {
                eprintln!("Ошибка загрузки материала: {error}");
                PhongMaterial::default()
            });
            let material = phong.to_standard_material();
            let emissive = material.emissive;
            let handle = materials.add(material);
            emission.register(handle.clone(), emissive);
            handle
        })
        .collect();

    let (plane_mesh, plane_material) = PLANE;
    spawn_graphic_object(
        &mut commands,
        GraphicObject::new(
            Vec3::ZERO,
            0.0,
            scene_assets.meshes[plane_mesh].clone(),
            scene_assets.materials[plane_material].clone(),
        ),
    );

    for (y, row) in PASSABILITY_MAP.iter().enumerate() {
        for (x, &kind) in row.iter().enumerate() {
            let Some((mesh_index, material_index)) = object_type(kind) else {
                continue;
            };
            let position = IVec2::new(x as i32, y as i32);
            // В одной ячейке не может находиться два объекта.
            if map_objects.get(position).is_some() {
                eprintln!("Ячейка {position} уже занята");
                continue;
            }
            let graphic_object = GraphicObject::new(
                Vec3::ZERO,
                0.0,
                scene_assets.meshes[mesh_index].clone(),
                scene_assets.materials[material_index].clone(),
            );
            let game_object = GameObject::new(graphic_object, position);
            let cell = game_object.position();
            let entity = spawn_game_object(&mut commands, game_object);
            map_objects.set(cell, entity);
        }
    }

    spawn_scene_light(&mut commands, &light);

    commands.spawn((Camera3d::default(), camera_rig.transform()));

    println!(
        "[setup_scene] Создано игровых объектов: {}, источник света в {:?}.",
        map_objects.count(),
        light.position()
    );
    println!(
        "[setup_scene] Начальная позиция камеры: {:?}",
        camera_rig.position()
    );
}
