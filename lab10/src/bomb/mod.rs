//! Фича «бомба»: сообщение `PlaceBomb`, компонент `Bomb`, системы установки,
//! вывода и взрыва, плагин. Правило взрыва — в `logic::bomb`.

mod components;
mod systems;

use bevy::prelude::*;

use crate::monsters::{catch_player, move_monsters};
use crate::schedule::GameSet;
use systems::{explode_bombs, place_bomb_system, read_bomb_key, show_new_bombs};

pub use components::Bomb;

/// Команда игрока «поставить бомбу». Сообщение (`Message`), а не событие:
/// оно копится в очереди и читается системой в своё время кадра.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceBomb;

/// Плагин бомбы. Бомба ставится до ходов монстров, а взрывается после
/// всех ходов кадра и проверки гибели игрока.
pub struct BombPlugin;

impl Plugin for BombPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaceBomb>()
            .add_systems(Update, read_bomb_key.in_set(GameSet::Input))
            .add_systems(
                Update,
                (
                    place_bomb_system.before(move_monsters),
                    explode_bombs.after(catch_player),
                )
                    .in_set(GameSet::Logic),
            )
            .add_systems(Update, show_new_bombs.in_set(GameSet::Render));
    }
}
