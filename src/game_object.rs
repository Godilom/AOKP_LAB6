//! Игровой объект: логические координаты на карте проходимости
//! и графический объект, которому делегируется вывод.

use bevy::prelude::*;

use crate::data::{CELL_SIZE, MAP_CENTER, OBJECT_HEIGHT};
use crate::graphic_object::GraphicObject;

#[derive(Component, Debug, Clone)]
pub struct GameObject {
    /// Логические координаты: x — столбец, y — строка карты, от 0 до 20.
    position: IVec2,

    /// Графический объект, представляющий игровой объект на экране.
    graphic_object: GraphicObject,
}

impl GameObject {
    pub fn new(graphic_object: GraphicObject, position: IVec2) -> Self {
        let mut object = Self {
            position,
            graphic_object,
        };
        object.set_position(position);
        object
    }

    pub fn set_position(&mut self, position: IVec2) {
        self.position = position;
        self.graphic_object.position = logical_to_world(position);
    }

    pub fn position(&self) -> IVec2 {
        self.position
    }

    pub fn graphic_object(&self) -> &GraphicObject {
        &self.graphic_object
    }
}

/// Ячейка (10, 10) — центр сцены; столбцы идут вдоль Ox, строки — вдоль Oz.
pub fn logical_to_world(position: IVec2) -> Vec3 {
    Vec3::new(
        (position.x - MAP_CENTER) as f32 * CELL_SIZE,
        OBJECT_HEIGHT,
        (position.y - MAP_CENTER) as f32 * CELL_SIZE,
    )
}

pub fn spawn_game_object(commands: &mut Commands, object: GameObject) -> Entity {
    let components = object.graphic_object().render_components();
    commands.spawn((object, components)).id()
}

pub fn sync_game_objects(mut query: Query<(&GameObject, &mut Transform), Changed<GameObject>>) {
    for (object, mut transform) in &mut query {
        *transform = object.graphic_object().to_transform();
    }
}
