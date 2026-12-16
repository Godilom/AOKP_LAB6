//! Компонент монстра.

use bevy::prelude::*;

use crate::logic::Direction;

/// Монстр: самостоятельно перемещается по свободным клеткам поля.
#[derive(Component, Debug, Clone, Copy)]
pub struct Monster {
    /// Номер монстра в уровне (индекс в `Level::monsters`).
    pub index: usize,
    /// Направление последнего хода; `None` — монстр ещё не ходил.
    pub last_move: Option<Direction>,
}
