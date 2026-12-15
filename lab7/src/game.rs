//! Управление: загрузка уровня, команды игрока и применение правил.

use bevy::prelude::*;

use crate::config::{LEVEL_PATH, PLAYER_SPEED, PUSH_SPEED};
use crate::logic::{Direction, Level, apply_move, plan_move};
use crate::scene::{CellEntities, GameObject, Player};
use crate::schedule::GameSet;

/// Текущий уровень — состояние игры.
///
/// Обёртка нужна, чтобы модуль `logic` не зависел от ECS:
/// сам `Level` ресурсом не является.
#[derive(Resource)]
pub struct CurrentLevel(pub Level);

/// Команда игрока «сделать ход в направлении».
///
/// Сообщение отделяет источник команды от её исполнения: систему чтения
/// клавиатуры можно заменить (геймпад, запись демо, тест), не трогая логику.
#[derive(Message, Debug, Clone, Copy)]
pub struct MoveRequest(pub Direction);

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        // Без уровня работа программы невозможна.
        let level = Level::load(LEVEL_PATH)
            .unwrap_or_else(|error| panic!("Ошибка загрузки уровня: {error}"));

        app.insert_resource(CurrentLevel(level))
            .add_message::<MoveRequest>()
            .add_systems(Update, read_player_input.in_set(GameSet::Input))
            .add_systems(Update, apply_game_rules.in_set(GameSet::Logic));
    }
}

fn pressed_direction(keyboard: &ButtonInput<KeyCode>) -> Option<Direction> {
    [
        (KeyCode::KeyW, Direction::Up),
        (KeyCode::KeyS, Direction::Down),
        (KeyCode::KeyA, Direction::Left),
        (KeyCode::KeyD, Direction::Right),
    ]
    .into_iter()
    .find(|(key, _)| keyboard.pressed(*key))
    .map(|(_, direction)| direction)
}

fn read_player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut requests: MessageWriter<MoveRequest>,
) {
    if let Some(direction) = pressed_direction(&keyboard) {
        requests.write(MoveRequest(direction));
    }
}

fn apply_game_rules(
    mut requests: MessageReader<MoveRequest>,
    mut level: ResMut<CurrentLevel>,
    mut cell_entities: ResMut<CellEntities>,
    mut player: Single<&mut GameObject, With<Player>>,
    mut objects: Query<&mut GameObject, Without<Player>>,
) {
    // Читаем все команды кадра (иначе они останутся непрочитанными),
    // исполняем последнюю.
    let Some(MoveRequest(direction)) = requests.read().last().copied() else {
        return;
    };
    if player.is_moving() {
        return;
    }
    let Some(step) = plan_move(&level.0, direction) else {
        return;
    };
    apply_move(&mut level.0, &step);

    let speed = match step.pushed {
        Some(from) => {
            let to = from + direction.offset();
            if let Some(entity) = cell_entities.relocate(from, to)
                && let Ok(mut object) = objects.get_mut(entity)
            {
                object.start_move(direction, PUSH_SPEED);
            }
            PUSH_SPEED
        }
        None => PLAYER_SPEED,
    };
    player.start_move(direction, speed);

    println!(
        "Ход {}: {:?} {} -> {}{}",
        level.0.moves(),
        step.direction,
        step.from,
        step.to,
        if step.pushed.is_some() {
            ", толкает объект"
        } else {
            ""
        }
    );
}
