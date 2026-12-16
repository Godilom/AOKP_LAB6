//! Материал Фонга без текстуры и его чтение из текстового файла.

use std::fs;

use bevy::prelude::*;
use serde::Deserialize;

use super::{SceneMaterial, TextureCache};

/// Параметры материала по модели Фонга.
///
/// Фоновая составляющая (`ambient`) в файле допускается, но не
/// используется: фоновый свет в Bevy задаётся для всей сцены.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct PhongMaterial {
    /// Диффузная составляющая (r, g, b, a).
    pub diffuse: [f32; 4],
    /// Зеркальная составляющая (r, g, b, a).
    pub specular: [f32; 4],
    /// Самосвечение (r, g, b, a).
    pub emission: [f32; 4],
    /// Степень отполированности.
    pub shininess: f32,
}

impl Default for PhongMaterial {
    fn default() -> Self {
        Self {
            diffuse: [0.8, 0.8, 0.8, 1.0],
            specular: [0.0, 0.0, 0.0, 1.0],
            emission: [0.0, 0.0, 0.0, 1.0],
            shininess: 0.0,
        }
    }
}

impl PhongMaterial {
    /// Шероховатость: чем больше блеск, тем меньше шероховатость.
    pub fn roughness(&self) -> f32 {
        (2.0 / (self.shininess.max(0.0) + 2.0)).sqrt().max(0.089)
    }

    /// Перевод параметров Фонга в параметры стандартного материала Bevy.
    pub fn to_standard(&self) -> StandardMaterial {
        let [r, g, b, a] = self.diffuse;
        let [sr, sg, sb, _] = self.specular;
        let [er, eg, eb, _] = self.emission;
        StandardMaterial {
            base_color: Color::srgba(r, g, b, a),
            reflectance: ((sr + sg + sb) / 3.0).clamp(0.0, 1.0),
            perceptual_roughness: self.roughness(),
            metallic: 0.0,
            emissive: LinearRgba::rgb(er, eg, eb),
            ..default()
        }
    }
}

impl SceneMaterial for PhongMaterial {
    /// Материал без текстуры: только параметры Фонга.
    fn build(&self, _textures: &mut TextureCache) -> Result<StandardMaterial, String> {
        Ok(self.to_standard())
    }
}

/// Разбор текстового описания материала: строки `diffuse: r g b a` и т. п.
/// Двоеточие после ключа необязательно, `#` — комментарий.
pub fn parse_phong_material(text: &str) -> Result<PhongMaterial, String> {
    let mut material = PhongMaterial::default();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let key = parts.next().unwrap_or_default().trim_end_matches(':');
        let values = parts
            .map(str::parse::<f32>)
            .collect::<Result<Vec<f32>, _>>()
            .map_err(|error| format!("строка {}: {error}", index + 1))?;
        match (key, values.as_slice()) {
            ("diffuse", &[r, g, b, a]) => material.diffuse = [r, g, b, a],
            ("specular", &[r, g, b, a]) => material.specular = [r, g, b, a],
            ("emission", &[r, g, b, a]) => material.emission = [r, g, b, a],
            ("shininess", &[s]) => material.shininess = s,
            // Фоновая составляющая задаётся для всей сцены.
            ("ambient", &[_, _, _, _]) => {}
            _ => return Err(format!("строка {}: неверная строка «{line}»", index + 1)),
        }
    }
    Ok(material)
}

/// Чтение материала Фонга из файла.
pub fn load_phong_material(path: &str) -> Result<PhongMaterial, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    parse_phong_material(&text).map_err(|error| format!("{path}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plane_material_file() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/materials/PlaneMaterial.txt"
        );
        let material = load_phong_material(path).unwrap();
        assert_eq!(material.diffuse, [0.6, 0.6, 0.6, 1.0]);
        assert_eq!(material.shininess, 64.0);
        assert!(parse_phong_material("diffuse: 1 2\n").is_err());
    }

    #[test]
    fn phong_to_standard() {
        let material = PhongMaterial {
            specular: [0.3, 0.6, 0.9, 1.0],
            shininess: 64.0,
            ..default()
        }
        .to_standard();
        assert!(
            (material.reflectance - 0.6).abs() < 1e-6,
            "среднее зеркальной"
        );
        assert!((material.perceptual_roughness - (2.0f32 / 66.0).sqrt()).abs() < 1e-6);
        assert_eq!(PhongMaterial::default().roughness(), 1.0);
    }
}
