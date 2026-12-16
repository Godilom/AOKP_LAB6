//! PBR-материал с картами: базовый цвет, нормали и упакованная ORM.

use bevy::prelude::*;
use serde::Deserialize;

use super::{SceneMaterial, TextureCache};
use crate::scene::TextureKind;

/// PBR-материал с текстурами (третий тип, добавлен без изменения кода
/// загрузки: структура + `impl SceneMaterial` + вариант перечисления).
///
/// - `base_color_texture` — альбедо (цвет без света и теней), sRGB;
/// - `normal_map` — нормали в касательном пространстве: рельеф без
///   лишних треугольников; линейные данные;
/// - `orm_texture` — три карты в одной текстуре: R — затенение (occlusion),
///   G — шероховатость (roughness), B — металличность (metallic); линейные
///   данные. Bevy читает затенение из R, а шероховатость и металличность
///   из G и B, поэтому одна текстура ставится в оба поля материала.
///
/// `metallic` и `perceptual_roughness` — множители значений из ORM:
/// 1.0 — значения берутся из текстуры как есть.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PbrMaterial {
    pub base_color_texture: String,
    #[serde(default)]
    pub normal_map: Option<String>,
    #[serde(default)]
    pub orm_texture: Option<String>,
    #[serde(default = "white")]
    pub base_color: [f32; 4],
    #[serde(default = "one")]
    pub metallic: f32,
    #[serde(default = "one")]
    pub perceptual_roughness: f32,
    #[serde(default = "half")]
    pub reflectance: f32,
}

fn white() -> [f32; 4] {
    [1.0; 4]
}

fn one() -> f32 {
    1.0
}

fn half() -> f32 {
    0.5
}

impl SceneMaterial for PbrMaterial {
    fn build(&self, textures: &mut TextureCache) -> Result<StandardMaterial, String> {
        let [r, g, b, a] = self.base_color;
        let mut material = StandardMaterial {
            base_color: Color::srgba(r, g, b, a),
            base_color_texture: Some(textures.load(&self.base_color_texture)?),
            metallic: self.metallic,
            perceptual_roughness: self.perceptual_roughness,
            reflectance: self.reflectance,
            ..default()
        };
        if let Some(path) = &self.normal_map {
            material.normal_map_texture = Some(textures.load_as(path, TextureKind::Normal)?);
        }
        if let Some(path) = &self.orm_texture {
            // Одна текстура — три карты, ссылка в двух полях материала.
            let orm = textures.load_as(path, TextureKind::Data)?;
            material.occlusion_texture = Some(orm.clone());
            material.metallic_roughness_texture = Some(orm);
        }
        Ok(material)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orm_is_one_texture_in_two_fields() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/");
        let pbr = PbrMaterial {
            base_color_texture: format!("{dir}heavy_object.png"),
            normal_map: Some(format!("{dir}heavy_object_normal.png")),
            orm_texture: Some(format!("{dir}heavy_object_orm.png")),
            base_color: white(),
            metallic: 1.0,
            perceptual_roughness: 1.0,
            reflectance: 0.5,
        };
        let mut images = Assets::<Image>::default();
        let mut textures = TextureCache::new(&mut images, default());
        let material = pbr.build(&mut textures).unwrap();

        assert_eq!(
            material.occlusion_texture,
            material.metallic_roughness_texture
        );
        assert!(material.normal_map_texture.is_some());
        assert_eq!(textures.count(), 3, "цвет, нормали, ORM");
        let orm = images.get(&material.occlusion_texture.unwrap()).unwrap();
        assert_eq!(
            orm.texture_descriptor.format,
            bevy::render::render_resource::TextureFormat::Rgba8Unorm
        );
    }
}
