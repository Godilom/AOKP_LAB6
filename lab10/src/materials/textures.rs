//! Загрузка текстур для материалов: каждый файл загружается один раз.

use std::collections::HashMap;

use bevy::image::ImageSamplerDescriptor;
use bevy::prelude::*;

use crate::scene::{TextureKind, load_texture_of};

/// Однократная загрузка текстур при создании материалов (аналог
/// умного указателя на текстуру): материалы с одинаковым файлом получают
/// ссылку на одну и ту же текстуру.
pub struct TextureCache<'a> {
    images: &'a mut Assets<Image>,
    sampler: ImageSamplerDescriptor,
    loaded: HashMap<(String, TextureKind), Handle<Image>>,
}

impl<'a> TextureCache<'a> {
    pub fn new(images: &'a mut Assets<Image>, sampler: ImageSamplerDescriptor) -> Self {
        Self {
            images,
            sampler,
            loaded: HashMap::new(),
        }
    }

    /// Текстура цвета (sRGB).
    pub fn load(&mut self, path: &str) -> Result<Handle<Image>, String> {
        self.load_as(path, TextureKind::Color)
    }

    /// Текстура вида `kind`: цвет, данные (ORM) или нормали.
    pub fn load_as(&mut self, path: &str, kind: TextureKind) -> Result<Handle<Image>, String> {
        let key = (path.to_string(), kind);
        if let Some(handle) = self.loaded.get(&key) {
            return Ok(handle.clone());
        }
        let handle = self
            .images
            .add(load_texture_of(path, kind, self.sampler.clone())?);
        self.loaded.insert(key, handle.clone());
        Ok(handle)
    }

    /// Сколько разных текстур загружено.
    pub fn count(&self) -> usize {
        self.loaded.len()
    }
}
