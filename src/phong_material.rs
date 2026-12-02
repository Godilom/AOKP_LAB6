use std::fs;

use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::light::{LightUniform, SceneLight};

const PHONG_SHADER: &str = "embedded://bevy_lab06_meshes/shaders/phong.wgsl";

pub struct PhongMaterialPlugin;

impl Plugin for PhongMaterialPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/phong.wgsl");
        app.add_plugins(MaterialPlugin::<PhongShaderMaterial>::default());
    }
}

/// Параметры материала в терминах модели освещения Фонга.
///
/// Каждый цвет задаётся четвёркой (r, g, b, a) в диапазоне [0.0, 1.0].
#[derive(Debug, Clone, PartialEq, ShaderType)]
pub struct PhongMaterial {
    /// Диффузная отражающая способность (основной цвет объекта), Md.
    pub diffuse: Vec4,

    /// Фоновая отражающая способность, Ma.
    pub ambient: Vec4,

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
            ambient: Vec4::new(0.2, 0.2, 0.2, 1.0),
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
                ("ambient", &[r, g, b, a]) => material.ambient = Vec4::new(r, g, b, a),
                ("specular", &[r, g, b, a]) => material.specular = Vec4::new(r, g, b, a),
                ("emission", &[r, g, b, a]) => material.emission = Vec4::new(r, g, b, a),
                ("shininess", &[p]) => material.shininess = p,
                _ => return Err(format!("{path}:{line_number}: неверная строка «{line}»")),
            }
        }

        Ok(material)
    }

    pub fn to_shader_material(&self, light: &SceneLight) -> PhongShaderMaterial {
        PhongShaderMaterial {
            material: self.clone(),
            light: light.uniform(),
        }
    }
}

/// AsBindGroup передаёт поля в шейдер: binding 0 — параметры материала,
/// binding 1 — параметры источника. Источник общий для всей сцены, его
/// копию во всех материалах обновляет система apply_light.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PhongShaderMaterial {
    #[uniform(0)]
    pub material: PhongMaterial,

    #[uniform(1)]
    pub light: LightUniform,
}

impl Material for PhongShaderMaterial {
    fn fragment_shader() -> ShaderRef {
        PHONG_SHADER.into()
    }
}
