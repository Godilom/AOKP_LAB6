//! Система материалов: общий интерфейс `SceneMaterial` и материалы,
//! реализующие его. Тип материала задаётся полем "type" JSON-файла.

mod pbr;
mod phong;
mod textured;
mod textures;
mod view;

use bevy::prelude::*;
use serde::Deserialize;

use crate::schedule::GameSet;
use view::{apply_pbr_view, read_pbr_key};

pub use pbr::PbrMaterial;
pub use phong::{PhongMaterial, load_phong_material};
pub use textured::PhongMaterialWithTexture;
pub use textures::TextureCache;
pub use view::PbrMaterials;

/// Общий интерфейс всех материалов (аналог абстрактного класса Material).
pub trait SceneMaterial {
    /// «Применение» материала: создание материала движка с параметрами
    /// этого материала. Текстуры загружаются через `textures`.
    fn build(&self, textures: &mut TextureCache) -> Result<StandardMaterial, String>;
}

/// Материал в JSON-файле. Поле `"type"` определяет вариант:
/// `"PhongMaterial"` — без текстуры, `"PhongMaterialWithTexture"` —
/// с текстурой из поля `"texture"`, `"PbrMaterial"` — с картами PBR.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type")]
pub enum MaterialDescription {
    PhongMaterial(PhongMaterial),
    PhongMaterialWithTexture(PhongMaterialWithTexture),
    PbrMaterial(PbrMaterial),
}

impl MaterialDescription {
    /// Материал через общий интерфейс. Ссылка `&dyn SceneMaterial`
    /// указывает на материал любого типа; метод `build` вызывается
    /// у того типа, на который она фактически указывает.
    pub fn as_material(&self) -> &dyn SceneMaterial {
        match self {
            MaterialDescription::PhongMaterial(material) => material,
            MaterialDescription::PhongMaterialWithTexture(material) => material,
            MaterialDescription::PbrMaterial(material) => material,
        }
    }
}

/// Плагин системы материалов: просмотр карт PBR-материалов (клавиша P).
pub struct MaterialsPlugin;

impl Plugin for MaterialsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PbrMaterials>()
            .add_systems(Update, read_pbr_key.in_set(GameSet::Input))
            .add_systems(Update, apply_pbr_view.in_set(GameSet::Render));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_field_selects_material() {
        let plain: MaterialDescription =
            serde_json::from_str(r#"{"type": "PhongMaterial", "shininess": 8.0}"#).unwrap();
        assert!(matches!(plain, MaterialDescription::PhongMaterial(_)));

        let textured: MaterialDescription = serde_json::from_str(
            r#"{"type": "PhongMaterialWithTexture", "texture": "a.png",
                "diffuse": [1.0, 1.0, 0.6, 1.0], "ambient": [0.4, 0.4, 0.2, 1.0]}"#,
        )
        .unwrap();
        let MaterialDescription::PhongMaterialWithTexture(textured) = textured else {
            panic!("ожидался материал с текстурой");
        };
        assert_eq!(textured.texture, "a.png");
        assert_eq!(textured.phong.diffuse, [1.0, 1.0, 0.6, 1.0]);

        let error = serde_json::from_str::<MaterialDescription>(r#"{"type": "Gold"}"#);
        assert!(error.is_err(), "неизвестный тип материала — ошибка");
    }

    #[test]
    fn build_is_called_for_actual_type() {
        // Ссылка на общий интерфейс указывает то на один, то на другой тип.
        let mut images = Assets::<Image>::default();
        let mut textures = TextureCache::new(&mut images, default());
        let phong = PhongMaterial::default();
        let with_texture = PhongMaterialWithTexture {
            phong: phong.clone(),
            texture: concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/textures/light_object.png"
            )
            .to_string(),
        };

        let mut material: &dyn SceneMaterial = &phong;
        let plain = material.build(&mut textures).unwrap();
        material = &with_texture;
        let textured = material.build(&mut textures).unwrap();

        assert!(plain.base_color_texture.is_none());
        assert!(textured.base_color_texture.is_some());
        assert_eq!(textures.count(), 1);
    }
}
