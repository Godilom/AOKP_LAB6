//! Просмотр вклада карт PBR-материала: клавиша P отключает по очереди
//! карту нормалей и ORM, чтобы было видно, за что отвечает каждая.

use bevy::prelude::*;

/// Какие карты PBR-материалов включены.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum PbrView {
    /// Цвет, нормали и ORM.
    #[default]
    All,
    /// Без карты нормалей: кирпичи становятся плоскими.
    NoNormalMap,
    /// Без ORM: швы не затенены, шероховатость одинаковая.
    NoOrm,
    /// Только цвет.
    ColorOnly,
}

impl PbrView {
    pub fn name(self) -> &'static str {
        match self {
            PbrView::All => "все карты",
            PbrView::NoNormalMap => "без нормалей",
            PbrView::NoOrm => "без ORM",
            PbrView::ColorOnly => "только цвет",
        }
    }

    fn next(self) -> Self {
        match self {
            PbrView::All => PbrView::NoNormalMap,
            PbrView::NoNormalMap => PbrView::NoOrm,
            PbrView::NoOrm => PbrView::ColorOnly,
            PbrView::ColorOnly => PbrView::All,
        }
    }

    fn normal_map(self) -> bool {
        matches!(self, PbrView::All | PbrView::NoOrm)
    }

    fn orm(self) -> bool {
        matches!(self, PbrView::All | PbrView::NoNormalMap)
    }
}

/// Карты одного PBR-материала, сохранённые, чтобы их можно было вернуть.
struct PbrMaps {
    material: Handle<StandardMaterial>,
    normal_map: Option<Handle<Image>>,
    orm: Option<Handle<Image>>,
}

/// PBR-материалы сцены и выбранный режим просмотра.
#[derive(Resource, Default)]
pub struct PbrMaterials {
    view: PbrView,
    materials: Vec<PbrMaps>,
}

impl PbrMaterials {
    /// Запоминает материал, если у него есть карта нормалей или ORM.
    pub fn register(&mut self, handle: &Handle<StandardMaterial>, material: &StandardMaterial) {
        if material.normal_map_texture.is_some() || material.occlusion_texture.is_some() {
            self.materials.push(PbrMaps {
                material: handle.clone(),
                normal_map: material.normal_map_texture.clone(),
                orm: material.occlusion_texture.clone(),
            });
        }
    }

    pub fn view(&self) -> PbrView {
        self.view
    }
}

pub fn read_pbr_key(keyboard: Res<ButtonInput<KeyCode>>, mut pbr: ResMut<PbrMaterials>) {
    if keyboard.just_pressed(KeyCode::KeyP) {
        pbr.view = pbr.view.next();
    }
}

/// Включает и отключает карты в материалах при смене режима.
pub fn apply_pbr_view(pbr: Res<PbrMaterials>, mut materials: ResMut<Assets<StandardMaterial>>) {
    if !pbr.is_changed() {
        return;
    }
    let view = pbr.view;
    for maps in &pbr.materials {
        if let Some(mut material) = materials.get_mut(&maps.material) {
            material.normal_map_texture = maps.normal_map.clone().filter(|_| view.normal_map());
            let orm = maps.orm.clone().filter(|_| view.orm());
            material.occlusion_texture = orm.clone();
            material.metallic_roughness_texture = orm;
        }
    }
}
