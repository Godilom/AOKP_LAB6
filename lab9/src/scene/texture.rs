//! Загрузка текстуры из графического файла: проверка размера 2^n,
//! построение мип-карт, создание ресурса `Image`.

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler, ImageSamplerDescriptor};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Байтов на тексель RGBA.
const RGBA: usize = 4;

/// Проверяет, что размеры текстуры — степени двойки (…, 256, 512, 1024, …).
///
/// Тогда каждый уровень мип-карт ровно вдвое меньше предыдущего
/// и при усреднении 2 × 2 ни один тексель не отбрасывается.
pub fn check_size(width: u32, height: u32) -> Result<(), String> {
    if width.is_power_of_two() && height.is_power_of_two() {
        Ok(())
    } else {
        Err(format!(
            "размер текстуры {width}×{height} — не степень двойки (например, 1024×1024)"
        ))
    }
}

/// Перевод компоненты из sRGB в линейное пространство (0.0…1.0).
fn srgb_to_linear(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// Обратный перевод из линейного пространства в sRGB.
fn linear_to_srgb(value: f32) -> f32 {
    if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    }
}

/// Строит уровни мип-карт 1, 2, … для изображения RGBA размером
/// `width` × `height` (уровень 0 — само изображение `base`).
///
/// Каждый уровень вдвое меньше предыдущего по обеим осям, последний
/// имеет размер 1 × 1. Тексель следующего уровня — среднее четырёх
/// текселей предыдущего. Цвет усредняется в линейном пространстве,
/// а не в sRGB, иначе уменьшенная текстура темнеет.
///
/// Возвращает количество уровней (вместе с нулевым) и тексели уровней
/// 1, 2, … записанные подряд.
pub fn build_mipmaps(width: u32, height: u32, base: &[u8]) -> (u32, Vec<u8>) {
    // Таблица перевода sRGB → линейное пространство для всех 256 значений.
    let to_linear: [f32; 256] = std::array::from_fn(|value| srgb_to_linear(value as f32 / 255.0));

    let mut levels = 1;
    let mut mipmaps = Vec::new();
    let (mut w, mut h) = (width as usize, height as usize);
    let mut level = base.to_vec();

    while w > 1 || h > 1 {
        let (next_w, next_h) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = Vec::with_capacity(next_w * next_h * RGBA);
        for y in 0..next_h {
            for x in 0..next_w {
                // Четыре текселя 2 × 2. Если ширина (высота) уже равна
                // единице, берётся тот же столбец (строка).
                let texels = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| {
                    let index = ((2 * y + dy).min(h - 1) * w + (2 * x + dx).min(w - 1)) * RGBA;
                    &level[index..index + RGBA]
                });
                for channel in 0..RGBA {
                    // Альфа-канал (3) усредняется непосредственно.
                    let sum: f32 = texels
                        .iter()
                        .map(|texel| match channel {
                            3 => texel[channel] as f32 / 255.0,
                            _ => to_linear[texel[channel] as usize],
                        })
                        .sum();
                    let average = sum / 4.0;
                    let value = match channel {
                        3 => average,
                        _ => linear_to_srgb(average),
                    };
                    next.push((value * 255.0).round() as u8);
                }
            }
        }
        mipmaps.extend_from_slice(&next);
        level = next;
        (w, h) = (next_w, next_h);
        levels += 1;
    }
    (levels, mipmaps)
}

/// Загружает текстуру из файла `path` со всеми уровнями мип-карт
/// и параметрами выборки `sampler`. Ширина и высота изображения должны
/// быть степенями двойки.
pub fn load_texture(path: &str, sampler: ImageSamplerDescriptor) -> Result<Image, String> {
    // 1. Загрузка изображения и перевод текселей в формат RGBA.
    let pixels = image::open(path)
        .map_err(|error| format!("{path}: {error}"))?
        .to_rgba8();
    let (width, height) = pixels.dimensions();
    check_size(width, height).map_err(|error| format!("{path}: {error}"))?;
    let base = pixels.into_raw();

    // 2. Уровни мип-карт.
    let (levels, mipmaps) = build_mipmaps(width, height, &base);
    println!("Загружена текстура {path}: {width}×{height}, уровней мип-карт: {levels}");

    // 3. Текстура: размер, формат и тексели нулевого уровня.
    // Цвета хранятся в пространстве sRGB.
    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let mut texture = Image::new(
        size,
        TextureDimension::D2,
        base,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    // Остальные уровни записываются вслед за нулевым.
    if let Some(data) = texture.data.as_mut() {
        data.extend_from_slice(&mipmaps);
    }
    texture.texture_descriptor.mip_level_count = levels;

    // 4. Параметры выборки: адресация и фильтрация.
    texture.sampler = ImageSampler::Descriptor(sampler);
    Ok(texture)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_must_be_power_of_two() {
        assert!(check_size(1024, 1024).is_ok());
        assert!(check_size(256, 64).is_ok());
        assert!(check_size(1000, 1000).is_err());
        assert!(check_size(1024, 1000).is_err());
    }

    #[test]
    fn averaging_is_done_in_linear_space() {
        // Шахматная доска 2 × 2 из чёрных и белых текселей.
        let base = [
            [0, 0, 0, 255],
            [255, 255, 255, 255],
            [255, 255, 255, 255],
            [0, 0, 0, 255],
        ]
        .concat();
        let (levels, mipmaps) = build_mipmaps(2, 2, &base);
        assert_eq!(levels, 2);
        // Половина яркости в линейном пространстве — это 188 в sRGB, а не 128.
        assert_eq!(mipmaps, vec![188, 188, 188, 255]);
    }

    #[test]
    fn mipmap_chain_reaches_one_texel() {
        // 8 × 2: уровни 8×2, 4×1, 2×1, 1×1.
        let base = vec![128; 8 * 2 * RGBA];
        let (levels, mipmaps) = build_mipmaps(8, 2, &base);
        assert_eq!(levels, 4);
        assert_eq!(mipmaps.len(), (4 + 2 + 1) * RGBA);
    }

    #[test]
    fn missing_file_is_an_error() {
        let error = load_texture("нет/такого/файла.png", default()).unwrap_err();
        assert!(error.contains("нет/такого/файла.png"), "{error}");
    }

    #[test]
    fn wrong_size_file_is_rejected() {
        let path = std::env::temp_dir().join("lab09_texture_1000x700.png");
        image::RgbaImage::new(1000, 700).save(&path).unwrap();
        let error = load_texture(path.to_str().unwrap(), default()).unwrap_err();
        assert!(error.contains("не степень двойки"), "{error}");
    }

    #[test]
    fn texture_file_has_all_levels() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/plane.jpg");
        let texture = load_texture(path, default()).unwrap();
        assert_eq!(texture.texture_descriptor.mip_level_count, 11);
        // 1024² + 512² + … + 1² текселей.
        let texels: usize = (0..11).map(|level| (1024usize >> level).pow(2)).sum();
        assert_eq!(texture.data.unwrap().len(), texels * RGBA);
    }

    fn default() -> ImageSamplerDescriptor {
        ImageSamplerDescriptor::default()
    }
}
