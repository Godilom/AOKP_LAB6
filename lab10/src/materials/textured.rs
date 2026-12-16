//! Материал Фонга с текстурой.

use bevy::prelude::*;
use serde::Deserialize;

use super::{PhongMaterial, SceneMaterial, TextureCache};

/// Материал Фонга с наложенной текстурой: цвет текстуры умножается
/// на диффузную составляющую, затем учитывается освещение.
///
/// Наследования в Rust нет: параметры Фонга — поле `phong` (композиция).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PhongMaterialWithTexture {
    /// Параметры Фонга: в JSON-файле записываются рядом с полем `texture`.
    #[serde(flatten)]
    pub phong: PhongMaterial,
    /// Путь к файлу текстуры.
    pub texture: String,
}

impl SceneMaterial for PhongMaterialWithTexture {
    /// Материал с текстурой: параметры Фонга и ссылка на текстуру.
    fn build(&self, textures: &mut TextureCache) -> Result<StandardMaterial, String> {
        let mut material = self.phong.to_standard();
        material.base_color_texture = Some(textures.load(&self.texture)?);
        Ok(material)
    }
}
