//! Компоненты основания: метка, режим фильтрации, включение мип-карт,
//! выбранная текстура и ссылки на загруженные текстуры.

use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor};
use bevy::prelude::*;

use crate::config::MAX_ANISOTROPY;

/// Метка сущности основания сцены.
#[derive(Component)]
pub struct Ground;

/// Режим фильтрации текстуры основания; клавиши 1–4.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TextureFilter {
    /// Ближайший тексель (одного мип-уровня).
    Point,
    /// Среднее четырёх соседних текселей (одного мип-уровня).
    Bilinear,
    /// Билинейная выборка из двух мип-уровней и интерполяция между ними.
    Trilinear,
    /// Несколько трилинейных выборок вдоль направления сжатия.
    #[default]
    Anisotropic,
}

/// Мип-карты для точечной и билинейной фильтрации; клавиша M.
///
/// Выключены — выборка только из нулевого уровня (вдали мерцание).
/// Включены — из ближайшего мип-уровня: мерцание пропадает, но видны
/// границы между уровнями. Трилинейная и анизотропная фильтрация
/// без мип-карт не работают, поэтому для них мип-карты включены всегда.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct UseMipmaps(pub bool);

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

    /// Используются ли мип-карты: у точечной и билинейной — по выбору,
    /// у трилинейной и анизотропной — всегда.
    pub fn uses_mipmaps(self, mipmaps: UseMipmaps) -> bool {
        match self {
            TextureFilter::Point | TextureFilter::Bilinear => mipmaps.0,
            TextureFilter::Trilinear | TextureFilter::Anisotropic => true,
        }
    }

    /// Параметры выборки текстуры для режима фильтрации.
    ///
    /// `mag_filter`/`min_filter` — как смешиваются тексели внутри уровня,
    /// `mipmap_filter` — как смешиваются соседние мип-уровни: Nearest —
    /// берётся один ближайший уровень, Linear — два с интерполяцией.
    /// Без мип-карт наибольший уровень детализации ограничен нулём.
    /// Режим адресации — повторение текстуры по обеим осям.
    pub fn sampler(self, mipmaps: UseMipmaps) -> ImageSamplerDescriptor {
        use ImageFilterMode::{Linear, Nearest};
        let (filter, mipmap_filter, anisotropy) = match self {
            TextureFilter::Point => (Nearest, Nearest, 1),
            TextureFilter::Bilinear => (Linear, Nearest, 1),
            TextureFilter::Trilinear => (Linear, Linear, 1),
            TextureFilter::Anisotropic => (Linear, Linear, MAX_ANISOTROPY),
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
        if !self.uses_mipmaps(mipmaps) {
            sampler.lod_max_clamp = 0.0;
        }
        sampler
    }
}

/// Текстура, наложенная на основание; клавиша T переключает текстуры.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum GroundTexture {
    /// Песок (1024 × 1024).
    #[default]
    Sand,
    /// Цветовой шум (256 × 256): каждый тексель случайного цвета, плавных
    /// участков нет, поэтому лучше всего видны отличия режимов фильтрации.
    Noise,
    /// Уровни мип-карт (256 × 256): каждый уровень своего цвета, видно,
    /// какой уровень видеокарта выбирает на каком расстоянии.
    MipLevels,
    /// Без текстуры: остаются только параметры материала Фонга.
    Plain,
}

impl GroundTexture {
    pub fn name(self) -> &'static str {
        match self {
            GroundTexture::Sand => "песок",
            GroundTexture::Noise => "шум",
            GroundTexture::MipLevels => "уровни мип-карт",
            GroundTexture::Plain => "без текстуры",
        }
    }

    /// Следующая текстура по кругу.
    pub fn next(self) -> Self {
        match self {
            GroundTexture::Sand => GroundTexture::Noise,
            GroundTexture::Noise => GroundTexture::MipLevels,
            GroundTexture::MipLevels => GroundTexture::Plain,
            GroundTexture::Plain => GroundTexture::Sand,
        }
    }
}

/// Загруженные текстуры основания — ссылки на ресурсы `Image`.
/// Ссылки нет, если файл не удалось загрузить.
#[derive(Component, Debug, Default, Clone)]
pub struct GroundTextures {
    pub sand: Option<Handle<Image>>,
    pub noise: Option<Handle<Image>>,
    pub mip_levels: Option<Handle<Image>>,
}

impl GroundTextures {
    pub fn get(&self, choice: GroundTexture) -> Option<&Handle<Image>> {
        match choice {
            GroundTexture::Sand => self.sand.as_ref(),
            GroundTexture::Noise => self.noise.as_ref(),
            GroundTexture::MipLevels => self.mip_levels.as_ref(),
            GroundTexture::Plain => None,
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
    const OFF: UseMipmaps = UseMipmaps(false);
    const ON: UseMipmaps = UseMipmaps(true);

    #[test]
    fn mipmaps_switch_only_for_point_and_bilinear() {
        for filter in ALL {
            let off = filter.sampler(OFF).lod_max_clamp > 0.0;
            let on = filter.sampler(ON).lod_max_clamp > 0.0;
            assert!(on, "{filter:?}: с мип-картами уровни доступны");
            let switchable = matches!(filter, TextureFilter::Point | TextureFilter::Bilinear);
            assert_eq!(off, !switchable, "{filter:?}");
        }
    }

    #[test]
    fn bilinear_with_mipmaps_takes_one_level() {
        // Билинейная с мип-картами: внутри уровня — Linear,
        // между уровнями — Nearest (один ближайший уровень).
        let sampler = TextureFilter::Bilinear.sampler(ON);
        assert_eq!(sampler.min_filter, ImageFilterMode::Linear);
        assert_eq!(sampler.mipmap_filter, ImageFilterMode::Nearest);
        // Трилинейная — интерполяция между двумя уровнями.
        let sampler = TextureFilter::Trilinear.sampler(OFF);
        assert_eq!(sampler.mipmap_filter, ImageFilterMode::Linear);
    }

    #[test]
    fn anisotropy_requires_linear_filters() {
        // Видеокарта допускает анизотропию только при линейной фильтрации
        // по всем трём параметрам.
        for filter in ALL {
            for mipmaps in [OFF, ON] {
                let sampler = filter.sampler(mipmaps);
                if sampler.anisotropy_clamp > 1 {
                    assert_eq!(sampler.mag_filter, ImageFilterMode::Linear);
                    assert_eq!(sampler.min_filter, ImageFilterMode::Linear);
                    assert_eq!(sampler.mipmap_filter, ImageFilterMode::Linear);
                }
            }
        }
        assert_eq!(
            TextureFilter::Anisotropic.sampler(OFF).anisotropy_clamp,
            MAX_ANISOTROPY
        );
        assert_eq!(
            TextureFilter::Point.sampler(ON).mag_filter,
            ImageFilterMode::Nearest
        );
    }
}
