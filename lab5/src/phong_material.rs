use std::fs;

use bevy::prelude::*;

/// Параметры материала в терминах модели освещения Фонга.
///
/// Каждый цвет задаётся четвёркой (r, g, b, a) в диапазоне [0.0, 1.0].
/// Материал не используется движком напрямую: метод
/// `to_standard_material` переводит его в стандартный материал Bevy.
#[derive(Debug, Clone, PartialEq)]
pub struct PhongMaterial {
    /// Диффузная отражающая способность (основной цвет объекта), Md.
    pub diffuse: Vec4,

    /// Зеркальная отражающая способность (сила блика), Ms.
    pub specular: Vec4,

    /// Цвет самосвечения, Me.
    pub emission: Vec4,

    /// Степень отполированности (концентрация блика), p.
    pub shininess: f32,
}

impl Default for PhongMaterial {
    fn default() -> Self {
        Self {
            diffuse: Vec4::new(0.8, 0.8, 0.8, 1.0),
            specular: Vec4::new(0.0, 0.0, 0.0, 1.0),
            emission: Vec4::new(0.0, 0.0, 0.0, 1.0),
            shininess: 0.0,
        }
    }
}

impl PhongMaterial {
    pub fn load(path: &str) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
        let mut material = Self::default();

        for (index, line) in text.lines().enumerate() {
            let line = line.trim();

            // Пустые строки и комментарии пропускаются.
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let line_number = index + 1;
            let mut parts = line.split_whitespace();
            let key = parts.next().unwrap_or_default();

            let values = parts
                .map(str::parse::<f32>)
                .collect::<Result<Vec<f32>, _>>()
                .map_err(|error| format!("{path}:{line_number}: {error}"))?;

            match (key, values.as_slice()) {
                ("diffuse", &[r, g, b, a]) => material.diffuse = Vec4::new(r, g, b, a),
                ("specular", &[r, g, b, a]) => material.specular = Vec4::new(r, g, b, a),
                ("emission", &[r, g, b, a]) => material.emission = Vec4::new(r, g, b, a),
                ("shininess", &[p]) => material.shininess = p,
                _ => return Err(format!("{path}:{line_number}: неверная строка «{line}»")),
            }
        }

        Ok(material)
    }

    pub fn to_standard_material(&self) -> StandardMaterial {
        let d = self.diffuse;
        let e = self.emission;

        // Сила блика — наибольшая из компонент зеркальной составляющей.
        let specular_strength = self.specular.x.max(self.specular.y).max(self.specular.z);

        StandardMaterial {
            base_color: Color::srgba(d.x, d.y, d.z, d.w),
            emissive: LinearRgba::rgb(e.x, e.y, e.z),
            reflectance: specular_strength.clamp(0.0, 1.0),
            perceptual_roughness: shininess_to_roughness(self.shininess),
            metallic: 0.0,
            ..default()
        }
    }
}

/// Перевод степени отполированности p в шероховатость по соответствию
/// между моделью Блинна–Фонга и PBR: чем больше p, тем глаже поверхность.
fn shininess_to_roughness(shininess: f32) -> f32 {
    let alpha = (2.0 / (shininess.max(0.0) + 2.0)).sqrt();
    alpha.sqrt().clamp(0.089, 1.0)
}

/// Самосвечение всех материалов: исходные цвета хранятся, чтобы его
/// можно было выключить и снова включить.
#[derive(Resource)]
pub struct Emission {
    enabled: bool,
    colors: Vec<(Handle<StandardMaterial>, LinearRgba)>,
}

impl Default for Emission {
    fn default() -> Self {
        Self {
            enabled: true,
            colors: Vec::new(),
        }
    }
}

impl Emission {
    pub fn register(&mut self, material: Handle<StandardMaterial>, color: LinearRgba) {
        self.colors.push((material, color));
    }

    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}

pub fn apply_emission(emission: Res<Emission>, mut materials: ResMut<Assets<StandardMaterial>>) {
    if !emission.is_changed() {
        return;
    }

    for (handle, color) in &emission.colors {
        if let Some(mut material) = materials.get_mut(handle) {
            material.emissive = if emission.enabled {
                *color
            } else {
                LinearRgba::BLACK
            };
        }
    }
}
