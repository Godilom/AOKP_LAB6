//! Установка бомбы, вывод новых бомб и взрыв.

use bevy::prelude::*;

use super::PlaceBomb;
use super::components::Bomb;
use crate::config::BLAST_RADIUS;
use crate::game::CurrentLevel;
use crate::logic::{explode, place_bomb};
use crate::monsters::Monster;
use crate::scene::{CellEntities, GameObject, GameObjectFactory, GameObjectType, Player};

/// Система ввода: при нажатии пробела отправляет сообщение `PlaceBomb`.
/// Ставить ли бомбу, решают правила.
pub fn read_bomb_key(keyboard: Res<ButtonInput<KeyCode>>, mut requests: MessageWriter<PlaceBomb>) {
    if keyboard.just_pressed(KeyCode::Space) {
        requests.write(PlaceBomb);
    }
}

/// Система установки бомбы в клетку игрока: только если игрок стоит на
/// месте и бомбы на поле нет. Если игрок погиб, `Single` пропускает систему.
pub fn place_bomb_system(
    mut requests: MessageReader<PlaceBomb>,
    mut commands: Commands,
    mut level: ResMut<CurrentLevel>,
    factory: Res<GameObjectFactory>,
    player: Single<&GameObject, With<Player>>,
) {
    // Все сообщения кадра считываются: несколько нажатий — одна бомба.
    if requests.read().count() == 0 || player.is_moving() {
        return;
    }
    if let Some(cell) = place_bomb(&mut level.0) {
        // Правила создают только сущность с таймером и положением;
        // меш и материал добавит система вывода show_new_bombs.
        commands.spawn((
            Bomb::default(),
            Transform::from_translation(factory.world_position(cell)),
        ));
        println!("Бомба в клетке {cell}");
    }
}

/// Система вывода: добавляет меш и материал бомбам, созданным с прошлого
/// выполнения системы (фильтр `Added<Bomb>`).
pub fn show_new_bombs(
    mut commands: Commands,
    factory: Res<GameObjectFactory>,
    bombs: Query<Entity, Added<Bomb>>,
) {
    for bomb in &bombs {
        match factory.render_components(GameObjectType::Bomb) {
            Ok(components) => {
                commands.entity(bomb).insert(components);
            }
            Err(error) => eprintln!("Бомба: {error}"),
        }
    }
}

/// Система взрыва: уменьшает время до взрыва; взорвавшаяся бомба
/// уничтожает объекты в поражённых клетках (модель) и их сущности,
/// затем исчезает сама.
pub fn explode_bombs(
    time: Res<Time>,
    mut commands: Commands,
    mut level: ResMut<CurrentLevel>,
    mut cell_entities: ResMut<CellEntities>,
    mut bombs: Query<(Entity, &mut Bomb)>,
    monsters: Query<(Entity, &Monster)>,
    player: Query<Entity, With<Player>>,
) {
    for (bomb, mut timer) in &mut bombs {
        if !timer.timer.tick(time.delta()).is_finished() {
            continue;
        }
        let center = level.0.bomb();
        let hits = explode(&mut level.0, BLAST_RADIUS);
        // Лёгкие блоки — по клеткам, монстры и игрок — по состоянию модели.
        for cell in &hits {
            if let Some(block) = cell_entities.remove(*cell) {
                commands.entity(block).despawn();
            }
        }
        for (entity, monster) in &monsters {
            if level.0.monster(monster.index).is_none() {
                commands.entity(entity).despawn();
            }
        }
        if !level.0.player_alive() {
            for entity in &player {
                commands.entity(entity).despawn();
            }
        }
        commands.entity(bomb).despawn();
        println!(
            "Взрыв в клетке {}: поражено клеток: {}",
            center.unwrap_or_default(),
            hits.len()
        );
    }
}
