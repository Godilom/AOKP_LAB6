//! Этапы кадра и их порядок.

use bevy::prelude::*;

/// Этап обработки кадра.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameSet {
    /// Чтение клавиатуры: команды игрока и управление камерой.
    /// Логика игры выполняется обсервером сразу после этого этапа,
    /// когда применяются команды с событием `MoveRequest`.
    Input,
    /// Ходы монстров и гибель игрока (после хода игрока).
    Logic,
    /// Анимация: плавное перемещение объектов между клетками.
    Animation,
    /// Перенос состояния в компоненты вывода: матрицы модели, камера,
    /// свет, заголовок окна.
    Render,
}

pub struct SchedulePlugin;

impl Plugin for SchedulePlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (
                GameSet::Input,
                GameSet::Logic,
                GameSet::Animation,
                GameSet::Render,
            )
                .chain(),
        );
    }
}
