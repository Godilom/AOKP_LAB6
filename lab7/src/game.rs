//! Управление: загрузка уровня, команды игрока и применение правил.
//! Команда игрока — событие, правила применяет обсервер.

use bevy::prelude::*;

use crate::config::{LEVEL_PATH, PLAYER_SPEED, PUSH_SPEED};
use crate::logic::{Direction, Level, apply_move, plan_move};
use crate::scene::{CellEntities, GameObject, Player, StartMove};
use crate::schedule::GameSet;

/// Текущий уровень — состояние игры.
///
/// Обёртка нужна, чтобы модуль `logic` не зависел от ECS:
/// сам `Level` ресурсом не является.
#[derive(Resource)]
pub struct CurrentLevel(pub Level);

/// Событие «игрок хочет сделать ход в направлении».
///
/// Система чтения клавиатуры его триггерит, обсервер `apply_game_rules`
/// его обрабатывает: источник команды можно заменить, не трогая логику.
#[derive(Event, Debug, Clone, Copy)]
pub struct MoveRequest(pub Direction);

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        // Без уровня работа программы невозможна.
        let level = Level::load(LEVEL_PATH)
            .unwrap_or_else(|error| panic!("Ошибка загрузки уровня: {error}"));

        app.insert_resource(CurrentLevel(level))
            .add_systems(Update, read_player_input.in_set(GameSet::Input))
            .add_observer(apply_game_rules);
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

/// Триггер: при нажатой клавише запускает событие `MoveRequest`.
fn read_player_input(keyboard: Res<ButtonInput<KeyCode>>, mut commands: Commands) {
    if let Some(direction) = pressed_direction(&keyboard) {
        commands.trigger(MoveRequest(direction));
    }
}

/// Обсервер события `MoveRequest`: проверяет ход по правилам, применяет его
/// к модели и триггерит `StartMove` для игрока и сдвинутого объекта.
pub(crate) fn apply_game_rules(
    request: On<MoveRequest>,
    mut commands: Commands,
    mut level: ResMut<CurrentLevel>,
    mut cell_entities: ResMut<CellEntities>,
    player: Single<(Entity, &GameObject), With<Player>>,
) {
    let MoveRequest(direction) = *request;
    let (player, player_object) = *player;

    // Пока игрок движется, новые команды не выполняются.
    if player_object.is_moving() {
        return;
    }
    let Some(step) = plan_move(&level.0, direction) else {
        return;
    };
    apply_move(&mut level.0, &step);

    let speed = match step.pushed {
        Some(from) => {
            if let Some(object) = cell_entities.relocate(from, from + direction.offset()) {
                commands.trigger(StartMove {
                    entity: object,
                    direction,
                    speed: PUSH_SPEED,
                });
            }
            PUSH_SPEED
        }
        None => PLAYER_SPEED,
    };
    commands.trigger(StartMove {
        entity: player,
        direction,
        speed,
    });

    let push_note = if step.pushed.is_some() {
        ", толкает объект"
    } else {
        ""
    };
    println!(
        "Ход {}: {:?} {} -> {}{push_note}",
        level.0.moves(),
        step.direction,
        step.from,
        step.to
    );
}
