//! Игровой объект: клетка уровня на экране и плавное перемещение
//! в соседнюю клетку.

use bevy::prelude::*;

use super::graphic_object::GraphicObject;
use crate::config::{CELL_SIZE, OBJECT_HEIGHT};
use crate::logic::Direction;

/// Метка игрока: отличает его сущность от остальных игровых объектов.
#[derive(Component)]
pub struct Player;

/// Событие «начать перемещение» для конкретной сущности.
#[derive(EntityEvent, Debug, Clone, Copy)]
pub struct StartMove {
    /// Сущность, которая должна начать перемещение.
    pub entity: Entity,
    pub direction: Direction,
    /// Скорость, клеток в секунду.
    pub speed: f32,
}

/// Событие «объект закончил перемещение и стоит в новой клетке».
#[derive(EntityEvent, Debug, Clone, Copy)]
pub struct MoveFinished {
    pub entity: Entity,
}

/// Перевод логических координат клетки в графические координаты сцены.
#[derive(Debug, Clone, Copy)]
pub struct BoardLayout {
    /// Клетка, совмещаемая с точкой (0, 0, 0).
    center: Vec2,
}

impl BoardLayout {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            center: Vec2::new((width - 1) as f32, (height - 1) as f32) / 2.0,
        }
    }

    /// Столбцы карты идут вдоль Ox, строки — вдоль Oz.
    pub fn to_world(self, position: Vec2) -> Vec3 {
        let offset = (position - self.center) * CELL_SIZE;
        Vec3::new(offset.x, OBJECT_HEIGHT, offset.y)
    }
}

/// Текущее перемещение объекта.
#[derive(Debug, Clone, Copy)]
struct Motion {
    /// Направление перемещения.
    direction: Direction,
    /// Прогресс: от 0.0 (начало) до 1.0 (объект в целевой клетке).
    progress: f32,
    /// Скорость, клеток в секунду.
    speed: f32,
}

/// Игровой объект: клетка, текущее перемещение и графический объект
/// для вывода на экран (композиция, как в ЛР №6).
#[derive(Component, Debug, Clone)]
pub struct GameObject {
    /// Логические координаты. Во время перемещения — целевая клетка.
    position: IVec2,
    /// Перемещение или `None`, если объект стоит на месте.
    motion: Option<Motion>,
    layout: BoardLayout,
    graphic_object: GraphicObject,
}

impl GameObject {
    pub fn new(graphic_object: GraphicObject, position: IVec2, layout: BoardLayout) -> Self {
        let mut object = Self {
            position,
            motion: None,
            layout,
            graphic_object,
        };
        object.update_graphic_position();
        object
    }

    pub fn position(&self) -> IVec2 {
        self.position
    }

    pub fn graphic_object(&self) -> &GraphicObject {
        &self.graphic_object
    }

    /// Начать перемещение в соседнюю клетку. Логические координаты
    /// меняются сразу, графические — постепенно в `simulate`.
    pub fn start_move(&mut self, direction: Direction, speed: f32) {
        if self.is_moving() {
            return;
        }
        self.position += direction.offset();
        self.motion = Some(Motion {
            direction,
            progress: 0.0,
            speed,
        });
        self.update_graphic_position();
    }

    pub fn is_moving(&self) -> bool {
        self.motion.is_some()
    }

    /// Шаг перемещения: прогресс растёт на скорость × время кадра.
    pub fn simulate(&mut self, seconds: f32) {
        let Some(motion) = &mut self.motion else {
            return;
        };
        motion.progress = (motion.progress + motion.speed * seconds).min(1.0);
        if motion.progress >= 1.0 {
            self.motion = None;
        }
        self.update_graphic_position();
    }

    /// Во время перемещения объект отстаёт от целевой клетки
    /// на 1 − progress клетки в направлении, обратном движению.
    fn update_graphic_position(&mut self) {
        let lag = self.motion.map_or(Vec2::ZERO, |motion| {
            motion.direction.offset().as_vec2() * (1.0 - motion.progress)
        });
        self.graphic_object.position = self.layout.to_world(self.position.as_vec2() - lag);
    }
}

/// Обсервер события `StartMove`: запускает перемещение у целевой сущности.
pub fn on_start_move(event: On<StartMove>, mut objects: Query<&mut GameObject>) {
    if let Ok(mut object) = objects.get_mut(event.entity) {
        object.start_move(event.direction, event.speed);
    }
}

/// Каждый кадр продвигает движущиеся объекты; у остановившихся
/// триггерит событие `MoveFinished`.
pub fn animate_game_objects(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut GameObject)>,
) {
    let seconds = time.delta_secs();
    for (entity, mut object) in &mut query {
        // Проверка через чтение не помечает компонент изменённым.
        if object.is_moving() {
            object.simulate(seconds);
            if !object.is_moving() {
                commands.trigger(MoveFinished { entity });
            }
        }
    }
}

/// Переносит графические координаты в матрицу модели только
/// у изменившихся объектов (ЛР №6).
pub fn sync_game_objects(mut query: Query<(&GameObject, &mut Transform), Changed<GameObject>>) {
    for (object, mut transform) in &mut query {
        *transform = object.graphic_object().to_transform();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_and_motion_match_example() {
        // Пример из методички: сцена 5 × 5, центр — клетка (2, 2).
        let layout = BoardLayout::new(5, 5);
        let graphic = GraphicObject::new(Vec3::ZERO, 0.0, Handle::default(), Handle::default());
        let mut object = GameObject::new(graphic, IVec2::new(0, 0), layout);
        assert_eq!(object.graphic_object().position, Vec3::new(-2.0, 0.5, -2.0));

        object.start_move(Direction::Right, 1.0);
        assert_eq!(object.position, IVec2::new(1, 0));
        object.simulate(0.33);
        assert!((object.graphic_object().position.x - -1.67).abs() < 1e-5);

        object.simulate(1.0);
        assert!(!object.is_moving());
        assert_eq!(object.graphic_object().position, Vec3::new(-1.0, 0.5, -2.0));
    }
}
