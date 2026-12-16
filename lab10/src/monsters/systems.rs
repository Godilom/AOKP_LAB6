//! Создание монстров, их перемещение и гибель игрока.

use bevy::prelude::*;

use super::components::Monster;
use crate::config::MONSTER_SPEED;
use crate::game::CurrentLevel;
use crate::logic::{apply_monster_move, choose_direction};
use crate::scene::{GameObject, GameObjectFactory, GameObjectType, Player, StartMove};

/// Создаёт монстров фабрикой в клетках, отмеченных в уровне символом M.
pub fn spawn_monsters(
    mut commands: Commands,
    factory: Res<GameObjectFactory>,
    level: Res<CurrentLevel>,
) {
    for (index, cell) in level.0.monsters().iter().enumerate() {
        let Some(cell) = *cell else {
            continue;
        };
        let object = factory
            .create(GameObjectType::Monster, cell)
            .unwrap_or_else(|error| panic!("{error}"));
        let components = object.graphic_object().render_components();
        commands.spawn((
            object,
            components,
            Monster {
                index,
                last_move: None,
            },
        ));
    }
    println!("[spawn_monsters] Monster: {}", level.0.monsters().len());
}

/// Система перемещения монстров: каждый неподвижный монстр выбирает
/// ход по правилу `choose_direction` и начинает перемещение.
///
/// Монстр не может войти в клетку блока или другого монстра и ничего
/// не толкает, но может войти в клетку игрока. Модель обновляется сразу
/// после каждого хода, поэтому два монстра не выберут одну клетку.
pub fn move_monsters(
    mut commands: Commands,
    mut level: ResMut<CurrentLevel>,
    mut monsters: Query<(Entity, &mut Monster, &GameObject)>,
) {
    for (entity, mut monster, object) in &mut monsters {
        if object.is_moving() {
            continue;
        }
        // Уничтоженный взрывом монстр не ходит (его сущность удаляется).
        let Some(from) = level.0.monster(monster.index) else {
            continue;
        };
        let is_free = |cell| level.0.is_free(cell);
        let random = |count| rand::random_range(0..count);
        let Some(direction) = choose_direction(from, monster.last_move, is_free, random) else {
            // Монстр заперт: остаётся на месте до освобождения.
            continue;
        };
        apply_monster_move(&mut level.0, monster.index, direction);
        monster.last_move = Some(direction);
        commands.trigger(StartMove {
            entity,
            direction,
            speed: MONSTER_SPEED,
        });
    }
}

/// Система гибели игрока: если монстр вошёл в клетку игрока, сущность
/// игрока удаляется. Игрок исчезает с экрана, а системы и обсерверы,
/// которым нужен игрок (`Single`), больше не выполняются.
pub fn catch_player(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    player: Single<Entity, With<Player>>,
) {
    if !level.0.player_alive() {
        commands.entity(*player).despawn();
        println!("Игрок погиб в клетке {}", level.0.player());
    }
}
