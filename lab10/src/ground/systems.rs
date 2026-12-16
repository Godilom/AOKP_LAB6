//! Создание основания с текстурой, выбор текстуры и режима фильтрации.

use bevy::image::ImageSampler;
use bevy::math::Affine2;
use bevy::prelude::*;

use super::components::{Ground, GroundTexture, GroundTextures, TextureFilter, UseMipmaps};
use crate::config::{
    GROUND_TEXTURE_FILE, GROUND_TEXTURE_REPEAT, MIP_LEVELS_TEXTURE_SIZE, NOISE_TEXTURE_FILE,
    PLANE_MATERIAL_PATH, PLANE_MESH_PATH,
};
use crate::materials::load_phong_material;
use crate::materials::{PhongMaterial, PhongMaterialWithTexture, SceneMaterial, TextureCache};
use crate::scene::{ObjMesh, mip_levels_texture};

/// Основание изменилось: другой режим фильтрации, мип-карты или текстура.
type GroundChanged = Or<(
    Changed<TextureFilter>,
    Changed<UseMipmaps>,
    Changed<GroundTexture>,
)>;

/// Создаёт основание: меш, материал и обе текстуры. Ошибка загрузки
/// текстуры не завершает программу: основание создаётся без неё.
pub fn spawn_ground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mesh = ObjMesh::load(PLANE_MESH_PATH)
        .unwrap_or_else(|error| panic!("Ошибка загрузки меша: {error}"));
    let phong = load_phong_material(PLANE_MATERIAL_PATH).unwrap_or_else(|error| {
        eprintln!("Основание: {error}");
        PhongMaterial::default()
    });
    // Материал основания — материал Фонга с текстурой, создаётся той же
    // операцией build, что и материалы объектов.
    let description = PhongMaterialWithTexture {
        phong,
        texture: GROUND_TEXTURE_FILE.to_string(),
    };

    let filter = TextureFilter::default();
    let mipmaps = UseMipmaps::default();
    let sampler = filter.sampler(mipmaps);
    let mut cache = TextureCache::new(&mut images, sampler.clone());
    // Цвет текстуры умножается на base_color материала,
    // затем учитывается освещение.
    let mut material = description.build(&mut cache).unwrap_or_else(|error| {
        eprintln!("Основание: {error}");
        description.phong.to_standard()
    });
    let noise = cache
        .load(NOISE_TEXTURE_FILE)
        .map_err(|error| eprintln!("Основание: {error}"))
        .ok();
    // Текстуры, между которыми переключается основание.
    let textures = GroundTextures {
        sand: material.base_color_texture.clone(),
        noise,
        mip_levels: mip_levels_texture(MIP_LEVELS_TEXTURE_SIZE, sampler)
            .map(|texture| images.add(texture))
            .map_err(|error| eprintln!("Основание: {error}"))
            .ok(),
    };
    let choice = GroundTexture::default();
    // Текстурные координаты умножаются: текстура повторяется
    // GROUND_TEXTURE_REPEAT раз вдоль каждой стороны.
    material.uv_transform = Affine2::from_scale(Vec2::splat(GROUND_TEXTURE_REPEAT));

    commands.spawn((
        Ground,
        filter,
        mipmaps,
        choice,
        textures,
        Mesh3d(meshes.add(mesh.to_bevy_mesh())),
        MeshMaterial3d(materials.add(material)),
        Transform::IDENTITY,
    ));
}

/// Клавиша T переключает текстуру, клавиши 1–4 — режим фильтрации,
/// M — мип-карты для точечной и билинейной фильтрации.
pub fn read_ground_keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    ground: Single<(&mut TextureFilter, &mut UseMipmaps, &mut GroundTexture), With<Ground>>,
) {
    let (mut filter, mut mipmaps, mut choice) = ground.into_inner();
    if keyboard.just_pressed(KeyCode::KeyT) {
        *choice = choice.next();
    }
    if keyboard.just_pressed(KeyCode::KeyM) {
        mipmaps.0 = !mipmaps.0;
    }
    let keys = [
        (KeyCode::Digit1, TextureFilter::Point),
        (KeyCode::Digit2, TextureFilter::Bilinear),
        (KeyCode::Digit3, TextureFilter::Trilinear),
        (KeyCode::Digit4, TextureFilter::Anisotropic),
    ];
    for (key, mode) in keys {
        if keyboard.just_pressed(key) {
            *filter = mode;
        }
    }
}

/// Переносит выбранную текстуру и режим фильтрации в материал основания,
/// если они изменились.
///
/// Параметры выборки хранятся в текстуре, а связь текстуры с шейдером —
/// в материале. Поэтому изменёнными отмечаются и текстура, и материал:
/// движок пересоздаёт объект выборки и привязку материала к нему.
pub fn apply_ground_texture(
    ground: Query<
        (
            &TextureFilter,
            &UseMipmaps,
            &GroundTexture,
            &GroundTextures,
            &MeshMaterial3d<StandardMaterial>,
        ),
        GroundChanged,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    for (filter, mipmaps, choice, textures, material) in &ground {
        let Some(mut material) = materials.get_mut(&material.0) else {
            continue;
        };
        let texture = textures.get(*choice).cloned();
        if let Some(mut image) = texture.as_ref().and_then(|texture| images.get_mut(texture)) {
            image.sampler = ImageSampler::Descriptor(filter.sampler(*mipmaps));
        }
        // Присваивание отмечает материал изменённым.
        material.base_color_texture = texture;
    }
}
