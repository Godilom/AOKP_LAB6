//! Массив вершин, загрузка полигональной сетки из obj-файла
//! и преобразование в меш движка.

use std::fs;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    /// Геометрические координаты в системе координат модели.
    pub position: [f32; 3],

    /// Вектор нормали к поверхности.
    pub normal: [f32; 3],

    /// Текстурные координаты.
    pub uv: [f32; 2],
}

/// Вершина полигона в f-строке: номера атрибутов, начиная с нуля.
#[derive(Debug, Clone, Copy)]
struct FaceIndex {
    position: usize,
    uv: Option<usize>,
    normal: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct ObjMesh {
    /// Массив вершин полигональной сетки.
    vertices: Vec<Vertex>,
}

impl ObjMesh {
    pub fn load(path: &str) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;

        // Этап 1. Вспомогательные массивы нужны только во время загрузки,
        // поэтому они локальные, а не поля структуры.
        let mut positions: Vec<[f32; 3]> = Vec::new();
        let mut normals: Vec<[f32; 3]> = Vec::new();
        let mut uvs: Vec<[f32; 2]> = Vec::new();
        // Каждый полигон — список вершин, вершина — тройка индексов (v, vt, vn).
        let mut faces: Vec<Vec<FaceIndex>> = Vec::new();

        for (index, line) in text.lines().enumerate() {
            let line_number = index + 1;
            let mut parts = line.split_whitespace();

            match parts.next() {
                Some("v") => positions.push(parse_floats(parts, path, line_number)?),
                Some("vn") => normals.push(parse_floats(parts, path, line_number)?),
                Some("vt") => {
                    // Третья текстурная координата, если она есть, не используется.
                    let [u, v, _] = parse_floats::<3>(parts.chain(["0"]), path, line_number)?;
                    uvs.push([u, v]);
                }
                Some("f") => {
                    let face = parts
                        .map(|token| parse_face_index(token, path, line_number))
                        .collect::<Result<Vec<_>, _>>()?;
                    if face.len() < 3 {
                        return Err(format!(
                            "{path}:{line_number}: в полигоне меньше трёх вершин"
                        ));
                    }
                    faces.push(face);
                }
                // Комментарии, пустые строки, группы и прочие строки пропускаются.
                _ => {}
            }
        }

        // Этап 2. Сборка массива вершин.
        let mut vertices = Vec::new();
        for face in &faces {
            // Многоугольник разбивается на треугольники веером:
            // (0, 1, 2), (0, 2, 3), (0, 3, 4) и т. д.
            for k in 1..face.len() - 1 {
                let triangle = [face[0], face[k], face[k + 1]];
                let corners = triangle
                    .map(|corner| get(&positions, Some(corner.position), "v", path))
                    .into_iter()
                    .collect::<Result<Vec<_>, _>>()?;

                // Нормаль треугольника — на случай, если в файле нормали не заданы.
                let flat_normal = triangle_normal(corners[0], corners[1], corners[2]);

                for (corner, position) in triangle.iter().zip(corners) {
                    let normal = match corner.normal {
                        Some(_) => get(&normals, corner.normal, "vn", path)?,
                        None => flat_normal,
                    };
                    let uv = match corner.uv {
                        Some(_) => get(&uvs, corner.uv, "vt", path)?,
                        None => [0.0, 0.0],
                    };
                    vertices.push(Vertex {
                        position,
                        normal,
                        uv,
                    });
                }
            }
        }

        println!(
            "Загружен {path}: координат {}, нормалей {}, текстурных координат {}, полигонов {}, вершин {}",
            positions.len(),
            normals.len(),
            uvs.len(),
            faces.len(),
            vertices.len()
        );

        Ok(Self { vertices })
    }

    pub fn to_bevy_mesh(&self) -> Mesh {
        let positions: Vec<[f32; 3]> = self.vertices.iter().map(|v| v.position).collect();
        let normals: Vec<[f32; 3]> = self.vertices.iter().map(|v| v.normal).collect();
        // В bevy ось v текстурных координат направлена вниз.
        let uvs: Vec<[f32; 2]> = self
            .vertices
            .iter()
            .map(|v| [v.uv[0], 1.0 - v.uv[1]])
            .collect();

        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    }
}

fn parse_floats<'a, const N: usize>(
    parts: impl Iterator<Item = &'a str>,
    path: &str,
    line_number: usize,
) -> Result<[f32; N], String> {
    let mut values = [0.0; N];
    let mut parts = parts;
    for value in &mut values {
        let token = parts
            .next()
            .ok_or_else(|| format!("{path}:{line_number}: не хватает чисел"))?;
        *value = token
            .parse()
            .map_err(|error| format!("{path}:{line_number}: «{token}»: {error}"))?;
    }
    Ok(values)
}

/// Разбор записи v, v/vt, v//vn или v/vt/vn; номера уменьшаются на единицу.
fn parse_face_index(token: &str, path: &str, line_number: usize) -> Result<FaceIndex, String> {
    let mut numbers = token.split('/');
    let mut next = |required: bool| -> Result<Option<usize>, String> {
        match numbers.next() {
            None | Some("") if !required => Ok(None),
            Some(text) => match text.parse::<usize>() {
                Ok(number) if number > 0 => Ok(Some(number - 1)),
                _ => Err(format!("{path}:{line_number}: неверная вершина «{token}»")),
            },
            None => Err(format!("{path}:{line_number}: неверная вершина «{token}»")),
        }
    };

    let position = next(true)?.unwrap_or_default();
    let uv = next(false)?;
    let normal = next(false)?;
    Ok(FaceIndex {
        position,
        uv,
        normal,
    })
}

fn get<const N: usize>(
    values: &[[f32; N]],
    index: Option<usize>,
    kind: &str,
    path: &str,
) -> Result<[f32; N], String> {
    let index = index.unwrap_or_default();
    values
        .get(index)
        .copied()
        .ok_or_else(|| format!("{path}: нет {kind} с номером {}", index + 1))
}

fn triangle_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let (a, b, c) = (Vec3::from(a), Vec3::from(b), Vec3::from(c));
    (b - a).cross(c - a).normalize_or_zero().to_array()
}
