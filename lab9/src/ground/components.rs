//! Компоненты основания: метка, режим фильтрации, выбранная текстура
//! и ссылки на загруженные текстуры.

use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor};
use bevy::prelude::*;

use crate::config::MAX_ANISOTROPY;

/// Метка сущности основания сцены.
#[derive(Component)]
pub struct Ground;

/// Режим фильтрации текстуры основания; клавиши 1–4.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TextureFilter {
    /// Ближайший тексель нулевого уровня.
    Point,
    /// Среднее четырёх соседних текселей нулевого уровня.
    Bilinear,
    /// Билинейная выборка из двух мип-уровней и интерполяция между ними.
    Trilinear,
    /// Несколько трилинейных выборок вдоль направления сжатия.
    #[default]
    Anisotropic,
}

impl TextureFilter {
    /// Название для заголовка окна.
    pub fn name(self) -> &'static str {
        match self {
            TextureFilter::Point => "точечная",
            TextureFilter::Bilinear => "билинейная",
            TextureFilter::Trilinear => "трилинейная",
            TextureFilter::Anisotropic => "анизотропная",
        }
    }

    /// Параметры выборки текстуры для режима фильтрации.
    ///
    /// Точечная и билинейная фильтрация используют только нулевой
    /// уровень: наибольший уровень детализации ограничен нулём.
    /// Режим адресации — повторение текстуры по обеим осям.
    pub fn sampler(self) -> ImageSamplerDescriptor {
        use ImageFilterMode::{Linear, Nearest};
        let (filter, mipmap_filter, use_mipmaps, anisotropy) = match self {
            TextureFilter::Point => (Nearest, Nearest, false, 1),
            TextureFilter::Bilinear => (Linear, Nearest, false, 1),
            TextureFilter::Trilinear => (Linear, Linear, true, 1),
            TextureFilter::Anisotropic => (Linear, Linear, true, MAX_ANISOTROPY),
        };
        let mut sampler = ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter,
            anisotropy_clamp: anisotropy,
            ..default()
        };
        if !use_mipmaps {
            sampler.lod_max_clamp = 0.0;
        }
        sampler
    }
}

/// Текстура, наложенная на основание; клавиша T переключает текстуры.
///
/// В цветовом шуме каждый тексель имеет случайный цвет и плавных
/// участков нет, поэтому на нём лучше всего видны отличия режимов
/// фильтрации.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum GroundTexture {
    /// Песок (1024 × 1024).
    #[default]
    Sand,
    /// Цветовой шум (256 × 256).
    Noise,
}

impl GroundTexture {
    pub fn name(self) -> &'static str {
        match self {
            GroundTexture::Sand => "песок",
            GroundTexture::Noise => "шум",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            GroundTexture::Sand => GroundTexture::Noise,
            GroundTexture::Noise => GroundTexture::Sand,
        }
    }
}

/// Загруженные текстуры основания — ссылки на ресурсы `Image`.
/// Ссылки нет, если файл не удалось загрузить.
#[derive(Component, Debug, Default, Clone)]
pub struct GroundTextures {
    pub sand: Option<Handle<Image>>,
    pub noise: Option<Handle<Image>>,
}

impl GroundTextures {
    pub fn get(&self, choice: GroundTexture) -> Option<&Handle<Image>> {
        match choice {
            GroundTexture::Sand => self.sand.as_ref(),
            GroundTexture::Noise => self.noise.as_ref(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [TextureFilter; 4] = [
        TextureFilter::Point,
        TextureFilter::Bilinear,
        TextureFilter::Trilinear,
        TextureFilter::Anisotropic,
    ];

    #[test]
    fn only_trilinear_and_anisotropic_use_mipmaps() {
        for filter in ALL {
            let uses_mipmaps = filter.sampler().lod_max_clamp > 0.0;
            assert_eq!(
                uses_mipmaps,
                matches!(
                    filter,
                    TextureFilter::Trilinear | TextureFilter::Anisotropic
                ),
                "{filter:?}"
            );
        }
    }

    #[test]
    fn anisotropy_requires_linear_filters() {
        // Видеокарта допускает анизотропию только при линейной фильтрации
        // по всем трём параметрам.
        for filter in ALL {
            let sampler = filter.sampler();
            if sampler.anisotropy_clamp > 1 {
                assert_eq!(sampler.mag_filter, ImageFilterMode::Linear);
                assert_eq!(sampler.min_filter, ImageFilterMode::Linear);
                assert_eq!(sampler.mipmap_filter, ImageFilterMode::Linear);
            }
        }
        assert_eq!(
            TextureFilter::Anisotropic.sampler().anisotropy_clamp,
            MAX_ANISOTROPY
        );
        assert_eq!(
            TextureFilter::Point.sampler().mag_filter,
            ImageFilterMode::Nearest
        );
    }
}
